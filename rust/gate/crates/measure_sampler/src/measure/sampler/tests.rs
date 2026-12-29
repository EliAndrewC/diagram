// The sampler on fixture cgroup and `/proc` files, its loop on a clock of the test's, its start and stop on a real process that
// names itself as the sampler does, and the report's arithmetic on fixture samples and hand-made logs.

use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{self, Tree};
use serde_json::{json, Value};

use crate::measure::usage_log::{self, Homes};

use super::{began, cli, exec_live, sample, verb, work, Env, DIR, FILE, KEPT, PID};

pub(super) fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// The tests' re-run: each argv it is asked for a line of `exec-argv` in the `--common` directory it names, and the re-run failed.
fn told(argv: &[String]) -> std::io::Error {
    let common = argv.iter().skip_while(|a| *a != "--common").nth(1).unwrap();
    super::append(&Path::new(common).join("exec-argv"), &argv.join(" "));
    std::io::Error::other("told")
}

pub(super) fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

// A git common directory with fixture cgroup and `/proc` files: 2 GiB anonymous of 10, two `rustc`, two pool trees held, and the
// lane's tree, which `held` leaves out.
pub(super) fn world(tag: &str) -> (TempDir, Env) {
    let dir = TempDir::new(&format!("sampler-{tag}"));
    let (common, cgroup, proc) = (dir.join("git"), dir.join("cgroup"), dir.join("proc"));
    put(
        &cgroup.join("memory.stat"),
        "anon_thp 0\nanon 2147483648\nfile 5\n",
    );
    put(&cgroup.join("memory.current"), "8589934592\n");
    put(&cgroup.join("memory.peak"), "9663676416\n");
    put(&cgroup.join("memory.max"), "10737418240\n");
    put(&cgroup.join("memory.pressure"), "some avg10=0.00 avg60=0.00 avg300=0.00 total=4000000\nfull avg10=0.00 avg60=0.00 avg300=0.00 total=1000000\n");
    put(
        &cgroup.join("memory.events"),
        "low 0\noom 0\noom_kill 3\noom_group_kill 0\n",
    );
    put(&proc.join("loadavg"), "15.74 14.47 12.12 8/1625 65265\n");
    put(&proc.join("pressure/cpu"), "some avg10=8.95 avg60=9.13 avg300=8.84 total=7000000\nfull avg10=0.00 avg60=0.00 avg300=0.00 total=0\n");
    for (pid, comm) in [
        ("11", "rustc"),
        ("12", "rustc"),
        ("13", "cargo"),
        ("self", "rustc"),
    ] {
        put(&proc.join(pid).join("comm"), &format!("{comm}\n"));
    }
    std::fs::create_dir_all(&common).unwrap();
    let tree = |n: &str, tasks: &[&str]| Tree {
        tree: dir.join(n),
        feature: "451".to_owned(),
        tasks: words(tasks),
        since: "2026-11-26T12:00:00Z".to_owned(),
    };
    builder_pool::write(
        &common,
        &[
            tree("b1", &["T274"]),
            tree("b2", &[]),
            tree("b3", &["T1", "T2"]),
            // a light builder compiles nothing, so it is not one of the builders whose count these samples step
            tree("light1", &["T9"]),
            Tree {
                feature: String::new(),
                ..tree("land", &[builder_pool::LANE])
            },
        ],
    )
    .unwrap();
    let env = Env {
        common,
        cgroup,
        proc,
        sys: dir.join("sys"),
        every_s: 10,
        max_s: 3600,
        max_bytes: 1 << 20,
        cores: 22,
        margin_gib: None,
        slots: dir.join("slots"),
        worker: Vec::new(),
        wait_ms: 3_000,
        exe: None,
        first: None,
        exec: told,
        host_diag: Vec::new(),
        host_timeout_ms: 1000,
        ceiling: Some(4),
        usage: crate::measure::usage_log::Homes::default(),
    };
    (dir, env)
}

pub(super) fn lines(path: &Path) -> Vec<String> {
    super::read(path).lines().map(str::to_owned).collect()
}

#[test]
fn a_sample_reads_the_cgroup_and_proc_and_leaves_out_what_its_file_does_not_give() {
    let (_dir, env) = world("sample");
    assert_eq!(
        sample(&env, 1_795_694_400),
        json!({
            "utc": "2026-11-26T12:00:00Z", "anon": 2_147_483_648_u64, "cur": 8_589_934_592_u64, "peak": 9_663_676_416_u64,
            "max": 10_737_418_240_u64, "mem_some_us": 4_000_000, "mem_full_us": 1_000_000, "cpu_some_us": 7_000_000,
            "load1": 15.74, "cores": 22, "oom_kill": 3, "rustc": 2, "held": ["451 T274", "451 T1,T2"], "kinds": {},
            "pid_top": [{"comm": "rustc", "procs": 2, "threads": 2}, {"comm": "cargo", "procs": 1, "threads": 1}],
            "host": {"cpu_some": [8.95, 9.13, 8.84]}, "own": {"mem_full": [0.0, 0.0, 0.0]}
        })
    );
    // how fast the processor is let run, where the host shows it
    let speed = "devices/system/cpu/cpu0/cpufreq/scaling_cur_freq";
    put(&env.sys.join(speed), "650000\n");
    assert_eq!(sample(&env, 0)["cpu_ghz"], 0.65);
    std::fs::remove_dir_all(&env.sys).unwrap();
    // no limit, no CPU pressure file, no pool, a pressure file with no such line: left out, never a zero
    put(&env.cgroup.join("memory.max"), "max\n");
    put(&env.cgroup.join("memory.pressure"), "some avg10=0.00\n");
    std::fs::remove_file(env.proc.join("pressure/cpu")).unwrap();
    std::fs::remove_file(env.common.join(builder_pool::FILE)).unwrap();
    let bare = sample(&env, 0);
    let keys: Vec<&String> = bare.as_object().unwrap().keys().collect();
    assert_eq!(
        keys,
        [
            "utc", "anon", "cur", "peak", "load1", "cores", "oom_kill", "rustc", "held", "kinds",
            "pid_top"
        ]
    );
    assert_eq!(bare["held"], json!([]));
}

#[test]
fn a_process_s_start_time_is_read_past_its_name_and_a_zombie_is_gone() {
    let (_dir, env) = world("began");
    let stat = |state: &str| {
        format!("7 (a b) c) {state} 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 4242 20 21\n")
    };
    put(&env.proc.join("7/stat"), &stat("S"));
    assert_eq!(began(&env.proc, 7), Some(4242));
    put(&env.proc.join("7/stat"), &stat("Z"));
    assert_eq!(began(&env.proc, 7), None);
    assert_eq!(began(&env.proc, 8), None);
    // this process, in the real /proc
    assert!(began(Path::new("/proc"), std::process::id()).is_some());
}

// The loop on a clock that moves ten seconds a reading and a nap that counts.
pub(super) fn looped(env: &Env, nap: &mut dyn FnMut(u64)) -> &'static str {
    let mut at = 1_795_694_390;
    let mut clock = || {
        at += 10;
        at
    };
    work(env, (77, 4242), &mut clock, nap)
}

#[test]
fn the_loop_samples_until_its_hours_are_up_and_removes_its_pid_file() {
    let (_dir, mut env) = world("hours");
    env.max_s = 30;
    let mut naps = Vec::new();
    let why = looped(&env, &mut |s| naps.push(s));
    assert_eq!(why, "its hours are up (KARO_SAMPLE_MAX_H)");
    // the clock reads :00 at the start, then :10 and :20 (a sample and a nap each), then :30, thirty seconds on: the end
    let rows = lines(&env.samples());
    assert_eq!((rows.len(), naps), (2, vec![10, 10]));
    assert!(
        rows[0].contains("\"utc\":\"2026-11-26T12:00:10Z\"")
            && rows[0].contains("\"anon\":2147483648")
    );
    assert!(!env.common.join(PID).exists());
    let log = lines(&env.common.join(DIR).join("sampler.log"));
    assert_eq!(
        log[0],
        "2026-11-26T12:00:00Z pid 77 started, a sample every 10 s"
    );
    assert_eq!(
        log[1],
        "2026-11-26T12:00:40Z pid 77 ended: its hours are up (KARO_SAMPLE_MAX_H)"
    );
}

// Would catch the hours asked before the size bound: on a loaded machine one slow sample can use up a short run's hours, and the
// file past its bound would not be said. Here the clock reads :00 at the start, :10 at the one sample and :20 after it, the 20 s
// hours up and the file past its bound together.
#[test]
fn a_file_past_its_bound_is_said_even_when_its_hours_are_up_too() {
    let (_dir, mut env) = world("both");
    env.max_s = 20;
    env.max_bytes = 1;
    let why = looped(&env, &mut |_| ());
    assert_eq!(
        why,
        "the samples file is past its size bound - the next start begins a new one"
    );
    assert_eq!(lines(&env.samples()).len(), 1);
}

#[test]
fn the_loop_ends_at_the_size_bound_and_when_the_pid_file_names_another() {
    let (_dir, mut env) = world("bound");
    env.max_bytes = 800;
    let why = looped(&env, &mut |_| ());
    assert_eq!(
        why,
        "the samples file is past its size bound - the next start begins a new one"
    );
    // each line is under 800 bytes and two are over: the second sample passed the bound, the third was never taken
    assert_eq!(lines(&env.samples()).len(), 2);
    assert!(!env.common.join(PID).exists());
    // another sampler writes the pid file during the first nap: this one ends and leaves the file to it
    let (_dir, env) = world("replaced");
    let pid = env.common.join(PID);
    let why = looped(&env, &mut |_| std::fs::write(&pid, "78 1\n").unwrap());
    assert_eq!(
        why,
        "the pid file no longer names it (stopped, or another sampler took its place)"
    );
    assert_eq!(
        (lines(&env.samples()).len(), super::read(&pid).as_str()),
        (1, "78 1\n")
    );
}

// A stand-in sampler that names itself as the real one does - its pid and start time into the pid file - and waits.
fn stand_in(common: &Path) -> Vec<String> {
    let script =
        "set -- $(sed 's/.*) //' /proc/$$/stat); echo \"$$ ${20}\" > \"$0\"; exec sleep 60";
    words(&["sh", "-c", script, &common.join(PID).to_string_lossy()])
}

// One look every 2 ms, for 5 s at most; no branch a quick ending leaves unreached.
pub(super) fn within_5_s(mut so: impl FnMut() -> bool) -> bool {
    (0..2_500).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(2));
        so()
    })
}

pub(super) fn real(tag: &str) -> (TempDir, Env) {
    let (dir, mut env) = world(tag);
    env.proc = PathBuf::from("/proc");
    env.worker = stand_in(&env.common);
    std::fs::create_dir_all(env.common.join(DIR)).unwrap();
    (dir, env)
}

#[test]
fn a_second_start_says_one_is_running_and_a_stop_ends_it() {
    let (_dir, env) = real("start");
    let first = verb(&words(&["start"]), &env);
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert!(first.stderr.starts_with("sampler: started (pid "));
    assert!(first.stderr.contains("for at most 1 h"), "{}", first.stderr);
    let pid = super::running(&env).unwrap();
    let again = verb(&words(&["start"]), &env);
    assert_eq!(again.code, 0);
    assert!(again
        .stderr
        .starts_with(&format!("sampler: one is running (pid {pid})")));
    assert_eq!(super::running(&env), Some(pid));
    let status = verb(&words(&["status"]), &env);
    assert!(status.stderr.starts_with(&format!(
        "sampler: running (pid {pid}), a sample every 10 s\n"
    )));
    assert!(status
        .stderr
        .contains("holds 0 lines, 0 bytes (its bound 1048576)\nsampler: last, nothing logged\n"));
    let stopped = verb(&words(&["stop"]), &env);
    assert!(stopped
        .stderr
        .starts_with(&format!("sampler: stopped (pid {pid})")));
    assert!(!env.common.join(PID).exists());
    // the process itself is ended: gone, or a zombie until this test's process reaps it
    assert!(within_5_s(|| began(&env.proc, pid).is_none()));
    assert_eq!(
        verb(&words(&["stop"]), &env).stderr,
        "sampler: none is running\n"
    );
    let status = verb(&words(&["status"]), &env);
    assert!(status
        .stderr
        .starts_with("sampler: none is running - make sampler-start"));
    assert!(status
        .stderr
        .contains(&format!("pid {pid} stopped (make sampler-stop)\n")));
}

#[test]
fn a_dead_sampler_is_replaced_and_a_file_past_its_bound_is_moved_aside() {
    let (_dir, mut env) = real("dead");
    env.max_bytes = 10;
    put(&env.common.join(PID), "999999999 5\n");
    put(&env.samples(), "{\"old\": true}\n");
    let r = verb(&words(&["start"]), &env);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stderr.starts_with("sampler: the one the pid file named (pid 999999999) is gone - replaced\nsampler: the samples file was past its bound (10 bytes): moved to "), "{}", r.stderr);
    assert!(r.stderr.contains("\nsampler: started (pid "));
    assert_eq!(
        super::read(&env.samples().with_file_name(KEPT)),
        "{\"old\": true}\n"
    );
    assert!(!env.samples().exists());
    assert_eq!(verb(&words(&["stop"]), &env).code, 0);
}

#[test]
fn a_sampler_that_cannot_start_or_never_names_itself_is_said() {
    let (_dir, mut env) = real("fail");
    env.worker = words(&["/no/such/program"]);
    let r = verb(&words(&["start"]), &env);
    assert_eq!(r.code, 1);
    assert!(r
        .stderr
        .starts_with("sampler: not started (/no/such/program: "));
    env.worker = Vec::new();
    assert_eq!(
        verb(&words(&["start"]), &env).stderr,
        "sampler: not started (no program)\n"
    );
    env.worker = words(&["true"]);
    env.wait_ms = 20;
    let r = verb(&words(&["start"]), &env);
    assert_eq!(r.code, 1);
    assert!(r
        .stderr
        .starts_with("sampler: started, but it has not written "));
}

#[test]
fn run_is_the_loop_as_this_process_and_the_door_finds_the_common_directory() {
    let (dir, mut env) = world("run");
    env.proc = PathBuf::from("/proc");
    env.every_s = 0;
    env.max_bytes = 1;
    // were the bound broken, the loop would write as fast as it can: its seconds end it then
    env.max_s = 2;
    let r = verb(&words(&["run"]), &env);
    assert_eq!(r.stderr, "sampler: ended - the samples file is past its size bound - the next start begins a new one\n");
    assert_eq!(lines(&env.samples()).len(), 1);
    let log = super::read(&env.common.join(DIR).join("sampler.log"));
    assert!(log.contains(&format!("pid {} started", std::process::id())),);
    assert_eq!(verb(&words(&["nonsense"]), &env).code, 2);
    assert_eq!(verb(&[], &env).code, 2);
    // the door: the common directory named, or the one the working directory is in
    let named = cli(
        &words(&["status", "--common", &env.common.to_string_lossy()]),
        &dir,
    );
    assert!(named
        .stderr
        .contains(&format!("{} holds 1 lines", env.samples().display())));
    let repo = karo_gate_core::ci::fixtures::held_repo("sampler-door");
    let root = repo.to_path_buf();
    let found = cli(&words(&["status"]), &root);
    assert_eq!(found.code, 0);
    assert!(found.stderr.contains(&format!(
        "{} holds 0 lines",
        root.join(".git").join(DIR).join(FILE).display()
    )));
    assert_eq!(cli(&words(&["status"]), &dir).code, 2);
}

// A sampler's line at `secs` past noon: `anon` in GiB, the memory stall so far in seconds, the load, the trees held.
pub(super) fn row(secs: u64, anon: f64, stall: f64, load: f64, held: usize) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a fixture's whole bytes"
    )]
    let bytes = (anon * 1_073_741_824.0) as u64;
    json!({
        "utc": super::utc(1_795_694_400 + secs), "anon": bytes, "cur": bytes * 2, "peak": 9_663_676_416_u64,
        "max": 10_737_418_240_u64, "mem_some_us": (stall * 1e6).round(), "mem_full_us": (stall * 5e5).round(),
        "cpu_some_us": (stall * 2e6).round(), "load1": load, "cores": 22, "oom_kill": secs / 100, "rustc": secs / 10,
        "held": vec!["451 T1"; held]
    })
    .to_string()
}

pub(super) fn report(env: &Env, args: &[&str]) -> String {
    let r = verb(&words(&[&["report"], args].concat()), env);
    assert_eq!((r.code, r.stderr.as_str()), (0, ""));
    r.stdout
}

#[test]
fn the_report_s_rows_are_the_counts_held_and_its_arithmetic_holds() {
    let (_dir, env) = world("report");
    // the file before: one sample, three hours earlier. Then twenty a held count of 2 (anon 1.0 .. 2.9 GiB, load 1 .. 20), the
    // memory stall rising 0.5 s a sample; then, 200 s later (a gap), four at 3 held, one of them over the 7 GiB margin
    put(
        &env.samples().with_file_name(KEPT),
        &format!(
            "{}\nnot a sample\n{{\"utc\": \"2026-11-26T09:00:01Z\"}}\n",
            row(0, 0.5, 0.0, 0.5, 1).replace("T12:", "T09:")
        ),
    );
    let mut text = String::new();
    for i in 0..20_u32 {
        text.push_str(&row(
            u64::from(i) * 10,
            1.0 + f64::from(i) * 0.1,
            f64::from(i) * 0.5,
            f64::from(i + 1),
            2,
        ));
        text.push('\n');
    }
    for (i, anon) in [(0_u32, 3.0), (1, 7.5), (2, 4.0), (3, 5.0)] {
        text.push_str(&row(
            400 + u64::from(i) * 10,
            anon,
            20.0 + f64::from(i),
            44.0,
            3,
        ));
        text.push('\n');
    }
    put(&env.samples(), &text);
    let out = report(&env, &["--since", "2026-11-26T12:00:00Z"]);
    let got: Vec<&str> = out.lines().collect();
    assert_eq!(got[0], format!("sampler-report: {} - 24 samples, 2026-11-26T12:00:00Z to 2026-11-26T12:07:10Z (7.2 minutes); memory.max 10.00 GiB, 22 cores, margin 7.00 GiB (the limit less 3, a GUESS; KARO_MEM_MARGIN_GIB sets one)", env.samples().display()));
    // held 2: median of 1.0..2.9 is the mean of 1.9 and 2.0; the 95th of twenty is the 19th, 2.8; nineteen rises of 0.5 s
    assert_eq!(got[3], "     2 |    2 |      20 | 0.05 | 1.95 / 2.70 / 2.80 / 2.90 | 29% | 0 | 0 | 9.5 / 4.8 | 19.0 | 10.5 / 19.0 / 20.0 | 0.9x | 19 | 1 | 0, 0.00 | 0.00 | -");
    // held 3: the pair across the gap is in no row, so three rises of 1 s; 4.0 and 5.0 are the middle two of four
    assert_eq!(got[4], "     3 |    3 |       4 | 0.01 | 4.50 / 7.50 / 7.50 / 7.50 | 75% | 0 | 1 | 3.0 / 1.5 | 6.0 | 44.0 / 44.0 / 44.0 | 2.0x | 43 | 0 | 0, 0.00 | 0.00 | -");
    assert_eq!(got[2], "   all |    - |      24 | 0.06 | 2.15 / 4.00 / 5.00 / 7.50 | 75% | 0 | 1 | 12.5 / 6.2 | 25.0 | 12.5 / 44.0 / 44.0 | 2.0x | 43 | 1 | 0, 0.00 | 0.00 | -");
    // the sampled memory.current peak (twice 7.5 GiB) is over the cgroup's memory.peak of 9 GiB: said
    assert!(got[5].starts_with("  memory.current: sampled peak 15.00 GiB; the cgroup's memory.peak 9.00 GiB at the last sample, risen 0.00 GiB in the window - DISAGREE"), "{}", got[5]);
    assert!(got[6].starts_with("  gaps: 1 (two samples more than 120 s apart"));
    assert!(got[6].ends_with("lines that are no sample: 2"));
    // the whole of both files: the earlier file's sample is the row held 1, its two bad lines counted; a window with nothing
    let whole = report(&env, &[]);
    assert!(whole.contains("\n     1 |    1 |       1 | 0.00 | 0.50 / 0.50 / 0.50 / 0.50 | 5% | 0 | 0 | - / - | - | 0.5 / 0.5 / 0.5 | 0.0x | 0 | - | 0, - | - | -\n"), "{whole}");
    assert!(whole.contains("gaps: 2 (") && whole.contains("lines that are no sample: 2\n"),);
    let until = report(
        &env,
        &[
            "--since",
            "2026-11-26T12:00:00Z",
            "--until",
            "2026-11-26T12:03:10Z",
        ],
    );
    assert!(until.contains(" - 20 samples, ") && until.contains("sampled peak 5.80 GiB; the cgroup's memory.peak 9.00 GiB at the last sample, risen 0.00 GiB in the window - agree\n"), "{until}");
    let none = report(&env, &["--since", "2027-01-01T00:00:00Z"]);
    assert_eq!(
        none,
        format!(
            "sampler-report: {} - no sample in the window (2 lines that are none)\n",
            env.samples().display()
        )
    );
}

// Would catch a margin that is the same whatever the limit: a 6 GiB sample under a limit lowered to 8 would not be counted over.
#[test]
fn the_margin_is_each_sample_s_own_limit_less_three() {
    let (_dir, mut env) = world("report-limit");
    let at = |s: u32, slice: u64| {
        json!({"utc": format!("2026-11-26T12:00:{s:02}Z"), "anon": 6_u64 << 30, "max": 10_u64 << 30,
            "shared": {"max": slice << 30, "used": 1}, "held": ["a"]})
    };
    put(&env.samples(), &format!("{}\n{}\n", at(0, 10), at(10, 8)));
    let out = report(&env, &[]);
    assert!(out.contains("margin 5.00 GiB (the limit less 3"), "{out}");
    let over = |out: &str| {
        out.lines()
            .nth(2)
            .unwrap()
            .split(" | ")
            .nth(7)
            .unwrap()
            .to_owned()
    };
    assert_eq!(over(&out), "1", "{out}");
    env.margin_gib = Some(5.5);
    assert_eq!(over(&report(&env, &[])), "2");
}

#[test]
fn the_margin_set_is_the_command_s_own_then_the_record_s_and_none_at_0() {
    let state = serde_json::json!({"mem-margin-gib": {"state": "6.5"}});
    let (t, common) = karo_os::testkit::knobs::recorded("sampler-margin", &state);
    let row = r#"{"mem-margin-gib": {"takes": "number", "default": "0"}}"#;
    karo_os::testkit::knobs::listed(&t, row);
    assert_eq!(super::margin_gib("", &common), Some(6.5));
    assert_eq!(super::margin_gib("5.5", &common), Some(5.5));
    karo_os::testkit::knobs::write(t.path(), "{}");
    assert_eq!(super::margin_gib("", &common), None);
}

#[test]
fn the_report_reads_the_hand_logs_of_2026_11_26_a_table_a_file() {
    let (dir, env) = world("hand");
    let with = dir.join("mem-samples-two.log");
    let without = dir.join("mem-samples-three.log");
    put(&with, "2026-11-26T12:39:22Z anon=1073741824 cur=9116770304 peak=10725941248 mem_some_us=1000000 load=1.31 builders=2\n2026-11-26T12:39:32Z anon=3221225472 cur=9062125568 peak=10725941248 mem_some_us=3500000 load=2.50 builders=2\n");
    put(&without, "2026-11-26T13:37:06Z anon=2147483648 cur=9317040128 mem_some_us=285155204 load=0.94 oom_kill=0 rustc=4\n");
    let logs = format!("{} {}", with.display(), without.display());
    let out = report(&env, &["--log", &logs]);
    let got: Vec<&str> = out.lines().collect();
    // no memory.max and no cores in a hand log: the machine's, as the cgroup and the sampler's own count give them now
    assert!(got[0].starts_with("sampler-report: mem-samples-two.log - 2 samples, 2026-11-26T12:39:22Z to 2026-11-26T12:39:32Z (0.2 minutes); memory.max 10.00 GiB, 22 cores"), "{}", got[0]);
    assert_eq!(got[3], "     2 |    ? |       2 | 0.00 | 2.00 / 3.00 / 3.00 / 3.00 | 30% | 0 | 0 | 2.5 / - | - | 1.9 / 2.5 / 2.5 | 0.1x | - | - | 0, 0.00 | 0.00 | -");
    assert!(got[4].starts_with("  memory.current: sampled peak 8.49 GiB; the cgroup's memory.peak 9.99 GiB at the last sample"), "{}", got[4]);
    assert!(got[8].contains("no speed in these samples"));
    assert!(got[9].starts_with("sampler-report: mem-samples-three.log - 1 samples"));
    assert_eq!(got[12], "     ? |    ? |       1 | 0.00 | 2.00 / 2.00 / 2.00 / 2.00 | 20% | 0 | 0 | - / - | - | 0.9 / 0.9 / 0.9 | 0.0x | 4 | - | 0, - | - | -");
    assert_eq!(
        got[13],
        "  memory.current: sampled peak 8.68 GiB; no memory.peak in these samples"
    );
    // no limit anywhere, and a sample with no load
    std::fs::remove_file(env.cgroup.join("memory.max")).unwrap();
    put(&without, "2026-11-26T13:37:06Z anon=2147483648\n\n");
    let bare = report(&env, &["--log", &without.to_string_lossy()]);
    assert!(
        bare.contains("memory.max - GiB")
            && bare.contains(
                "\n   all |    - |       1 | 0.00 | 2.00 / 2.00 / 2.00 / 2.00 | - | 0 | 0 | - / - | - | - | 0.0x | - | - | 0, - | - | -\n"
            ),
    );
    // a log that is not there is named, exit 2, the others still read
    let r = verb(
        &words(&[
            "report",
            "--log",
            "/no/such.log",
            "--log",
            &with.to_string_lossy(),
        ]),
        &env,
    );
    assert_eq!(
        (r.code, r.stderr.as_str()),
        (2, "sampler-report: /no/such.log is no file\n")
    );
    assert!(r
        .stdout
        .starts_with("sampler-report: mem-samples-two.log - 2 samples"));
}

#[test]
fn a_counter_that_fell_is_a_gap_and_its_pair_is_booked_to_no_row() {
    let (_dir, env) = world("fell");
    // ten seconds apart throughout; the memory stall reads 5 s, then 1 s (the cgroup was made again), then 3 s
    let text = [(0, 5.0), (10, 1.0), (20, 3.0)].map(|(secs, stall)| row(secs, 2.0, stall, 1.0, 2));
    put(&env.samples(), &text.join("\n"));
    let out = report(&env, &[]);
    let got: Vec<&str> = out.lines().collect();
    // the fall is booked nowhere, and neither is that pair's rise of CPU stall; the one pair after it is: 2 s, 1 s and 4 s
    assert_eq!(got[3], "     2 |    2 |       3 | 0.00 | 2.00 / 2.00 / 2.00 / 2.00 | 20% | 0 | 0 | 2.0 / 1.0 | 4.0 | 1.0 / 1.0 / 1.0 | 0.0x | 2 | 0 | 0, 0.00 | 0.00 | -");
    assert!(
        got[5].starts_with("  gaps: 1 (two samples more than 120 s apart, or a counter that fell")
    );
}

// A world whose sampler runs `bin`: this process's `proc/self/exe` is the same file (a hard link, as the kernel's link is).
fn built(tag: &str) -> (TempDir, Env, PathBuf) {
    let (dir, mut env) = world(tag);
    let bin = dir.join("bin/karo-gate");
    put(&bin, "the old build");
    std::fs::hard_link(&bin, env.proc.join("self/exe")).unwrap();
    env.exe = Some(bin.clone());
    (dir, env, bin)
}

#[test]
fn a_rebuilt_binary_is_run_again_from_its_first_start_and_a_run_that_fails_samples_on() {
    let (_dir, mut env, bin) = built("rebuilt");
    env.max_s = 40;
    // the binary is rebuilt during the first nap: the samples at :20 and :30 each ask for the re-run, which fails, and sample on
    let mut naps = 0;
    let why = looped(&env, &mut |_| {
        naps += 1;
        if naps == 1 {
            std::fs::remove_file(&bin).unwrap();
            put(&bin, "the new build");
        }
    });
    assert_eq!(why, "its hours are up (KARO_SAMPLE_MAX_H)");
    assert_eq!(lines(&env.samples()).len(), 3);
    let argv = format!(
        "{} measure sampler run --common {} --first 1795694400",
        bin.display(),
        env.common.display()
    );
    assert_eq!(lines(&env.common.join("exec-argv")), [argv.clone(), argv]);
    // a binary half written (its path not there yet) is no rebuild: nothing asked, the samples go on
    let (_dir, mut env, bin) = built("building");
    env.max_s = 60;
    std::fs::remove_file(&bin).unwrap();
    looped(&env, &mut |_| ());
    assert!(!env.common.join("exec-argv").exists());
    assert_eq!(lines(&env.samples()).len(), 5);
}

#[test]
fn a_run_again_says_so_and_counts_its_hours_from_the_first_start() {
    let (_dir, mut env) = world("again");
    env.max_s = 3600;
    env.first = Some(1_795_694_400 - 3570);
    let pid = env.common.join(PID);
    let mut held = Vec::new();
    let why = looped(&env, &mut |_| held.push(super::read(&pid)));
    assert_eq!(why, "its hours are up (KARO_SAMPLE_MAX_H)");
    // thirty seconds left of its hour: two samples, its pid file its own throughout
    assert_eq!(
        (lines(&env.samples()).len(), held),
        (2, vec!["77 4242\n".to_owned(); 2])
    );
    assert_eq!(
        lines(&env.common.join(DIR).join("sampler.log"))[0],
        "2026-11-26T12:00:00Z pid 77 runs its rebuilt binary, a sample every 10 s (its hours from 2026-11-26T11:00:30Z)"
    );
}

#[test]
fn the_door_takes_the_first_start_and_the_real_re_run_says_why_it_failed() {
    let (_dir, env) = world("door-first");
    // first started at the epoch: its hours are up at once, on the live clock and this test's own binary (a door that dropped
    // `--first` would sample for twelve hours: the pid file taken away once a second has gone by ends it at its next sample instead)
    let pid = env.common.join(PID);
    let (ended, wait) = std::sync::mpsc::channel::<()>();
    let ender = std::thread::spawn(move || {
        let _ = wait.recv_timeout(std::time::Duration::from_secs(1));
        let _ = std::fs::remove_file(pid);
    });
    let r = cli(
        &words(&[
            "run",
            "--common",
            &env.common.to_string_lossy(),
            "--first",
            "0",
        ]),
        Path::new("/"),
    );
    drop(ended);
    ender.join().unwrap();
    assert_eq!(
        r.stderr,
        "sampler: ended - its hours are up (KARO_SAMPLE_MAX_H)\n"
    );
    let log = super::read(&env.common.join(DIR).join("sampler.log"));
    assert!(log.contains("runs its rebuilt binary, a sample every"));
    assert_eq!(exec_live(&[]).to_string(), "no program");
    assert_eq!(
        exec_live(&words(&["/no/such/program"])).kind(),
        std::io::ErrorKind::NotFound
    );
}

// A linked worktree of a checkout: `<checkout>/.git` the common directory holding the registry, whose coordinator's tree is
// `<checkout>/.worktrees/coordinator`, and `<checkout>/.worktrees/<role>` a tree whose `.git` is a file naming its git directory,
// whose `commondir` is `../..`. It is no git repository: the files alone say where everything is.
fn layout_world(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let dir = TempDir::new(&format!("sampler-layout-{tag}"));
    let checkout = dir.join("karo");
    let common = checkout.join(".git");
    for role in ["b1", builder_pool::COORDINATOR] {
        let gitdir = common.join("worktrees").join(role);
        put(&gitdir.join("commondir"), "../..\n");
        put(
            &checkout.join(".worktrees").join(role).join(".git"),
            &format!("gitdir: {}\n", gitdir.display()),
        );
    }
    crate::layout_world::coordinator_of(&checkout);
    let common = std::fs::canonicalize(&common).unwrap();
    (dir, checkout, common)
}

// Would catch the common directory asked of git, which refuses a tree that its files alone describe: a worktree's sampler is the
// checkout's one, read from the files (`layout::common_dir`).
#[test]
fn a_layout_tree_s_door_finds_the_checkout_s_common_directory() {
    let (_dir, checkout, common) = layout_world("door");
    let found = cli(&words(&["status"]), &checkout.join(".worktrees/b1"));
    assert_eq!(found.code, 0, "{}", found.stderr);
    let samples = common.join(DIR).join(FILE);
    assert!(
        found
            .stderr
            .contains(&format!("{} holds 0 lines", samples.display())),
        "{}",
        found.stderr
    );
}

// The ceiling is the builders' count the coordinator's tree records, the switch record's home.
#[test]
fn the_ceiling_is_the_count_the_switch_record_s_home_holds() {
    let (_dir, checkout, common) = layout_world("ceiling");
    let record = |home: &Path, count: &str| {
        let body = json!({karo_lane::tiers::BUILDER_COUNT: {"state": count}}).to_string();
        karo_os::testkit::knobs::write(home, &body);
    };
    record(
        &checkout.join(".worktrees").join(builder_pool::COORDINATOR),
        "3",
    );
    let (_w, mut env) = world("ceiling");
    env.ceiling = None;
    env.common.clone_from(&common);
    assert_eq!(env.ceiling(), 3);
}

mod contention;
mod kinds;
mod mem_use;
mod off_pool;
mod over;
mod pids;
mod pss;
mod stale;

// A stop or a start's replacement sends TERM to no pid that is not a sampler's - 0 (the caller's own group), 1 (init), past `i32`
// (which could be read as -1, every process). The target is asked of `term_target` and read through the shared guard's `arg`, so no
// signal is sent whatever the answer.
#[test]
fn a_sampler_s_term_targets_no_pid_but_its_own() {
    use karo_os::signal::{arg, Target};
    for refused in [0, 1, u32::MAX, 1 << 31] {
        assert_eq!(arg(super::term_target(refused)), None, "{refused}");
    }
    assert_eq!(super::term_target(4242), Target::Process(4242));
    assert_eq!(arg(super::term_target(4242)), Some(4242));
}

// A week of samples is kept: each start past the bound shifts the rotated files on (`.1` to `.2` ...) and drops only those last
// written over a week ago, and the report reads them all.
#[test]
fn a_rotation_keeps_the_files_before_it_for_a_week_and_the_report_reads_them_all() {
    let (_dir, mut env) = real("week");
    env.max_bytes = 10;
    let dir = env.common.join(DIR);
    put(&dir.join(KEPT), &format!("{}\n", row(0, 1.0, 0.0, 1.0, 1)));
    put(
        &dir.join("mem-samples.2.jsonl"),
        &format!("{}\n", row(0, 1.0, 0.0, 1.0, 1).replace("T12:", "T08:")),
    );
    // last written eight days ago: past the week, dropped
    put(&dir.join("mem-samples.3.jsonl"), "{\"stale\": true}\n");
    let eight_days = std::time::SystemTime::now() - std::time::Duration::from_secs(8 * 86_400);
    std::fs::File::options()
        .write(true)
        .open(dir.join("mem-samples.3.jsonl"))
        .unwrap()
        .set_modified(eight_days)
        .unwrap();
    put(&env.samples(), &format!("{}\n", row(10, 2.0, 0.0, 1.0, 1)));
    let r = verb(&words(&["start"]), &env);
    assert_eq!(verb(&words(&["stop"]), &env).code, 0);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("rotated files last written over a week ago, dropped: 1\n"),
        "{}",
        r.stderr
    );
    assert!(super::read(&dir.join(KEPT)).contains("T12:00:10Z"));
    assert!(super::read(&dir.join("mem-samples.2.jsonl")).contains("T12:00:00Z"));
    assert!(super::read(&dir.join("mem-samples.3.jsonl")).contains("T08:00:00Z"));
    assert!(!dir.join("mem-samples.4.jsonl").exists());
    let names: Vec<String> = super::files(&dir)
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names,
        [
            "mem-samples.3.jsonl",
            "mem-samples.2.jsonl",
            "mem-samples.1.jsonl",
            "mem-samples.jsonl"
        ]
    );
    // the report's samples are the three kept files', oldest first
    let text = report(&env, &[]);
    let span = " - 3 samples, 2026-11-26T08:00:00Z to 2026-11-26T12:00:10Z";
    assert!(text.contains(span), "{text}");
}

// The usage log's clock in these tests, 2026-12-19T14:00:00Z.
const NOW: u64 = 1_797_688_800;
const ACCOUNT: &str = "10d9fc9e-c80f-4835-a8a4-d792e885fba0";

// The usage log's homes under `dir`, logged in to [`ACCOUNT`].
fn homes(dir: &Path) -> Homes {
    let who = json!({"uuid": ACCOUNT, "name": "Eli C", "email": "eli.c@example.org"});
    let known = json!({ karo_base::sha256::hex(b"r"): who });
    let login = json!({"claudeAiOauth": {"accessToken": "a", "refreshToken": "r"}});
    let at = |rel: &str| dir.join(".claude").join(rel);
    put(&at("usage-cap/tokens.json"), &known.to_string());
    put(&at(".credentials.json"), &login.to_string());
    let home = dir.to_string_lossy().into_owned();
    Homes::of(&|n| (n == "HOME").then(|| home.clone()).unwrap_or_default())
}

// A reading of [`ACCOUNT`]: `percent` of a week that resets in an hour.
fn reading(dir: &Path, percent: u64) {
    let who = json!({"uuid": ACCOUNT, "email": "eli.c@example.org"});
    let text = json!({"seven_day": percent, "seven_day_resets_at": NOW + 3600, "at": NOW - 10, "account": who});
    put(
        &dir.join(format!(".claude/usage-cap/account-{ACCOUNT}.json")),
        &text.to_string(),
    );
}

// The usage log's lines but the hours'.
fn logged(common: &Path) -> Vec<Value> {
    lines(&common.join(usage_log::FILE))
        .iter()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|r| r.get("hour").is_none())
        .collect()
}

// The usage log's line without a task, written by the sampler when the percentage moves and only then.
// Asserts TASK_USAGE_LOGGED.week_and_hours_logged.
#[test]
fn the_sampler_logs_the_weekly_percentage_when_it_moves() {
    let (dir, mut env) = world("usage");
    env.usage = homes(&dir);
    reading(&dir, 58);
    let pid = env.common.join(PID);
    let (mut at, mut naps) = (NOW, 0);
    work(
        &env,
        (7, 42),
        &mut || {
            at += 1;
            at
        },
        &mut |_| {
            naps += 1;
            match naps {
                2 => reading(&dir, 59),
                4 => std::fs::remove_file(&pid).unwrap(),
                _ => {}
            }
        },
    );
    let got: Vec<_> = logged(&env.common)
        .iter()
        .map(|r| (r["percent"].as_u64(), r.get("tasks").is_some()))
        .collect();
    assert_eq!(got, [(Some(58), false), (Some(59), false)]);
}

// The work since a task's hand-in, written by the sampler once, at its first sample and every `EVERY_S` after.
// Asserts TASK_USAGE_LOGGED.later_work_its_own_line.
#[test]
fn the_sampler_logs_the_work_after_a_hand_in() {
    use usage_log::after::EVERY_S;
    let (dir, mut env) = world("usage-after");
    env.usage = homes(&dir);
    let path = dir.join(".claude/projects/-karo/s1.jsonl");
    let wrote = |n: u64| {
        let row = |t: u64, kind: &str, message: Value| {
            json!({"type": kind, "timestamp": karo_os::iso::utc(t), "message": message}).to_string()
        };
        let usage = json!({"input_tokens": 1, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 0, "output_tokens": 1});
        let turn = |i: u64| {
            let said = [json!({"type": "text", "text": "x"})];
            let message =
                json!({"id": format!("m{i}"), "model": "m", "content": said, "usage": usage});
            row(NOW + i * 10, "assistant", message)
        };
        let rows: Vec<String> = (0..=n).map(turn).collect();
        let marker = "Read this.\nBUILDER-BRIEF 494 T1 KIND=fix JOBS=1 TREE=/t/b2\nBlocks: none";
        let brief = row(NOW - 60, "user", json!({ "content": marker }));
        put(&path, &format!("{brief}\n{}", rows.join("\n")));
        let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(NOW + n * 10);
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(at).unwrap();
    };
    wrote(1);
    let common = env.common.clone();
    // the hand-in as the pool's log says it, whose line the sampler writes too
    let done = json!({"utc": karo_os::iso::utc(NOW), "event": "done", "detail": "494 T1"});
    put(
        &common.join(karo_text::names::POOL_LOG),
        &format!("{done}\n"),
    );
    let pid = env.common.join(PID);
    let after = || {
        logged(&common)
            .iter()
            .filter(|r| r.get("after").is_some())
            .count()
    };
    let (at, mut seen) = (std::cell::Cell::new(NOW + 700), Vec::new());
    work(&env, (7, 42), &mut || at.get(), &mut |_| {
        seen.push(after());
        match seen.len() {
            1 => at.set(at.get() + EVERY_S - 1),
            2 => at.set(at.get() + 1),
            _ => std::fs::remove_file(&pid).unwrap(),
        }
    });
    assert_eq!(seen, [1, 1, 1]);
    assert_eq!(logged(&common)[0]["tasks"], json!(["T1"]));
}

// What a sample freed is given back before the wait.
#[test]
fn a_nap_gives_back_what_the_sample_freed() {
    assert!(karo_gate_core::given_back(|_| {
        super::nap(0);
        std::fs::read_to_string("/proc/self/status").unwrap()
    }));
}
