// The host's reading on fixture output, its call on stand-in programs (a hang killed at its timeout), and the pressure files of a
// fixture host and cgroup.

use std::time::{Duration, Instant};

use serde_json::json;

use super::{add, avgs, call, parse, psi, Last};
use crate::measure::sampler::tests::{put, words};

// A real reading of the host, cut to three scopes: two others and this container (8.9 GB).
const READING: &str = "scope 576a49cc4b8af1682d24b6caa172e1cb3c501a7f779152fadceff9d6d192c4fd
mem 249643008
io some avg10=3.90 avg60=1.65 avg300=1.78 total=117551526
io full avg10=3.90 avg60=1.64 avg300=1.77 total=116926038
cpu some avg10=0.28 avg60=1.01 avg300=1.27 total=70284756
cpu full avg10=0.04 avg60=0.67 avg300=0.83 total=53265359
usage_usec 724833200
iostat 259:0 rbytes=1854255104 wbytes=1195188224 rios=62538 wios=14618 dbytes=0 dios=0
iostat 8:0 rbytes=10 wbytes=20
scope 442119b5389474be4259209148c71996c0cc9b1c95520f82c114d29e29b238aa
mem 1349328896
io full avg10=5.43 avg60=4.07 avg300=5.46 total=519574722
usage_usec 3198794672
scope d0f463e1a7234a02ac34c72514c2d5f750891533e2a0f63e6d74f59c282b5c02
mem 8922669056
io full avg10=31.39 avg60=16.51 avg300=10.39 total=8367069964
usage_usec 1323950299093
";

#[test]
fn a_pressure_line_gives_its_three_averages_and_the_host_and_own_are_read_apart() {
    let text = "some avg10=1.00 avg60=2.00 avg300=3.00 total=9\nfull avg10=0.50 avg60=0.60 avg300=0.70 total=4\n";
    assert_eq!(avgs(text, "full"), Some([0.5, 0.6, 0.7]));
    assert_eq!(avgs(text, "some"), Some([1.0, 2.0, 3.0]));
    assert_eq!(avgs("some avg10=1.00\n", "some"), None);
    assert_eq!(avgs(text, "fullish"), None);
    let dir = l7r_base::tempdir::TempDir::new("others-psi");
    let (proc, cg) = (dir.join("proc"), dir.join("cg"));
    put(&proc.join("pressure/io"), text);
    put(&proc.join("pressure/cpu"), text);
    put(
        &cg.join("io.pressure"),
        "full avg10=0.10 avg60=0.20 avg300=0.30 total=1\n",
    );
    let (host, own) = psi(&proc, &cg);
    assert_eq!(
        host,
        json!({"io_full": [0.5, 0.6, 0.7], "cpu_some": [1.0, 2.0, 3.0]})
    );
    assert_eq!(own, json!({"io_full": [0.1, 0.2, 0.3]}));
}

#[test]
fn the_reading_is_its_scopes_this_container_left_out_and_each_other_s_cores_from_the_last_reading()
{
    let scopes = parse(&format!("noise before any scope\nmem 5\n{READING}odd\n"));
    assert_eq!(scopes.len(), 3);
    assert_eq!(scopes[0].io_full, Some([3.9, 1.64, 1.77]));
    assert_eq!(scopes[0].cpu_some, Some([0.28, 1.01, 1.27]));
    assert_eq!(
        (scopes[0].rbytes, scopes[0].wbytes),
        (1_854_255_114, 1_195_188_244)
    );
    assert_eq!(scopes[1].cpu_some, None);
    let mut last = Last::new();
    let mut row = json!({"utc": "x"});
    // this container's memory.current 8,929,959,936: within 2% of the third scope alone
    add(
        &mut row,
        Ok(READING.to_owned()),
        Some(8_929_959_936),
        100,
        &mut last,
    );
    assert_eq!(row["own_scope"], "d0f463e1a723");
    let others = row["others"].as_array().unwrap();
    assert_eq!(others.len(), 2);
    assert_eq!(others[0]["id"], "576a49cc4b8a");
    assert!(others[0].get("cpu_cores").is_none());
    assert!(others[1].get("cpu_some").is_none());
    // ten seconds on, the second scope used 25 s of CPU: 2.5 cores
    let later = READING.replace("usage_usec 3198794672", "usage_usec 3223794672");
    let mut row = json!({});
    add(&mut row, Ok(later), Some(8_929_959_936), 110, &mut last);
    assert_eq!(row["others"][1]["cpu_cores"], 2.5);
    assert_eq!(row["others"][0]["cpu_cores"], 0.0);
    // a counter that fell (the container made again) or no time between: no rate
    let mut row = json!({});
    add(
        &mut row,
        Ok(READING.to_owned()),
        Some(8_929_959_936),
        110,
        &mut last,
    );
    assert!(row["others"][1].get("cpu_cores").is_none());
}

#[test]
fn no_reading_or_no_single_match_is_unknown_with_why() {
    let mut last = Last::new();
    let mut row = json!({});
    add(
        &mut row,
        Err("timed out after 5000 ms".to_owned()),
        Some(1),
        0,
        &mut last,
    );
    assert_eq!(
        row,
        json!({"others_unknown": "host-diag: timed out after 5000 ms"})
    );
    let mut row = json!({});
    add(
        &mut row,
        Ok(READING.to_owned()),
        Some(4_000_000_000),
        0,
        &mut last,
    );
    assert_eq!(row["others_unknown"], "0 of 3 scopes are within 2% of this container's memory.current (4000000000) - which is this container is not known");
    let mut row = json!({});
    add(&mut row, Ok(READING.to_owned()), None, 0, &mut last);
    assert!(row["others_unknown"].as_str().unwrap().contains("(unread)"));
    let mut not_an_object = json!([]);
    add(
        &mut not_an_object,
        Ok(READING.to_owned()),
        None,
        0,
        &mut last,
    );
    assert_eq!(not_an_object, json!([]));
}

#[test]
fn a_wait_looks_soon_at_first_and_no_further_apart_than_its_most() {
    let mut next = super::looks(20);
    let got: Vec<u128> = (0..7).map(|_| next().as_millis()).collect();
    assert_eq!(got, [1, 2, 4, 8, 16, 20, 20]);
}

#[test]
fn a_call_is_its_output_or_why_and_a_hang_is_killed_at_its_timeout() {
    let long = Duration::from_secs(5);
    assert_eq!(
        call(&words(&["sh", "-c", "echo hi"]), long),
        Ok("hi\n".to_owned())
    );
    assert_eq!(
        call(&words(&["sh", "-c", "exit 3"]), long),
        Err("exited 3".to_owned())
    );
    assert_eq!(
        call(&words(&["true"]), long),
        Err("said nothing".to_owned())
    );
    assert!(call(&words(&["/no/such/host-diag"]), long)
        .unwrap_err()
        .starts_with("/no/such/host-diag: "));
    assert_eq!(call(&[], long), Err("no program".to_owned()));
    // a hang, its child holding the pipe too: the group killed, the call back within its timeout and a little
    let t0 = Instant::now();
    let hung = call(
        &words(&["sh", "-c", "sleep 30 & sleep 30"]),
        Duration::from_millis(50),
    );
    assert_eq!(hung, Err("timed out after 50 ms".to_owned()));
    assert!(t0.elapsed() < Duration::from_secs(5), "{:?}", t0.elapsed());
}

// A real reading of the host, cut to two scopes: this container, whose `memory.current` of 9.84 GB was 7.65 GB of file cache (anon
// 1.10 + kernel 1.08), and one other; then the containers' slice and its 10 GiB cap.
const STAT_READING: &str = "scope d0f463e1a7234a02ac34c72514c2d5f750891533e2a0f63e6d74f59c282b5c02
mem 9844670464
stat anon 1102364672
stat kernel 1084866560
stat file 7657439232
scope 442119b5389474be4259209148c71996c0cc9b1c95520f82c114d29e29b238aa
mem 496406528
stat anon 355356672
stat kernel 72114176
slice max 10737418240
slice anon 1654714368
slice kernel 1124061184
";

#[test]
fn each_other_s_process_memory_is_anon_and_kernel_and_the_shared_cap_s_use_is_its_slice_s() {
    let scopes = parse(STAT_READING);
    assert_eq!(scopes.len(), 2);
    assert_eq!(scopes[0].proc(), Some(2_187_231_232));
    assert_eq!(scopes[1].proc(), Some(427_470_848));
    let mut row = json!({});
    add(
        &mut row,
        Ok(STAT_READING.to_owned()),
        Some(9_844_670_464),
        0,
        &mut Last::new(),
    );
    assert_eq!(row["own_scope"], "d0f463e1a723");
    assert_eq!(row["others"][0]["proc"], 427_470_848_u64);
    assert_eq!(row["others"][0]["mem"], 496_406_528_u64);
    assert_eq!(
        row["shared"],
        json!({"max": 10_737_418_240_u64, "used": 2_778_775_552_u64})
    );
    // no single own match: the others unknown, the shared cap still read (it needs no match)
    let mut row = json!({});
    add(
        &mut row,
        Ok(STAT_READING.to_owned()),
        Some(1),
        0,
        &mut Last::new(),
    );
    assert!(row.get("others_unknown").is_some());
    assert_eq!(row["shared"]["used"], 2_778_775_552_u64);
    // a slice with no cap (`max`) or a reading without one: no `shared`
    let uncapped = STAT_READING.replace("slice max 10737418240", "slice max max");
    let mut row = json!({});
    add(
        &mut row,
        Ok(uncapped),
        Some(9_844_670_464),
        0,
        &mut Last::new(),
    );
    assert!(row.get("shared").is_none());
    let mut row = json!({});
    add(
        &mut row,
        Ok(READING.to_owned()),
        Some(8_929_959_936),
        0,
        &mut Last::new(),
    );
    assert!(row.get("shared").is_none());
    assert!(row["others"][0].get("proc").is_none());
}

#[test]
fn the_host_s_command_reads_every_scope_s_memory_stat_and_their_slice_once() {
    // the command run by sh over a fixture tree laid out as the host's is: two container scopes and a conmon one under
    // user-1001.slice/user@1001.service/claude.slice/claude-containers.slice
    let dir = l7r_base::tempdir::TempDir::new("others-script");
    let slice = dir.join("user-1001.slice/user@1001.service/claude.slice/claude-containers.slice");
    put(&slice.join("memory.max"), "10737418240\n");
    put(
        &slice.join("memory.stat"),
        "anon 30\nfile 999\nkernel 4\nkernel_stack 1\n",
    );
    for (id, cur, anon) in [("aaa", "100", "10"), ("bbb", "200", "20")] {
        let scope = slice.join(format!("libpod-{id}.scope"));
        put(&scope.join("memory.current"), cur);
        put(
            &scope.join("memory.stat"),
            &format!("anon {anon}\nfile 900\nkernel 2\n"),
        );
    }
    put(&slice.join("libpod-conmon-aaa.scope/memory.current"), "1");
    let script = super::SCRIPT.replace("/sys/fs/cgroup/user.slice", &dir.to_string_lossy());
    let out = call(&words(&["sh", "-c", &script]), Duration::from_secs(10)).unwrap();
    let mut scopes = parse(&out);
    scopes.sort_by(|a, b| a.id.cmp(&b.id));
    assert_eq!(scopes.len(), 2, "{out}");
    assert_eq!((scopes[0].mem, scopes[0].proc()), (Some(100), Some(12)));
    assert_eq!((scopes[1].mem, scopes[1].proc()), (Some(200), Some(22)));
    assert_eq!(super::shared(&out), Some((10_737_418_240, 34)), "{out}");
    assert_eq!(out.matches("slice max").count(), 1, "{out}");
}

// A line of no tag the reading knows is passed over; a group id past a pid's range is sent nothing.
#[test]
fn an_unknown_tag_is_passed_over_and_a_group_past_a_pid_is_not_signalled() {
    let scopes = parse("scope a\nweird 1\nmem 5\n");
    assert_eq!((scopes.len(), scopes[0].mem), (1, Some(5)));
    super::kill_group(u32::MAX);
}
