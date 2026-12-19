// The coordinating session's restart record (494 T91): one try an update, each restart told once, a failed one never.
// GUARD_EDIT_OK: feature 494 T91 - adding an operation, the restart's record, its cases

use std::path::Path;

use serde_json::{json, Value};

use super::{append, lines, restarted, said, told, tried, untold, LOG};
use l7r_base::tempdir::TempDir;

fn attempt(session: &str, to: &str) -> Value {
    json!({"utc": "2026-12-19T18:42:25Z", "event": "try", "session": session, "job": "c82709dc", "from": "2.1.352", "to": to, "running": []})
}

// Asserts COORDINATOR_KEPT_AWAKE.restart_on_update.
#[test]
fn an_update_is_tried_once_a_session_and_told_once() {
    let t = TempDir::new("respawn-record");
    let common = t.path().join(".git");
    assert!(!tried(&common, "s1", "2.1.353"));
    assert_eq!(untold(&common, "s1"), None);
    append(&common, &attempt("s1", "2.1.353")).unwrap();
    assert!(tried(&common, "s1", "2.1.353"));
    assert!(!tried(&common, "s1", "2.1.354") && !tried(&common, "s2", "2.1.353"));
    // the hook may read before the runner writes the outcome, and after it
    let one = untold(&common, "s1").unwrap();
    append(
        &common,
        &json!({"event": "done", "session": "s1", "to": "2.1.353", "ok": true}),
    )
    .unwrap();
    assert_eq!(untold(&common, "s1"), Some(one.clone()));
    assert_eq!(untold(&common, "s2"), None);
    assert!(!restarted(&common, "s1"));
    told(&common, &one, "2026-12-19T18:42:27Z").unwrap();
    assert!(restarted(&common, "s1") && !restarted(&common, "s2"));
    assert_eq!(untold(&common, "s1"), None);
    // a try that failed restarted nothing: there is nothing to tell
    append(&common, &attempt("s1", "2.1.354")).unwrap();
    append(
        &common,
        &json!({"event": "done", "session": "s1", "to": "2.1.354", "ok": false}),
    )
    .unwrap();
    assert_eq!(untold(&common, "s1"), None);
    // a torn line is passed over
    let file = l7r_base::names::lane_dir(&common).join(LOG);
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, format!("{text}{{\"event\"\n")).unwrap();
    assert_eq!(lines(&common).len(), 5);
}

// Asserts COORDINATOR_KEPT_AWAKE.restart_on_update: no record, no restart.
#[test]
fn a_record_that_cannot_be_written_is_an_error() {
    let t = TempDir::new("respawn-unwritable");
    let common = t.path().join(".git");
    std::fs::write(&common, "").unwrap();
    assert!(append(&common, &json!({})).is_err());
}

// Asserts COORDINATOR_KEPT_AWAKE.restart_on_update.
#[test]
fn the_session_is_told_both_versions_the_watchdog_and_what_ran() {
    let tree = Path::new("/r/coordinator");
    let mut a = attempt("s1", "2.1.353");
    let bare = said(&a, tree);
    for want in [
        "from Claude Code 2.1.352 to 2.1.353",
        "Tell the GM so in one line",
        "`claude attach c82709dc`",
        "the end of this turn starts it again in /r/coordinator",
    ] {
        assert!(bare.contains(want), "{want}: {bare}");
    }
    for absent in ["Background commands", "Stopped;"] {
        assert!(!bare.contains(absent), "{absent}: {bare}");
    }
    a["running"] = json!([{"kind": "shell", "label": "df alarm"}, {"kind": "monitor", "label": "the log"}, {}]);
    let full = said(&a, tree);
    let (shells, rest) = full.split_once("- Stopped;").unwrap();
    assert!(shells.contains("  - shell: df alarm"), "{full}");
    for want in ["  - monitor: the log", "  - task: no label"] {
        assert!(rest.contains(want), "{want}: {full}");
    }
    // a line with no job or version still says what it can
    assert!(said(&json!({}), tree).contains("from Claude Code an unread version"));
}
