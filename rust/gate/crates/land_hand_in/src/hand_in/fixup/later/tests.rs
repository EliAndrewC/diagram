// A fix-up's later reds, read since its brief, and a tree whose shown file cannot be written.

use karo_lane_facts::runner;
use karo_queue::builder_queue::repairs::Repair;

use super::{held, own_runner_lives};

// Two reds appended to repair r1, one before the brief at 01:00 and one after: only the later is named; a git directory that
// cannot hold the shown file is an error naming it.
#[test]
fn a_red_appended_before_the_brief_is_not_named_and_an_unwritable_shown_file_is_an_error() {
    let d = karo_os::tempdir::TempDir::new("land-fixup-later");
    let common = d.path().join("common");
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let lines = [
        r#"{"event": "owed", "batch": "b1", "repair": "r1", "utc": "2026-12-01T00:30:00Z", "appended": ["rust/old lint"]}"#,
        r#"{"event": "owed", "batch": "b1", "repair": "r1", "utc": "2026-12-01T01:30:00Z", "appended": ["rust/new lint"]}"#,
    ];
    std::fs::write(
        lane.join(karo_text::names::LANE_LOG),
        lines.join("\n") + "\n",
    )
    .unwrap();
    let r = Repair {
        id: "r1".to_owned(),
        batch: "b1".to_owned(),
        ..Repair::default()
    };
    let git_dir = d.path().join("git");
    std::fs::create_dir_all(&git_dir).unwrap();
    let why = held(&common, &git_dir, &r, Some("2026-12-01T01:00:00Z"))
        .unwrap()
        .unwrap();
    let named = why.contains("rust/new lint") && !why.contains("rust/old lint");
    assert!(named, "{why}");
    let missing = d.path().join("no-such-dir");
    let err = held(&common, &missing, &r, None).unwrap_err();
    assert!(err.contains("no-such-dir"), "{err}");
}

// A fix-up owed again, early, on an attempt whose gate already ended (a tier review's red owes it again after the attempt's
// `beside` line): not held as if that gate still ran, though the runner lives.
#[test]
fn a_fix_up_owed_again_after_its_gate_ended_is_not_held_for_that_gate() {
    let d = karo_os::tempdir::TempDir::new("land-fixup-again");
    let common = d.path().join("common");
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let early =
        r#"{"event": "fixup", "batch": "b1", "repair": "r1", "early": true, "attempt": "/a.log"}"#;
    let start = format!(r#"{{"event": "start", "pid": {}}}"#, std::process::id());
    let lines = [
        start.as_str(),
        early,
        r#"{"event": "beside", "batch": "b1", "attempt": "/a.log"}"#,
        early,
    ];
    std::fs::write(
        lane.join(karo_text::names::LANE_LOG),
        lines.join("\n") + "\n",
    )
    .unwrap();
    let lock = std::fs::File::create(lane.join(runner::RUNNER_LOCK)).unwrap();
    std::fs::write(
        lane.join(runner::RUNNER_LOCK),
        std::process::id().to_string(),
    )
    .unwrap();
    assert!(karo_os::tool::flock(&lock, "-x") && runner::runner_lives(&common));
    let r = Repair {
        id: "r1".to_owned(),
        batch: "b1".to_owned(),
        ..Repair::default()
    };
    let git_dir = d.path().join("git");
    std::fs::create_dir_all(&git_dir).unwrap();
    assert_eq!(held(&common, &git_dir, &r, None).unwrap(), None);
    // with no end line, the same early line is held while the runner lives
    std::fs::write(
        lane.join(karo_text::names::LANE_LOG),
        format!("{start}\n{early}\n"),
    )
    .unwrap();
    let why = held(&common, &git_dir, &r, None).unwrap().unwrap();
    assert!(why.contains("its gate still runs (/a.log)"), "{why}");
    drop(lock);
}

// A fix-up owed early during a second gate on the same attempt file, which the fix-up check's gate can use again: the first gate's
// `beside` line, its `t0` not the early line's, ends nothing, so the fix-up is held while the runner lives; the second gate's
// `beside` line, its `t0` the early line's, ends it. A `run` line of the file ends it wherever it stands.
#[test]
fn an_earlier_gate_on_the_same_file_does_not_end_a_later_gates_early_fix_up() {
    let d = karo_os::tempdir::TempDir::new("land-fixup-second-gate");
    let common = d.path().join("common");
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let first = r#"{"event": "beside", "batch": "b1", "attempt": "/a.log", "t0": "T1"}"#;
    let early = r#"{"event": "fixup", "batch": "b1", "repair": "r1", "early": true, "attempt": "/a.log", "t0": "T2"}"#;
    let second = r#"{"event": "beside", "batch": "b1", "attempt": "/a.log", "t0": "T2"}"#;
    let run = r#"{"event": "run", "batch": "b1", "attempt": "/a.log"}"#;
    let lock = std::fs::File::create(lane.join(runner::RUNNER_LOCK)).unwrap();
    std::fs::write(
        lane.join(runner::RUNNER_LOCK),
        std::process::id().to_string(),
    )
    .unwrap();
    let start = format!(r#"{{"event": "start", "pid": {}}}"#, std::process::id());
    let start = start.as_str();
    assert!(karo_os::tool::flock(&lock, "-x") && runner::runner_lives(&common));
    let r = Repair {
        id: "r1".to_owned(),
        batch: "b1".to_owned(),
        ..Repair::default()
    };
    let git_dir = d.path().join("git");
    std::fs::create_dir_all(&git_dir).unwrap();
    let write = |lines: &[&str]| {
        std::fs::write(
            lane.join(karo_text::names::LANE_LOG),
            lines.join("\n") + "\n",
        )
        .unwrap();
    };
    write(&[start, first, early]);
    let why = held(&common, &git_dir, &r, None).unwrap().unwrap();
    assert!(why.contains("its gate still runs (/a.log)"), "{why}");
    write(&[start, first, second, early]);
    assert_eq!(held(&common, &git_dir, &r, None).unwrap(), None);
    write(&[start, run, early]);
    assert_eq!(held(&common, &git_dir, &r, None).unwrap(), None);
    drop(lock);
}

// A tier review finding appended to a fix-up at work: the refusal names it with its class, commit and text and not by its unit
// alone; a finding with no line in the review's log, and a unit of another kind, are named as they stand.
#[test]
fn an_appended_review_finding_is_named_with_its_text() {
    let d = karo_os::tempdir::TempDir::new("land-fixup-review-text");
    let common = d.path().join("common");
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let owed = r#"{"event": "owed", "batch": "b1", "repair": "r1", "utc": "2026-12-01T01:30:00Z", "appended": ["review f9 edge", "review f10 prose", "rust/lane lint"]}"#;
    std::fs::write(lane.join(karo_text::names::LANE_LOG), format!("{owed}\n")).unwrap();
    let findings = [
        r#"{"event": "finding", "batch": "b0", "id": "f9", "commit": "0000000000ff", "text": "another batch's"}"#,
        r#"{"event": "finding", "batch": "b1", "id": "f9", "commit": "abcdef1234567", "text": "the empty list is never read"}"#,
    ];
    let log = karo_gate_reviews::reviews::tier_review::path(&common);
    std::fs::write(&log, findings.join("\n") + "\n").unwrap();
    let r = Repair {
        id: "r1".to_owned(),
        batch: "b1".to_owned(),
        ..Repair::default()
    };
    let git_dir = d.path().join("git");
    std::fs::create_dir_all(&git_dir).unwrap();
    let why = held(&common, &git_dir, &r, None).unwrap().unwrap();
    let text = "review f9 (edge, on abcdef1234): the empty list is never read, review f10 prose, rust/lane lint";
    assert!(why.contains(text), "{why}");
    let shown = std::fs::read_to_string(git_dir.join(super::SHOWN)).unwrap();
    assert!(shown.contains("\"review f9 edge\""), "{shown}");
}

// The orphaned attempt: the runner that started the gate is killed, a restarted runner takes the lane's lock, and the gate ends red
// with no runner of its own to write its `run` line. A runner holding the lock is then no sign that the attempt runs, so the fix-up
// is let in. While the attempt's own runner lives, it is held until its attempt log shows the gate's end.
#[test]
fn a_runner_restarted_mid_gate_does_not_hold_the_fix_up_of_the_gate_it_orphaned() {
    let d = karo_os::tempdir::TempDir::new("land-fixup-orphan");
    let common = d.path().join("common");
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    // the dead runner: a child this test spawned and reaped, its pid holding no lock
    let mut child = std::process::Command::new("true").spawn().unwrap();
    child.wait().unwrap();
    let (dead, me) = (child.id(), std::process::id());
    let attempt = d.path().join("lane-1-1.log");
    let at = attempt.to_string_lossy();
    let start = |pid: u32| format!(r#"{{"event": "start", "pid": {pid}, "why": "resume b1"}}"#);
    let check = format!(r#"{{"event": "start", "tier": "check", "pid": {dead}}}"#);
    let early = format!(
        r#"{{"event": "fixup", "batch": "b1", "repair": "r1", "early": true, "attempt": "{at}"}}"#
    );
    let lock = std::fs::File::create(lane.join(runner::RUNNER_LOCK)).unwrap();
    std::fs::write(lane.join(runner::RUNNER_LOCK), me.to_string()).unwrap();
    assert!(karo_os::tool::flock(&lock, "-x") && runner::runner_lives(&common));
    let r = Repair {
        id: "r1".to_owned(),
        batch: "b1".to_owned(),
        ..Repair::default()
    };
    let git_dir = d.path().join("git");
    std::fs::create_dir_all(&git_dir).unwrap();
    let write = |lines: &[&str]| {
        std::fs::write(
            lane.join(karo_text::names::LANE_LOG),
            lines.join("\n") + "\n",
        )
        .unwrap();
    };
    std::fs::write(&attempt, "phase: static\n").unwrap();
    // the attempt's own runner lives and its gate has not ended: held (a correctness-tier runner's start is not the lane's)
    write(&[&start(dead), &start(me), &check, &early]);
    let why = held(&common, &git_dir, &r, None).unwrap().unwrap();
    assert!(why.contains("its gate still runs"), "{why}");
    // the runner that started it died; the restarted one holds the lock; the gate then ends red: not held
    write(&[&start(dead), &early, &start(me)]);
    std::fs::write(&attempt, "phase: static\nmake[1]: *** [Makefile:86: done] Error 1\nmake: *** [Makefile:850: land] Error 1\n").unwrap();
    assert_eq!(held(&common, &git_dir, &r, None).unwrap(), None);
    // nor while the orphaned gate still runs: no runner of its own will write its end
    std::fs::write(&attempt, "phase: static\n").unwrap();
    assert_eq!(held(&common, &git_dir, &r, None).unwrap(), None);
    // its own runner living, its attempt log's end line ends it before the `run` line is written: green, red or a red gate
    write(&[&start(me), &early]);
    for end in [
        "\x1b[1mgate green\x1b[0m (the whole suite)",
        "\x1b[1mGATE FAILED: static\x1b[0m",
        "make: *** [Makefile:850: land] Error 2",
    ] {
        std::fs::write(&attempt, format!("phase: static\n{end}\n")).unwrap();
        assert_eq!(held(&common, &git_dir, &r, None).unwrap(), None, "{end}");
    }
    // no `start` line before the early line names no runner of its own: not held
    write(&[&early, &start(me)]);
    std::fs::write(&attempt, "phase: static\n").unwrap();
    assert_eq!(held(&common, &git_dir, &r, None).unwrap(), None);
    drop(lock);
}

// What it would catch: a dead runner's pid, still in the lock file and by now another process's, taken for the attempt's own runner
// in the instant between a new runner's taking of the lock and its writing of its pid.
#[test]
fn a_pid_in_the_lock_file_that_does_not_hold_the_lock_is_no_runner_of_the_attempt() {
    let d = karo_os::tempdir::TempDir::new("land-fixup-reused-pid");
    let common = d.path().join("common");
    std::fs::create_dir_all(karo_text::names::lane_dir(&common)).unwrap();
    let path = karo_text::names::lane_dir(&common).join(runner::RUNNER_LOCK);
    let lock = std::fs::File::create(&path).unwrap();
    assert!(karo_os::tool::flock(&lock, "-x"));
    let mut other = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    std::fs::write(&path, other.id().to_string()).unwrap();
    let reused = own_runner_lives(&common, u64::from(other.id()));
    other.kill().unwrap();
    other.wait().unwrap();
    assert!(!reused);
    let me = u64::from(std::process::id());
    std::fs::write(&path, me.to_string()).unwrap();
    assert!(own_runner_lives(&common, me) && !own_runner_lives(&common, me + 1));
    drop(lock);
}
