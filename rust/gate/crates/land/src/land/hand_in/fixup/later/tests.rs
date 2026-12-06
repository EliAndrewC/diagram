//! A fix-up's later reds, read since its brief, and a tree whose shown file cannot be written (lane-74's fix-up r118).

use l7r_shared::builder_queue::repairs::Repair;
use l7r_shared::lane_wake;

use super::held;

/// Two reds appended to repair r1, one before the brief at 01:00 and one after: only the later is named; a git directory that
/// cannot hold the shown file is an error naming it.
#[test]
fn a_red_appended_before_the_brief_is_not_named_and_an_unwritable_shown_file_is_an_error() {
    let d = l7r_shared::tempdir::TempDir::new("land-fixup-later");
    let common = d.path().join("common");
    let lane = lane_wake::dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let lines = [
        r#"{"event": "owed", "batch": "b1", "repair": "r1", "utc": "2026-12-01T00:30:00Z", "appended": ["rust/old lint"]}"#,
        r#"{"event": "owed", "batch": "b1", "repair": "r1", "utc": "2026-12-01T01:30:00Z", "appended": ["rust/new lint"]}"#,
    ];
    std::fs::write(lane.join(lane_wake::FILE), lines.join("\n") + "\n").unwrap();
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

/// A fix-up owed again, early, on an attempt whose gate already ended (lane-147's r196: the tier review's red re-owed it after the
/// attempt's `beside` line): not held as a gate still running, though the runner lives.
#[test]
fn a_fix_up_owed_again_after_its_gate_ended_is_not_held_for_that_gate() {
    let d = l7r_shared::tempdir::TempDir::new("land-fixup-again");
    let common = d.path().join("common");
    let lane = lane_wake::dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let early =
        r#"{"event": "fixup", "batch": "b1", "repair": "r1", "early": true, "attempt": "/a.log"}"#;
    let lines = [
        early,
        r#"{"event": "beside", "batch": "b1", "attempt": "/a.log"}"#,
        early,
    ];
    std::fs::write(lane.join(lane_wake::FILE), lines.join("\n") + "\n").unwrap();
    let lock = std::fs::File::create(lane.join(lane_wake::RUNNER_LOCK)).unwrap();
    assert!(l7r_shared::tool::flock(&lock, "-x") && lane_wake::runner_lives(&common));
    let r = Repair {
        id: "r1".to_owned(),
        batch: "b1".to_owned(),
        ..Repair::default()
    };
    let git_dir = d.path().join("git");
    std::fs::create_dir_all(&git_dir).unwrap();
    assert_eq!(held(&common, &git_dir, &r, None).unwrap(), None);
    // with no end line, the same early line is held while the runner lives
    std::fs::write(lane.join(lane_wake::FILE), format!("{early}\n")).unwrap();
    let why = held(&common, &git_dir, &r, None).unwrap().unwrap();
    assert!(why.contains("its gate still runs (/a.log)"), "{why}");
    drop(lock);
}

/// A fix-up owed early during a SECOND gate on the same attempt file (lane-108 to lane-143 reused `<batch>.beside-1.log` for the
/// fix-up check's beside gate, 472 T39): the first gate's `beside` line, its `t0` not the early line's, ends nothing - held while
/// the runner lives; the second gate's `beside` line, its `t0` the early line's, ends it. A `run` line of the file ends it wherever.
#[test]
fn an_earlier_gate_on_the_same_file_does_not_end_a_later_gates_early_fix_up() {
    let d = l7r_shared::tempdir::TempDir::new("land-fixup-second-gate");
    let common = d.path().join("common");
    let lane = lane_wake::dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let first = r#"{"event": "beside", "batch": "b1", "attempt": "/a.log", "t0": "T1"}"#;
    let early = r#"{"event": "fixup", "batch": "b1", "repair": "r1", "early": true, "attempt": "/a.log", "t0": "T2"}"#;
    let second = r#"{"event": "beside", "batch": "b1", "attempt": "/a.log", "t0": "T2"}"#;
    let run = r#"{"event": "run", "batch": "b1", "attempt": "/a.log"}"#;
    let lock = std::fs::File::create(lane.join(lane_wake::RUNNER_LOCK)).unwrap();
    assert!(l7r_shared::tool::flock(&lock, "-x") && lane_wake::runner_lives(&common));
    let r = Repair {
        id: "r1".to_owned(),
        batch: "b1".to_owned(),
        ..Repair::default()
    };
    let git_dir = d.path().join("git");
    std::fs::create_dir_all(&git_dir).unwrap();
    let write = |lines: &[&str]| {
        std::fs::write(lane.join(lane_wake::FILE), lines.join("\n") + "\n").unwrap();
    };
    write(&[first, early]);
    let why = held(&common, &git_dir, &r, None).unwrap().unwrap();
    assert!(why.contains("its gate still runs (/a.log)"), "{why}");
    write(&[first, second, early]);
    assert_eq!(held(&common, &git_dir, &r, None).unwrap(), None);
    write(&[run, early]);
    assert_eq!(held(&common, &git_dir, &r, None).unwrap(), None);
    drop(lock);
}

/// A tier review finding appended to a fix-up at work (468 T244): the refusal names it with its class, commit and text, as the
/// restart's Mend list did (`dispatch/builder.rs`'s `mend`), not by its unit alone; a finding with no line in the review's log, and a
/// unit of another kind, are named as they stand.
#[test]
fn an_appended_review_finding_is_named_with_its_text() {
    let d = l7r_shared::tempdir::TempDir::new("land-fixup-review-text");
    let common = d.path().join("common");
    let lane = lane_wake::dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let owed = r#"{"event": "owed", "batch": "b1", "repair": "r1", "utc": "2026-12-01T01:30:00Z", "appended": ["review f9 edge", "review f10 prose", "rust/lane lint"]}"#;
    std::fs::write(lane.join(lane_wake::FILE), format!("{owed}\n")).unwrap();
    let findings = [
        r#"{"event": "finding", "batch": "b0", "id": "f9", "commit": "0000000000ff", "text": "another batch's"}"#,
        r#"{"event": "finding", "batch": "b1", "id": "f9", "commit": "abcdef1234567", "text": "the empty list is never read"}"#,
    ];
    let log = l7r_gate_reviews::reviews::tier_review::path(&common);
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
