// A test run past its bound has its program's live state recorded once beside its `test` Phase line (feature 451 T463, `alive.rs`):
// a stand-in test binary starts a child and stays until the record appears, so the record catches both alive whatever the load.

use std::time::Duration;

use serde_json::Value;

use super::super::alive::GATE_KNOB;
use super::phases::phases;
use super::side::built;
use super::*;

// A fake cargo whose `--no-run` build names one binary for the crate, its library's (`side.rs`'s `TWO_BINARIES` less one).
const ONE_BINARY: &str = r#"d="$(dirname "$0")"; for m in "$@"; do :; done; c="$(basename "$(dirname "$m")")"
case "$1 $2" in
  "test --no-run") echo '{"reason":"build-finished"}'
    echo '{"executable":"'"$d/$c"'-lib","target":{"kind":["lib"],"name":"x"}}';;
esac
exit 0"#;

// The knob a test shortens the bound with (`alive.rs`).
const KNOB: &str = "L7R_RUST_ALIVE_MS";

// The shortened bound, in ms: any bound will do, as the record is held until the stand-in's child runs (`gate`, 468 T80). It was
// 100 ms, then 5000 ms (468 T79): at 100 ms the record held the stand-in's shell alone (age 0.1 s, its `sleep 46.3` not yet forked) in
// 1 of 40 crate runs under make under-load, and no clock rules that race out; at 1 ms without the gate 1 of 5 unloaded runs was red.
const SHORT: &str = "1";

// Where a tree's records go: beside its event logs.
fn alive_dir(root: &Path) -> PathBuf {
    root.join(".git/l7r-events/alive")
}

// The file a test's watch waits for before it reads its record (`alive.rs`'s `GATE_KNOB`).
fn gate(root: &Path) -> PathBuf {
    root.join("alive-gate")
}

// A stand-in test that starts `sleep 46.3`, makes the `gate` beside `dir`'s tree once that child runs as `sleep`, waits until crate
// `rust/a`'s record is in `dir` (records seeded there are not its), then ends its child and passes on its own. Each wait is an event's;
// the 60 s caps only end a broken run before the ceiling would.
fn lingering(dir: &Path) -> String {
    let root = dir
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .unwrap();
    format!(
        "sleep 46.3 &\ns=$!\ni=0\n\
         while [ $i -lt 1200 ] && ! tr '\\0' ' ' < /proc/$s/cmdline 2>/dev/null | grep -qF 'sleep 46.3'; do sleep 0.05; i=$((i+1)); done\n\
         : > \"{}\"\ni=0\n\
         while [ $i -lt 1200 ] && ! ls \"{}\" 2>/dev/null | grep -q -- -rust-a-; do sleep 0.05; i=$((i+1)); done\n\
         kill $s\nwait $s 2>/dev/null\necho 'test result: ok. 1 passed'",
        gate(root).display(),
        dir.display()
    )
}

// The world with its bound shortened to `ms`.
fn bounded(world: Held<World>, root: &Path, ms: &str) -> Held<World> {
    world.map(|w| World {
        root: l7r_base::env::Rooted::with(
            root,
            &[(KNOB, ms), (GATE_KNOB, &gate(root).display().to_string())],
        ),
        ..w
    })
}

// The `test` Phase line of `krate`.
fn test_line<'a>(lines: &'a [Value], krate: &str) -> &'a Value {
    lines
        .iter()
        .find(|l| l["step"] == "test" && l["crates"][0] == krate)
        .unwrap()
}

// The one record a run wrote, named on its line, checked for what it must hold.
fn caught(root: &Path, line: &Value, crate_dir: &Path) {
    let named = PathBuf::from(line["alive"].as_str().unwrap());
    assert_eq!(named.parent(), Some(alive_dir(root).as_path()));
    assert_eq!(std::fs::read_dir(alive_dir(root)).unwrap().count(), 1);
    let text = std::fs::read_to_string(&named).unwrap();
    assert!(text.contains("sleep 46.3"), "{text}");
    let cwd = format!("cwd={}", crate_dir.display());
    assert!(text.contains(&cwd), "{text}");
    assert!(text.contains("SigIgn="), "{text}");
    assert!(text.contains("thread "), "{text}");
    assert!(text.starts_with("=== "), "{text}");
}

// Asserts COMPILER_RUNS_SUPERVISED.slow_runs_recorded.
#[test]
fn a_built_binary_past_its_bound_is_caught_once_and_named_on_its_test_line() {
    // one binary for the crate, so no quick binary beside it can pass the short bound on a loaded machine and be caught too
    let (root, _, _) = kept_crates();
    let world = bounded(world_with(&root, ONE_BINARY), &root, SHORT);
    let exe = world.target.join("a-lib");
    crate::write_executable(
        &exe,
        &format!("#!/bin/sh\n{}\n", lingering(&alive_dir(&root))),
    );
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let lines = phases(&root);
    caught(&root, test_line(&lines, "rust/a"), &root.join("rust/a"));
    // 497 T10: the green crate's output names the run past its bound, what it stood in and its record; a stand-in printing no
    // per-test times has no slowest tests to name
    let out = &done.stdout;
    let named = test_line(&lines, "rust/a")["alive"]
        .as_str()
        .unwrap()
        .to_owned();
    let said = "rust-checks: SLOW: a test program still ran past its bound of 0.001 s (L7R_RUST_ALIVE_MS): tests still running ";
    assert!(
        out.contains(said) && out.contains(&format!("its record: {named}\n")),
        "{out}"
    );
    assert!(
        out.contains("; processes ") && !out.contains("its slowest tests"),
        "{out}"
    );
}

// 451 T470: a built binary is asked libtest's per-test times (`-Z unstable-options --report-time`, under `RUSTC_BOOTSTRAP=1`), and a
// run past its bound has them on the end of its record, slowest first, a test with no time (ignored) last; the test lines are out of
// the crate's output, its summary kept.
// Asserts COMPILER_RUNS_SUPERVISED.slow_runs_recorded.
#[test]
fn a_caught_binary_s_per_test_times_end_its_record_slowest_first() {
    let (root, _, _) = kept_crates();
    let world = bounded(world_with(&root, ONE_BINARY), &root, SHORT);
    let exe = world.target.join("a-lib");
    let pretty = "case \"$RUSTC_BOOTSTRAP $*\" in \"1 -Z unstable-options --report-time\") \
                  printf '\\nrunning 3 tests\\ntest t::fast ... ok <0.001s>\\ntest t::off ... ignored\\ntest t::slow ... ok <31.250s>\\n\\n';; esac";
    crate::write_executable(
        &exe,
        &format!("#!/bin/sh\n{pretty}\n{}\n", lingering(&alive_dir(&root))),
    );
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let (out, summary) = (
        &done.stdout,
        "rust-checks: test on rust/a: test result: ok. 1 passed",
    );
    assert!(
        out.contains(summary) && !out.contains("test t::fast"),
        "{out}"
    );
    let lines = phases(&root);
    let named = PathBuf::from(test_line(&lines, "rust/a")["alive"].as_str().unwrap());
    let text = std::fs::read_to_string(&named).unwrap();
    let times = "=== per-test times, slowest first (libtest --report-time)\ntest t::slow ... ok <31.250s>\ntest t::fast ... ok <0.001s>\ntest t::off ... ignored\n";
    assert!(text.ends_with(times), "{text}");
    // 497 T10: the slowest tests named in full on the check's output, after the bound's line, an ignored test never
    let slowest = "rust-checks: SLOW: its slowest tests: t::slow 31.250 s, t::fast 0.001 s\n";
    assert!(out.contains(slowest), "{out}");
    assert!(super::super::alive::slowest(&["test t::off ... ignored".to_owned()]).is_empty());
    assert!(text.contains("sleep 46.3"), "{text}");
}

// 451 T473: a record written prunes the directory to the newest 50 (`alive.rs`'s `KEEP`), oldest first by mtime, never the one
// just written.
// Asserts COMPILER_RUNS_SUPERVISED.slow_runs_recorded.
#[test]
fn a_record_written_keeps_only_the_newest_records() {
    let (root, _, _) = kept_crates();
    let dir = alive_dir(&root);
    std::fs::create_dir_all(&dir).unwrap();
    let now = std::time::SystemTime::now();
    for i in 0..60u64 {
        let seed = dir.join(format!("1000000000-old-{i:02}-1.txt"));
        std::fs::write(&seed, "seeded").unwrap();
        let at = now - std::time::Duration::from_secs(86_400 + (60 - i) * 60);
        std::fs::File::options()
            .write(true)
            .open(&seed)
            .unwrap()
            .set_modified(at)
            .unwrap();
    }
    let world = bounded(world_with(&root, ONE_BINARY), &root, SHORT);
    let exe = world.target.join("a-lib");
    crate::write_executable(&exe, &format!("#!/bin/sh\n{}\n", lingering(&dir)));
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let named = PathBuf::from(
        test_line(&phases(&root), "rust/a")["alive"]
            .as_str()
            .unwrap(),
    );
    let mut left: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    // the new record and the newest 49 seeds: seeds 00 to 10, the oldest, dropped
    assert_eq!(left.len(), 50);
    assert_eq!(left[0], "1000000000-old-11-1.txt");
    assert!(named.exists());
}

// Asserts COMPILER_RUNS_SUPERVISED.slow_runs_recorded.
#[test]
fn a_cargo_test_run_past_its_bound_is_caught_through_cargo() {
    let (root, _, _) = kept_crates();
    // the stand-in is the crate's test run alone: cargo is asked `--version` too, unwatched, where a stand-in would make the gate
    // before the watched run starts and wait out its cap for a record never written (468 T80: 1 of 6 runs red, 98 s)
    let body = format!(
        "case \"$*\" in *--no-run*) exit 0;; \"test \"*) ;; *) exit 0;; esac\n{}",
        lingering(&alive_dir(&root))
    );
    let world = bounded(world_with(&root, &body), &root, SHORT);
    let fresh = world.map(|w| World {
        no_reuse: true,
        ..w
    });
    let done = answer(&fresh, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let lines = phases(&root);
    // cargo runs from the tree's root, and the record holds cargo's whole tree: the stand-in's child among it
    caught(&root, test_line(&lines, "rust/a"), &root);
}

// 468 T80: a run that ends before its gate is made records nothing, though past its bound.
// Asserts COMPILER_RUNS_SUPERVISED.slow_runs_recorded.
#[test]
fn a_run_ended_before_its_gate_records_nothing() {
    let (root, _, _) = kept_crates();
    let world = bounded(world_with(&root, ONE_BINARY), &root, SHORT);
    let exe = world.target.join("a-lib");
    crate::write_executable(
        &exe,
        "#!/bin/sh\nsleep 0.2\necho 'test result: ok. 1 passed'\n",
    );
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(test_line(&phases(&root), "rust/a").get("alive").is_none());
    assert!(!alive_dir(&root).exists());
}

// Asserts COMPILER_RUNS_SUPERVISED.slow_runs_recorded.
#[test]
fn a_run_inside_its_bound_records_nothing() {
    let (root, world) = built("alive-quick");
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let lines = phases(&root);
    assert!(lines.iter().all(|l| l.get("alive").is_none()), "{lines:?}");
    assert!(!alive_dir(&root).exists());
}

// One fake `/proc/<pid>` entry: a stat line whose name holds a space and a `)`, its parent and its start tick (field 22).
fn fake(proc: &Path, pid: &str, parent: u32, start: u32) -> PathBuf {
    let at = proc.join(pid);
    std::fs::create_dir_all(at.join(format!("task/{pid}"))).unwrap();
    let line = format!("{pid} (a) b) S {parent} {}{start} 0\n", "0 ".repeat(17));
    std::fs::write(at.join("stat"), &line).unwrap();
    std::fs::write(
        at.join(format!("task/{pid}/stat")),
        line.replace(" S ", " R "),
    )
    .unwrap();
    std::fs::write(at.join(format!("task/{pid}/comm")), format!("t-{pid}\n")).unwrap();
    std::fs::write(at.join(format!("task/{pid}/wchan")), "do_wait").unwrap();
    std::fs::write(at.join("cmdline"), format!("prog\0--{pid}\0")).unwrap();
    std::fs::write(at.join("wchan"), "hrtimer_nanosleep").unwrap();
    std::fs::write(
        at.join("status"),
        "Name:\tx\nSigIgn:\t0000000000004000\nSigCgt:\t0000000000000002\n",
    )
    .unwrap();
    std::os::unix::fs::symlink(proc, at.join("cwd")).unwrap();
    at
}

// Asserts COMPILER_RUNS_SUPERVISED.slow_runs_recorded.
#[test]
fn the_record_reads_a_process_s_tree_from_proc_and_is_cut_at_its_cap() {
    use super::super::alive::{bounded, record};
    let dir = scratch("alive-proc");
    let proc = dir.join("proc");
    fake(&proc, "10", 1, 5000);
    fake(&proc, "11", 10, 9000);
    fake(&proc, "20", 1, 100);
    // a process gone mid-read (no stat), and one whose stat is no stat line
    std::fs::create_dir_all(proc.join("12")).unwrap();
    std::fs::create_dir_all(proc.join("13")).unwrap();
    std::fs::write(proc.join("13/stat"), "13 no name").unwrap();
    std::fs::write(proc.join("uptime"), "100.5 7.0\n").unwrap();
    std::fs::write(proc.join("loadavg"), "1.5 2.5 3.5 1/9 42\n").unwrap();
    let text = record(&proc, 10, "x past 5 ms");
    let head = "=== x past 5 ms: pid 10, load 1.5 2.5 3.5\n";
    assert!(text.starts_with(head), "{text}");
    let root_line = "--- pid 10 ppid 1 age 50.5s state S wchan hrtimer_nanosleep\n";
    assert!(text.contains(root_line), "{text}");
    let child_line = "--- pid 11 ppid 10 age 10.5s state S";
    assert!(text.contains(child_line), "{text}");
    let signals = "SigIgn=0000000000004000 SigCgt=0000000000000002";
    let detail = format!(
        "    cwd={}\n    args=prog --11\n    {signals}\n",
        proc.display()
    );
    assert!(text.contains(&detail), "{text}");
    assert!(text.contains("    thread t-11 R do_wait\n"), "{text}");
    assert!(!text.contains("pid 20 "), "{text}");
    // the ceiling's names (461 T107): each thread but a process's first, once, and each process by its command line
    for (tid, comm) in [
        ("15", "batch::tests::a"),
        ("16", "batch::tests::a"),
        ("17", "run::tests::b"),
    ] {
        std::fs::create_dir_all(proc.join(format!("10/task/{tid}"))).unwrap();
        std::fs::write(
            proc.join(format!("10/task/{tid}/comm")),
            format!("{comm}\n"),
        )
        .unwrap();
    }
    // 497 T10: each with the wait it stands in, where it stands in one (a thread with no `wchan`, or `0`, says none)
    std::fs::write(proc.join("10/task/17/wchan"), "pipe_read").unwrap();
    std::fs::write(proc.join("10/task/16/wchan"), "0").unwrap();
    // a command line's newline (a `sh -c` script's) read as a space, so the one line naming it is not cut
    std::fs::write(proc.join("11/cmdline"), "prog\0--11\nx\0").unwrap();
    let (threads, procs) = super::super::alive::running(&proc, &[10, 11]);
    assert_eq!(threads, ["batch::tests::a", "run::tests::b in pipe_read"]);
    let procs_in = [
        "10 prog --10 in hrtimer_nanosleep",
        "11 prog --11 x in hrtimer_nanosleep",
    ];
    assert_eq!(procs, procs_in);
    // the bound's `SLOW` line (497 T10) names them, the bound and the record
    let said = super::super::alive::slow(
        &proc,
        (10, "prog", ""),
        Duration::from_millis(1500),
        Some(Path::new("/r.txt")),
    );
    let want = "rust-checks: SLOW: a test program still ran past its bound of 1.5 s (L7R_RUST_ALIVE_MS): tests still running \
                none named; test threads batch::tests::a, run::tests::b in pipe_read (cut to 15 characters by the kernel), each in the wait it stood in; \
                processes 10 prog --10 in hrtimer_nanosleep; 11 prog --11 x in hrtimer_nanosleep; its record: /r.txt\n";
    assert_eq!(said, want);
    let gone = super::super::alive::slow(&proc, (12, "prog", ""), Duration::from_secs(30), None);
    assert!(
        gone.contains("test threads none named (")
            && gone.contains("; processes none named;")
            && gone.ends_with("its record: none written\n"),
        "{gone}"
    );
    // a root already gone is its head line alone
    assert_eq!(record(&proc, 12, "y"), "=== y: pid 12, load 1.5 2.5 3.5\n");
    assert_eq!(bounded("short".to_owned(), 10), "short");
    assert_eq!(
        bounded("ab\u{e9}cd".to_owned(), 3),
        "ab\n... cut at 2 of 6 bytes\n"
    );
}

// 497 T10's plan review: the bound's line names the tests still running in full - a test binary's own list (its program under
// `deps/`, run from its directory with its filters and none of its output's words) kept to the names a running thread's cut name
// begins, less those the output so far reports ended; one started but not ended (one test thread's `test <name> ... `) still runs.
// Asserts COMPILER_RUNS_SUPERVISED.slow_runs_recorded.
#[test]
fn the_bound_s_line_names_the_tests_still_running_in_full() {
    let dir = scratch("alive-unended");
    let proc = dir.join("proc");
    let at = fake(&proc, "30", 1, 5000);
    for (tid, comm) in [
        ("31", "x::tests::slow_"),
        ("32", "x::tests::done"),
        ("33", "x::tests::one_a"),
    ] {
        std::fs::create_dir_all(at.join(format!("task/{tid}"))).unwrap();
        std::fs::write(at.join(format!("task/{tid}/comm")), format!("{comm}\n")).unwrap();
    }
    let exe = dir.join("target/debug/deps/x-1");
    std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
    crate::write_executable(
        &exe,
        "#!/bin/sh\necho \"$*\" > \"$PWD/words\"\n\
         printf 'x::tests::slow_one: test\\nx::tests::done: test\\nx::tests::one_alone: test\\nx::other: test\\n'\n",
    );
    std::os::unix::fs::symlink(&exe, at.join("exe")).unwrap();
    let words = "x-1\0-q\0--format\0pretty\0--test-threads=2\0-Z\0unstable-options\0--report-time\0x::tests\0--exact\0";
    std::fs::write(at.join("cmdline"), words).unwrap();
    let said = "\nrunning 4 tests\ntest x::tests::done ... ok\ntest x::tests::one_alone ... ";
    let line = super::super::alive::slow(&proc, (30, "other", said), Duration::from_secs(30), None);
    let named = "tests still running x::tests::slow_one, x::tests::one_alone; test threads ";
    assert!(line.contains(named), "{line}");
    let asked = std::fs::read_to_string(proc.join("words")).unwrap();
    assert_eq!(asked, "x::tests --exact --list --format terse\n");
    // a process whose program is neither the run's nor under `deps/` (a cargo, a shell) is never asked for a list
    std::fs::remove_file(at.join("exe")).unwrap();
    std::os::unix::fs::symlink("/bin/sh", at.join("exe")).unwrap();
    let line = super::super::alive::slow(&proc, (30, "other", said), Duration::from_secs(30), None);
    assert!(line.contains("tests still running none named;"), "{line}");
    // the run's own program is asked wherever it stands
    std::fs::remove_file(at.join("exe")).unwrap();
    let own = dir.join("a-lib");
    std::fs::copy(&exe, &own).unwrap();
    std::os::unix::fs::symlink(&own, at.join("exe")).unwrap();
    let line = super::super::alive::slow(
        &proc,
        (30, &own.display().to_string(), said),
        Duration::from_secs(30),
        None,
    );
    assert!(line.contains(named), "{line}");
}
