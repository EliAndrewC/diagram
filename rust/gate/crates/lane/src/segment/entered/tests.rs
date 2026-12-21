// A stage's start (501 T27): the earliest entry standing of the set's changes, kept over a red run and a re-snapshot, reset by an
// ejection alone.

use serde_json::{json, Value};

use super::since;

fn snapshot(utc: &str, changes: &[&str]) -> Value {
    json!({"utc": utc, "event": "snapshot", "changes": changes})
}

fn eject(change: &str) -> Value {
    json!({"event": "eject", "change": change})
}

// `lines` oldest first, the set the newest snapshot.
fn read(lines: &[Value]) -> Option<String> {
    let newest: Vec<Value> = lines.iter().rev().cloned().collect();
    let set = newest.iter().find(|x| x["event"] == "snapshot").unwrap();
    since(
        &newest,
        set,
        |x| x["event"] == "snapshot",
        |x| x["event"] == "eject",
    )
    .map(str::to_owned)
}

#[test]
fn a_red_run_then_a_re_snapshot_keeps_the_first_entry() {
    // check-3483's shape: frozen at 14:00, red, frozen again at 15:36 and 16:57 with one change more each time
    let lines = [
        snapshot("2026-12-21T14:00:30Z", &["a", "b"]),
        json!({"event": "run", "code": 2}),
        snapshot("2026-12-21T15:36:11Z", &["a", "b", "c"]),
        json!({"event": "run", "code": 2}),
        snapshot("2026-12-21T16:57:06Z", &["a", "b", "c", "d"]),
    ];
    assert_eq!(read(&lines).as_deref(), Some("2026-12-21T14:00:30Z"));
}

#[test]
fn an_ejected_change_enters_again_when_it_next_promotes() {
    // `a` ejected: its 14:00 entry is gone, its next entry 15:36; `b` came in at 15:00 and was never ejected
    let lines = [
        snapshot("2026-12-21T14:00:00Z", &["a"]),
        eject("a"),
        snapshot("2026-12-21T15:00:00Z", &["b"]),
        snapshot("2026-12-21T15:36:00Z", &["a", "b"]),
    ];
    assert_eq!(read(&lines).as_deref(), Some("2026-12-21T15:00:00Z"));
    // the changes that entered first have landed: the set's own changes alone are read
    let lines = [
        snapshot("2026-12-21T13:00:00Z", &["z"]),
        snapshot("2026-12-21T14:00:00Z", &["a"]),
        eject("a"),
        snapshot("2026-12-21T15:36:00Z", &["a", "c"]),
    ];
    assert_eq!(read(&lines).as_deref(), Some("2026-12-21T15:36:00Z"));
}

#[test]
fn a_set_with_no_entry_standing_reads_its_own_time() {
    // every change ejected after the set froze (its re-check to come), and a line with no `utc` naming none
    let lines = [
        json!({"event": "snapshot", "changes": ["a"]}),
        json!({"event": "eject"}),
        snapshot("2026-12-21T14:00:00Z", &["a"]),
        eject("a"),
    ];
    assert_eq!(read(&lines).as_deref(), Some("2026-12-21T14:00:00Z"));
    assert_eq!(read(&[json!({"event": "snapshot"})]), None);
}
