//! `measure fixup-prewarm` (468 T277) over a fixture git common directory, each figure worked by hand below.

use super::{cli, read_log, report, Log};
use l7r_shared::checks::arbiter::epoch_iso;
use std::path::{Path, PathBuf};

/// The pool's log: r0 briefed before the window; r1 a fix-up on /w/b9 with its `--cover` pre-warm line in the same second, briefed
/// again later (counted once, by its first), its tree released at 10:40; a build handout on /w/b8 (no fix-up); r2 a fix-up on /w/b8
/// with no pre-warm line and no release; another tree's release; a line not JSON.
const POOL: &str = r#"{"utc":"2026-12-05T08:00:00Z","event":"brief","tree":"/w/b7","kind":"fixup","repair":"r0"}
{"utc":"2026-12-05T10:00:00Z","event":"prewarm","tree":"/w/b9","detail":"since abc, --cover, log prewarm-r1.log, pid 4"}
{"utc":"2026-12-05T10:00:00Z","event":"brief","tree":"/w/b9","kind":"fixup","repair":"r1"}
{"utc":"2026-12-05T10:05:00Z","event":"brief","tree":"/w/b8","kind":"build"}
{"utc":"2026-12-05T10:20:00Z","event":"brief","tree":"/w/b9","kind":"fixup","repair":"r1"}
{"utc":"2026-12-05T10:30:00Z","event":"brief","tree":"/w/b8","kind":"fixup","repair":"r2"}
{"utc":"2026-12-05T10:35:00Z","event":"release","tree":"/w/b7"}
{"utc":"2026-12-05T10:40:00Z","event":"release","tree":"/w/b9"}
not json
"#;

/// r1's pre-warm log: 4 coverage builds moved, red x/a and x/b asked first, x/a and x/b warmed (x/b's test build too, not counted),
/// x/c's coverage build failed, and it stopped at its ceiling with 1 left.
const R1_LOG: &str = "prewarm: 3 crate(s) whose build moved since abc
prewarm: 4 crate(s) whose coverage build moved since abc (no coverage base kept that git can diff from: the test builds' base)
prewarm: the gate's red crate(s) x/a x/b - their coverage build(s) asked first
prewarm: x/a - its coverage build is warm (60.0 s)
prewarm: x/b - its test build is warm (58.0 s)
prewarm: a run of the checks started in this tree and has the test builds and lint passes from here - 1 crate(s) left to it; its 3 coverage build(s) go on until a coverage run starts
prewarm: x/b - its coverage build is warm (60.0 s)
prewarm: x/c - cargo test --no-run --lib (coverage) exited 101; left to the builder's own coverage run, which says why
prewarm: stopped at its ceiling of 900 s (L7R_PREWARM_CEILING) - 0 crate(s) not built, and 1 coverage build(s) not run
";

/// A Phase line.
fn phase(
    clone: &str,
    make: &str,
    step: &str,
    (t0, t1): (&str, &str),
    crates: &[&str],
    compiled: Option<u64>,
) -> String {
    let mut v = serde_json::json!({"ev": "Phase", "src": "rust", "step": step, "t0": format!("2026-12-05T{t0}Z"),
        "t1": format!("2026-12-05T{t1}Z"), "code": 0, "make": make, "clone": clone, "crates": crates});
    if let Some(n) = compiled {
        v["compiled"] = n.into();
    }
    v.to_string()
}

/// The event logs. In r1's window (10:00 to 10:40) on /w/b9: 4 pre-warm builds (x/a to 10:01:02, x/b twice to 10:03:00, x/c to
/// 10:03:30) beside a pre-warm's `slot-tell` (not a build); the first coverage run 10:10:00-10:11:00 x/a (1 compiled) and,
/// 1 s after it, 10:11:01-10:11:31 x/d (2 compiled): 2 lines, 2 crates, 3 compiled, 90 s; its cover-run 10:11:31-10:12:01 x/a beside
/// 10:11:31-10:11:51 x/d (30 s of wall time, the spans joined);
/// a later cover-build 10:20:00-10:20:10 (not the first run). Not read: the first run's line again in a second log, a cover-build
/// of `builder-checks`, one on /w/b8, one after the release, a pre-warm before the brief.
fn events() -> (String, String) {
    // each row: clone, make, step, t0, t1, its one crate, compiled (`-` none)
    let rows = [
        "/w/b9 prewarm prewarm 09:59:00 09:59:30 x/z 1",
        "/w/b9 prewarm slot-tell 10:00:01 10:00:02 x/a -",
        "/w/b9 prewarm prewarm 10:00:02 10:01:02 x/a 3",
        "/w/b9 prewarm prewarm 10:01:02 10:02:00 x/b 1",
        "/w/b9 prewarm prewarm 10:02:00 10:03:00 x/b 1",
        "/w/b9 prewarm prewarm 10:03:00 10:03:30 x/c 0",
        "/w/b9 crate-checks cover-build 10:10:00 10:11:00 x/a 1",
        "/w/b9 crate-checks cover-build 10:11:01 10:11:31 x/d 2",
        "/w/b9 crate-checks cover-run 10:11:31 10:12:01 x/a -",
        "/w/b9 crate-checks cover-run 10:11:31 10:11:51 x/d -",
        "/w/b9 builder-checks cover-build 10:15:00 10:16:00 x/a 9",
        "/w/b9 crate-checks cover-build 10:20:00 10:20:10 x/a 1",
        "/w/b8 crate-checks cover-build 10:21:00 10:22:00 x/a 5",
        "/w/b9 crate-checks cover-build 10:50:00 10:51:00 x/a 5",
    ];
    let row = |r: &str| {
        let w: Vec<&str> = r.split(' ').collect();
        phase(w[0], w[1], w[2], (w[3], w[4]), &[w[5]], w[6].parse().ok())
    };
    let mut one: Vec<String> = rows.iter().map(|r| row(r)).collect();
    one.extend(["{\"ev\":\"Other\"}".to_owned(), "torn".to_owned()]);
    let two = [row(
        "/w/b9 crate-checks cover-build 10:10:00 10:11:00 x/a 1",
    )];
    (one.join("\n") + "\n", two.join("\n") + "\n")
}

/// The fixture common directory under `dir`.
fn world(dir: &Path) -> PathBuf {
    let common = dir.join("common");
    std::fs::create_dir_all(common.join("l7r-events")).unwrap();
    std::fs::create_dir_all(common.join("worktrees/b9")).unwrap();
    std::fs::write(common.join("builder-pool.log"), POOL).unwrap();
    std::fs::write(common.join("worktrees/b9/prewarm-r1.log"), R1_LOG).unwrap();
    let (one, two) = events();
    std::fs::write(common.join("l7r-events/a.jsonl"), one).unwrap();
    std::fs::write(common.join("l7r-events/b.jsonl"), two).unwrap();
    std::fs::write(common.join("l7r-events/notes.txt"), "not a log").unwrap();
    common
}

const WANT: &str = "fix-up pre-warms 2026-12-05T09:00:00Z..2026-12-05T12:00:00Z (a fixup brief in the pool's log, each repair by its first; 468 T235's and T257's method): 2
r1  tree /w/b9  briefed 10:00:00, released 10:40:00
  pre-warm: since abc, --cover, log prewarm-r1.log, pid 4
  coverage builds: moved 4, warmed 2, failed 1, left 1 - stopped at its ceiling of 900 s
  red crates asked first: x/a x/b
  pre-warm builds: 4, the last ending 10:03:30, 3.5 min after the brief
  first coverage run: 10:10:00, 10.0 min after the brief - 2 lines, 2 crates, 3 compiled, 90 s, code 0
  its coverage runs' crates: x/a warm 1.0 min after the brief; x/d not warmed
  cover-build 1.7 min (3 lines), cover-run 0.5 min (2 lines)
r2  tree /w/b8  briefed 10:30:00, released -
  pre-warm: none in the pool's log
  pre-warm builds: 0
  first coverage run: none
  cover-build 0.0 min (0 lines), cover-run 0.0 min (0 lines)
window: 2 fix-ups, 1 with a coverage pre-warm; coverage builds warmed 2 of 4 moved; first coverage run median 90 s over 1
";

#[test]
fn the_report_reads_each_fixup() {
    let dir = crate::checks::scratch("fixup-prewarm");
    let common = world(&dir);
    let window = (
        epoch_iso("2026-12-05T09:00:00Z"),
        epoch_iso("2026-12-05T12:00:00Z"),
    );
    assert_eq!(report(&common, window), WANT);
}

#[test]
fn a_missing_log_and_a_late_warm_are_said() {
    let dir = crate::checks::scratch("fixup-prewarm-late");
    let common = world(&dir);
    std::fs::remove_file(common.join("worktrees/b9/prewarm-r1.log")).unwrap();
    let window = (
        epoch_iso("2026-12-05T09:00:00Z"),
        epoch_iso("2026-12-05T12:00:00Z"),
    );
    let got = report(&common, window);
    let path = common
        .join("worktrees/b9/prewarm-r1.log")
        .display()
        .to_string();
    let missing = format!("  its log {path}: not found\n");
    assert!(got.contains(&missing), "{got}");
    assert!(got.contains("x/a not warmed; x/d not warmed"), "{got}");
    assert!(got.contains("coverage builds warmed 0 of 0 moved"), "{got}");
    // a crate warmed only after the first coverage run began
    std::fs::write(common.join("worktrees/b9/prewarm-r1.log"), R1_LOG).unwrap();
    let extra = phase(
        "/w/b9",
        "prewarm",
        "prewarm",
        ("10:09:00", "10:10:30"),
        &["x/a"],
        Some(1),
    );
    let mut log = std::fs::read_to_string(common.join("l7r-events/a.jsonl")).unwrap();
    log.push_str(&extra);
    log.push('\n');
    std::fs::write(common.join("l7r-events/a.jsonl"), log).unwrap();
    let got = report(&common, window);
    let late = "x/a warm 10.5 min after the brief, after its first coverage run began";
    assert!(got.contains(late), "{got}");
}

#[test]
fn a_prewarm_with_no_cover_says_none_asked() {
    let dir = crate::checks::scratch("fixup-prewarm-nocover");
    let common = world(&dir);
    let pool = POOL.replace(
        "since abc, --cover, log prewarm-r1.log, pid 4",
        "since abc, no --cover, pid 4",
    );
    std::fs::write(common.join("builder-pool.log"), pool).unwrap();
    std::fs::write(
        common.join("worktrees/b9/prewarm-r1.log"),
        "prewarm: 3 crate(s) whose build moved since abc\n",
    )
    .unwrap();
    let window = (
        epoch_iso("2026-12-05T09:00:00Z"),
        epoch_iso("2026-12-05T12:00:00Z"),
    );
    let got = report(&common, window);
    let (none, window) = (
        "  coverage builds: none asked (no --cover)\n",
        "window: 2 fix-ups, 0 with a coverage pre-warm",
    );
    assert!(got.contains(none), "{got}");
    assert!(got.contains(window), "{got}");
}

#[test]
fn each_way_a_prewarm_ends_is_read() {
    let head = "prewarm: 3 crate(s) whose coverage build moved since abc (x)\n";
    let warm = "prewarm: x/a - its coverage build is warm (1.0 s)\n";
    let read = |tail: &str| read_log(&format!("{head}{warm}{tail}"));
    let moved = read("prewarm: the tree moved from a to b (a handout brought it on, or a commit was made) - it builds for a commit no longer there: 0 crate(s) left to it, and 2 coverage build(s) with them\n");
    assert_eq!(
        moved,
        Log {
            moved: Some(3),
            warmed: vec!["x/a".to_owned()],
            failed: 0,
            left: 2,
            ended: "the tree moved".to_owned(),
            red: vec![],
        }
    );
    let run = read("prewarm: a coverage run started in this tree and has the coverage builds from here - 0 crate(s) left to it, and 2 coverage build(s) with them\n");
    assert_eq!(
        (run.left, run.ended.as_str()),
        (2, "a coverage run took the rest")
    );
    let checks = read("prewarm: a run of the checks started in this tree and has the build from here - 2 crate(s) left to it\n");
    assert_eq!(
        (checks.left, checks.ended.as_str()),
        (0, "a run of the checks took the rest")
    );
    let open = read("");
    assert_eq!((open.left, open.ended.as_str()), (2, "no end line"));
    let all = read_log(&format!(
        "prewarm: 1 crate(s) whose coverage build moved since abc (x)\n{warm}"
    ));
    assert_eq!((all.left, all.ended.as_str()), (0, "all done"));
    // a coverage build killed at L7R_PREWARM_HUNG is failed, with no end line after it or a stop line; a killed test build is not
    let killed = "prewarm: x/b - its coverage build ran past 900 s (L7R_PREWARM_HUNG) and was killed; its processes and cargo's locks read before the kill: none written; a link it leaves mixed is healed by the builder's next build\n";
    let test_killed = "prewarm: x/z - its test build ran past 900 s (L7R_PREWARM_HUNG) and was killed; its processes and cargo's locks read before the kill: none written; a link it leaves mixed is healed by the builder's next build\n";
    let done = read_log(&format!(
        "prewarm: 2 crate(s) whose coverage build moved since abc (x)\n{test_killed}{warm}{killed}"
    ));
    assert_eq!(
        (done.failed, done.left, done.ended.as_str()),
        (1, 0, "all done")
    );
    let stopped = read(&format!("{killed}prewarm: stopped at its ceiling of 900 s (L7R_PREWARM_CEILING) - 0 crate(s) not built, and 1 coverage build(s) with them\n"));
    assert_eq!(
        (stopped.failed, stopped.left, stopped.ended.as_str()),
        (1, 1, "stopped at its ceiling of 900 s")
    );
    let none = read_log("prewarm: 3 crate(s) whose build moved since abc\n");
    assert_eq!(
        (none.moved, none.ended.as_str()),
        (None, "no coverage builds asked")
    );
}

#[test]
fn the_command_line_reads_its_window() {
    let dir = crate::checks::scratch("fixup-prewarm-cli");
    let common = world(&dir);
    let there = common.display().to_string();
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let now = epoch_iso("2026-12-05T12:00:00Z");
    let got = cli(
        &words(&["--common", &there, "--since", "2026-12-05T09:00:00Z"]),
        now,
    );
    assert_eq!((got.stdout.as_str(), got.code), (WANT, 0));
    let day = cli(
        &words(&["--common", &there, "--until", "2026-12-05T12:00:00Z"]),
        0.0,
    );
    assert!(
        day.stdout
            .contains("2026-12-04T12:00:00Z..2026-12-05T12:00:00Z"),
        "{}",
        day.stdout
    );
    assert_eq!(cli(&words(&["--nope"]), now).code, 2);
    let none = cli(&words(&["--common", "/nowhere"]), now);
    assert!(
        none.stderr.contains("no builder-pool.log there"),
        "{}",
        none.stderr
    );
    assert_eq!(none.code, 2);
    let back = cli(
        &words(&["--common", &there, "--since", "2026-12-05T13:00:00Z"]),
        now,
    );
    assert!(
        back.stderr.contains("--since the earlier"),
        "{}",
        back.stderr
    );
}

#[test]
fn a_cover_line_naming_no_log_reads_the_repairs_own() {
    let dir = crate::checks::scratch("fixup-prewarm-default");
    let common = world(&dir);
    let pool = POOL.replace(", log prewarm-r1.log, pid 4", ", pid 4");
    std::fs::write(common.join("builder-pool.log"), pool).unwrap();
    // a line not the pre-warm's, and no coverage build failed
    let text = "cargo: noise\nprewarm: 2 crate(s) whose coverage build moved since abc (x)\nprewarm: x/a - its coverage build is warm (1.0 s)\n";
    std::fs::write(common.join("worktrees/b9/prewarm-r1.log"), text).unwrap();
    // no Phase line at all: no first coverage run in the window
    for log in ["a", "b"] {
        std::fs::write(common.join(format!("l7r-events/{log}.jsonl")), "").unwrap();
    }
    let window = (
        epoch_iso("2026-12-05T09:00:00Z"),
        epoch_iso("2026-12-05T12:00:00Z"),
    );
    let got = report(&common, window);
    let read = "  coverage builds: moved 2, warmed 1, left 1 - no end line\n";
    assert!(got.contains(read), "{got}");
    let none = "coverage builds warmed 1 of 2 moved; first coverage run: none\n";
    assert!(got.ends_with(none), "{got}");
}
