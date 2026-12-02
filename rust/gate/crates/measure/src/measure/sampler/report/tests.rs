//! The builder-count columns (461 T163): the largest process outside the builds sampled, and the report's code builders, hours,
//! hand-ins, slot waits and largest process, read from fixture pool and event logs beside fixture samples.

use std::time::{Duration, UNIX_EPOCH};

use serde_json::{json, Value};

use super::super::sample;
use super::super::tests::{put, report, row, world};

#[test]
fn a_sample_names_the_largest_process_outside_the_builds() {
    let (dir, env) = world("largest");
    let status = |kb: u64| format!("Name:\tx\nVmPeak:\t 99999999 kB\nVmRSS:\t {kb} kB\n");
    for (pid, comm, kb) in [
        ("20", "rust-analyzer", 3_000_000),
        ("21", "claude", 900_000),
        ("22", "rustc", 9_000_000),
        ("23", "measure-0a1b2c3", 8_000_000),
        ("25", "ld.lld", 7_000_000),
    ] {
        put(&env.proc.join(pid).join("comm"), &format!("{comm}\n"));
        put(&env.proc.join(pid).join("status"), &status(kb));
    }
    // a test binary: its program under a target directory, whatever its name
    let bin = dir.join("tree/target/debug/deps/measure-0a1b2c3");
    put(&bin, "");
    std::os::unix::fs::symlink(&bin, env.proc.join("23/exe")).unwrap();
    // a process with no status, and one whose status gives no size: no size, no candidate
    put(&env.proc.join("24/comm"), "kthreadd\n");
    put(&env.proc.join("26/comm"), "zombie\n");
    put(&env.proc.join("26/status"), "Name:\tzombie\n");
    // its command line, NUL-separated, read as words (461 T209: an l7r-gate of 1.23 GiB, 2026-11-29, could not be told apart)
    put(
        &env.proc.join("20/cmdline"),
        "/usr/bin/rust-analyzer\0--log\0x\0",
    );
    let got = sample(&env, 1_795_694_400);
    assert_eq!(
        (
            &got["top"],
            &got["top_rss"],
            &got["top_pid"],
            &got["top_args"]
        ),
        (
            &json!("rust-analyzer"),
            &json!(3_000_000_u64 * 1024),
            &json!(20),
            &json!("/usr/bin/rust-analyzer --log x")
        )
    );
    // a command line past the cap: cut at a character's boundary, an ellipsis after it
    let long = format!(
        "{}\0{}",
        "a".repeat(super::super::ARGS_CAP - 1),
        "\u{e9}".repeat(4)
    );
    put(&env.proc.join("20/cmdline"), &long);
    let cut = sample(&env, 1_795_694_400)["top_args"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        cut,
        format!("{} ...", "a".repeat(super::super::ARGS_CAP - 1))
    );
    // no command line (a kernel thread's is empty): the pid alone, no args field
    put(&env.proc.join("20/cmdline"), "");
    let bare_args = sample(&env, 1_795_694_400);
    assert_eq!(
        (&bare_args["top_pid"], bare_args.get("top_args")),
        (&json!(20), None)
    );
    // none but the builds' own: no field
    std::fs::remove_dir_all(env.proc.join("20")).unwrap();
    std::fs::remove_dir_all(env.proc.join("21")).unwrap();
    let bare = sample(&env, 1_795_694_400);
    let none = (bare.get("top"), bare.get("top_rss"), bare.get("top_pid"));
    assert_eq!(none, (None, None, None));
    // two of one size: the name first in order is the one named, whatever the directory's order
    for (pid, comm) in [("30", "zeta"), ("31", "alpha")] {
        put(&env.proc.join(pid).join("comm"), &format!("{comm}\n"));
        put(&env.proc.join(pid).join("status"), &status(500));
    }
    let tied = sample(&env, 1_795_694_400);
    assert_eq!(
        (&tied["top"], &tied["top_rss"]),
        (&json!("alpha"), &json!(500_u64 * 1024))
    );
}

#[test]
fn the_waits_beside_are_read_in_time_order_past_a_log_that_cannot_be_read() {
    let (dir, env) = world("beside");
    let tree = dir.join("b1").to_string_lossy().into_owned();
    put(
        &env.common.join("builder-pool.log"),
        &(json!({"utc": "2026-11-26T11:59:00Z", "event": "brief", "tree": tree, "detail": "461 T1", "kind": "fix"}).to_string() + "\n"),
    );
    let wait = |t0: &str, t1: &str| {
        json!({"ev": "Phase", "step": "slot-wait", "t0": t0, "t1": t1, "clone": tree}).to_string()
    };
    let events = env.common.join("l7r-events");
    put(
        &events.join("461-a.jsonl"),
        &format!(
            "{}\n{}\n",
            wait("2026-11-26T12:05:00.000Z", "2026-11-26T12:05:30.000Z"),
            wait("2026-11-26T12:00:00.000Z", "2026-11-26T12:01:00.000Z")
        ),
    );
    // a directory named as a log: no text to read, passed over
    std::fs::create_dir_all(events.join("462-b.jsonl")).unwrap();
    let got = super::beside::read(&env.common, 0.0);
    let seconds: Vec<f64> = got.waits.iter().map(|w| w.1).collect();
    assert_eq!(seconds, [60.0, 30.0]);
    assert!(got.waits[0].0 < got.waits[1].0);
}

/// A sampler's line at `secs` past noon with these holders and, where given, the largest process outside the builds.
fn held_row(secs: u64, anon: f64, held: &[&str], top: Option<(&str, u64)>) -> String {
    let mut v: Value = serde_json::from_str(&row(secs, anon, 0.0, 1.0, 0)).unwrap();
    v["held"] = json!(held);
    if let Some((comm, rss)) = top {
        v["top"] = json!(comm);
        v["top_rss"] = json!(rss);
        // a sample before 461 T209 gave no pid: the claude row stands for one
        if comm != "claude" {
            v["top_pid"] = json!(4242);
        }
    }
    v.to_string()
}

#[test]
fn a_row_splits_out_the_measurements_and_books_its_hours_hand_ins_waits_and_largest_process() {
    let (dir, env) = world("beside");
    let held = ["461 T1", "461 T2"];
    let mut text: Vec<String> = (0..13_u64)
        .map(|i| {
            let anon = if i == 6 { 9.5 } else { 2.0 };
            let top = match i {
                3 => Some(("rust-analyzer", 3 << 30)),
                5 => Some(("claude", 1 << 30)),
                _ => None,
            };
            held_row(i * 10, anon, &held, top)
        })
        .collect();
    // then T2's tree released: two samples with one held
    text.extend([130, 140].map(|secs| held_row(secs, 2.0, &held[..1], None)));
    put(&env.samples(), &(text.join("\n") + "\n"));
    let tree = |n: &str| dir.join(n).to_string_lossy().into_owned();
    let pool = [
        json!({"utc": "2026-11-26T11:59:00Z", "event": "take", "tree": tree("b1"), "detail": "461 T1"}),
        json!({"utc": "2026-11-26T11:59:00Z", "event": "brief", "tree": tree("b1"), "detail": "461 T1", "kind": "fix"}),
        json!({"utc": "2026-11-26T11:59:01Z", "event": "brief", "tree": tree("b2"), "detail": "461 T2", "kind": "measurement"}),
        json!({"utc": "2026-11-26T11:00:00Z", "event": "done", "tree": tree("b9"), "detail": "461 T9"}),
        json!({"utc": "2026-11-26T12:00:35Z", "event": "done", "tree": tree("b3"), "detail": "461 T3", "handed_in": true}),
        // T2's hand-in, the second before its release: booked to the sample before it, two held
        json!({"utc": "2026-11-26T12:02:05Z", "event": "done", "tree": tree("b2"), "detail": "461 T2", "handed_in": true}),
    ];
    let lines: Vec<String> = pool.iter().map(Value::to_string).collect();
    put(
        &env.common.join("builder-pool.log"),
        &(lines.join("\n") + "\nnot json\n"),
    );
    let wait = |clone: &str, scratch: bool| {
        let mut v = json!({"ev": "Phase", "src": "rust", "step": "slot-wait", "t0": "2026-11-26T12:00:05.000Z",
            "t1": "2026-11-26T12:01:05.000Z", "make": "builder-checks", "clone": clone});
        if scratch {
            v["scratch"] = json!(true);
        }
        v.to_string()
    };
    // the pool tree's wait counts, NUL bytes and all; the clone's own, a scratch wait and another step do not
    let events = env.common.join("l7r-events");
    put(
        &events.join("461-landing-lane.jsonl"),
        &format!(
            "{}\u{0}\n{}\n{}\n{}\n{{\"slot-wait\" broken\n",
            wait(&tree("b1"), false),
            wait(&tree("diagram-backlog"), false),
            wait(&tree("b1"), true),
            wait(&tree("b1"), false).replace("\"slot-wait\"", "\"build\""),
        ),
    );
    // a log last written long before the window is not read
    let old = events.join("400-old.jsonl");
    put(&old, &(wait(&tree("b1"), false) + "\n"));
    std::fs::File::options()
        .write(true)
        .open(&old)
        .unwrap()
        .set_modified(UNIX_EPOCH + Duration::from_secs(1_600_000_000))
        .unwrap();
    put(&events.join("samples-note.txt"), &wait(&tree("b1"), false));
    let out = report(&env, &[]);
    let got: Vec<&str> = out.lines().collect();
    let columns = "  held | code | samples | hours | anon GiB median / 90th / 95th / peak |";
    assert_eq!(&got[1][..columns.len()], columns);
    // one held after the release: its one span of 10 s, no hand-in; the span into it is the two-held row's
    let one = (
        &got[3][..30],
        got[3].rsplit(" | ").take(3).collect::<Vec<_>>(),
    );
    assert_eq!(
        one,
        (
            "     1 |    1 |       2 | 0.00",
            vec!["-", "0.00", "0, 0.00"]
        )
    );
    // two held, one a measurement; thirteen spans, 130 s; two hand-ins over 130/3600 h; one minute's wait over 260/3600 tree-hours
    assert_eq!(got[4], "     2 |    1 |      13 | 0.04 | 2.00 / 2.00 / 9.50 / 9.50 | 95% | 1 | 1 | 0.0 / 0.0 | 0.0 | 1.0 / 1.0 / 1.0 | 0.0x | 12 | 1 | 2, 55.38 | 13.85 | rust-analyzer (pid 4242) 3.00 GiB");
    let all: Vec<&str> = got[2].rsplit(" | ").take(3).collect();
    assert_eq!(
        all,
        ["rust-analyzer (pid 4242) 3.00 GiB", "13.33", "2, 51.43"]
    );
    // the brief comes after the samples: no kind yet, so a code builder
    let late = pool[2].to_string().replace("11:59:01", "13:00:00");
    put(
        &env.common.join("builder-pool.log"),
        &(lines[..2].join("\n") + "\n" + &late + "\n"),
    );
    let out = report(&env, &[]);
    assert!(out.contains("\n     2 |    2 |      13 | 0.04 | "), "{out}");
}

/// 471 T09: a row a count of pool trees AT WORK - a build, test, lint or cover span over the sample - beside the rows by trees held.
#[test]
fn a_row_for_each_count_of_trees_at_work() {
    let (dir, env) = world("at-work");
    let held = ["461 T1", "461 T2"];
    let text: Vec<String> = (0..6_u64)
        .map(|i| held_row(i * 10, 2.0, &held, None))
        .collect();
    put(&env.samples(), &(text.join("\n") + "\n"));
    let tree = |n: &str| dir.join(n).to_string_lossy().into_owned();
    let brief = |n: &str, d: &str| {
        json!({"utc": "2026-11-26T11:59:00Z", "event": "brief", "tree": tree(n), "detail": d, "kind": "fix"}).to_string()
    };
    put(
        &env.common.join("builder-pool.log"),
        &format!("{}\n{}\n", brief("b1", "461 T1"), brief("b2", "461 T2")),
    );
    let span = |clone: &str, step: &str, (t0, t1): (&str, &str)| {
        json!({"ev": "Phase", "src": "rust", "step": step, "t0": format!("2026-11-26T12:00:{t0}.000Z"),
            "t1": format!("2026-11-26T12:00:{t1}.000Z"), "clone": tree(clone)})
        .to_string()
    };
    // b1 builds over the samples at 10 and 20 s, b2 runs a cover pass over 20 s; the gate's own tool build, a slot wait and the
    // clone's own build (no pool tree) are no work, nor a work span with no end
    let open = json!({"ev": "Phase", "src": "rust", "step": "build", "t0": "2026-11-26T12:00:05.000Z", "clone": tree("b2")});
    let lines = [
        open.to_string(),
        span("b1", "build", ("05", "25")),
        span("b2", "cover-run", ("15", "25")),
        span("b1", "tool-build", ("28", "45")),
        span("b2", "slot-wait", ("28", "45")),
        span("diagram-backlog", "build", ("28", "55")),
    ];
    put(
        &env.common.join("l7r-events/461-a.jsonl"),
        &(lines.join("\n") + "\n"),
    );
    let out = report(&env, &[]);
    let got: Vec<&str> = out.lines().collect();
    let at = got
        .iter()
        .position(|l| l.starts_with("  work |    - | samples |"))
        .expect("the at-work rows' header");
    let rows: Vec<&str> = got[at + 1..at + 4].iter().map(|l| &l[..25]).collect();
    assert_eq!(
        rows,
        [
            "     0 |    - |       4 |",
            "     1 |    - |       1 |",
            "     2 |    - |       1 |"
        ]
    );
    assert!(got[at - 1]
        .starts_with("  at work = the pool trees with a build, test, lint or cover Phase span"));
    // the held rows stand as they were: one row, six samples at two held
    assert!(got[3].starts_with("     2 |    2 |       6 |"), "{out}");
}
