// A row on `staging` that its reader has not answered yet.

use serde_json::json;

use super::super::readers;
use super::{git, World};

// check-4461 (2026-12-28) replayed: a row that asks more, handed in with no verdict. Would catch a promotion stopped while its reader is at
// work or once it was adopted, one let through that its reader refused, and one let through that nobody reads.
// Asserts BUILDER_STEP_WEIGHED.reader_asked_as_it_lands
#[test]
fn a_row_whose_reader_is_at_work_stops_no_promotion() {
    let w = World::new("steps-reader-out");
    assert!(readers::unread(w.root(), "HEAD").is_empty());
    git(w.root(), &["checkout", "-q", "--detach"]);
    let mut rows = w.rows();
    rows[1]["minutes_day"] = json!(3);
    w.list(&rows);
    git(w.root(), &["commit", "-qam", "a row that asks more"]);
    w.refused(&["no reader has adopted"]);
    let owed = readers::unread(w.root(), "HEAD");
    let [(step, key)] = owed.as_slice() else {
        panic!("{owed:?}")
    };
    assert_eq!(step, "builder-done: apply");
    let held = |key: &str| readers::held(w.root(), "HEAD", step, key);
    assert_eq!((held(key).as_deref(), held("another")), (Some(""), None));
    let mut log = String::new();
    let mut moved = |name: &str, verdict: Option<&str>| {
        let row = json!({"step": step, "key": key, "verdict": verdict});
        log += &(json!({"event": "move", "move": name, "rows": [row]}).to_string() + "\n");
        w.put(".git/l7r-lane/lane.jsonl", &log);
        w.ask(&[])
    };
    let note = "note - \"builder-done: apply\" asks more than it did, and its reader's";
    for (name, verdict) in [
        (readers::ASKED, None),
        (readers::JUDGED, None),
        (readers::JUDGED, Some("adopt")),
    ] {
        let got = moved(name, verdict);
        assert_eq!(got.code, 0, "{}", got.stderr);
        assert!(got.stdout.contains(note), "{}", got.stdout);
    }
    let got = moved(readers::JUDGED, Some("refuse"));
    assert_eq!(got.code, 1);
    let why = "was refused by its reader, whose verdict is on staging: take the step out";
    assert!(got.stderr.contains(why), "{}", got.stderr);
    assert!(readers::unread(w.root(), "no-such").is_empty());
}
