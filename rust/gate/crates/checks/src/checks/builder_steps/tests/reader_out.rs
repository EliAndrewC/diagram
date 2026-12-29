// A row on `staging` that its reader has not answered yet.

use serde_json::json;

use super::super::readers;
use super::{git, World};

// check-4461 (2026-12-28) replayed: a row that asks more, handed in with no verdict. Would catch a promotion stopped while its reader is at
// work, adopted it, refused it, or where every reader ended with no verdict, and one that nobody was asked of said nowhere.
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
    w.filed(&["no reader has adopted", "nor was one asked"]);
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
        w.put(".git/karo-lane/lane.jsonl", &log);
        w.ask(&[])
    };
    let way = "and its reader's verdict comes to staging";
    for (name, verdict, note) in [
        (readers::ASKED, None, way),
        (readers::JUDGED, None, way),
        (
            readers::JUDGED,
            None,
            "and 2 readers gave no verdict on it: a task is filed",
        ),
        (readers::JUDGED, Some("adopt"), way),
    ] {
        let got = moved(name, verdict);
        assert_eq!(got.code, 0, "{}", got.stderr);
        let note = format!("note - \"builder-done: apply\" asks more than it did, {note}");
        assert!(got.stdout.contains(&note), "{}", got.stdout);
        assert!(!got.stdout.contains("TO FILE"), "{}", got.stdout);
    }
    let got = moved(readers::JUDGED, Some("refuse"));
    assert_eq!(got.code, 0, "{}", got.stderr);
    let why = "was refused by its reader: a task that takes the step out is filed once";
    assert!(got.stdout.contains(why), "{}", got.stdout);
    assert!(!got.stdout.contains("TO FILE"), "{}", got.stdout);
    assert!(readers::unread(w.root(), "no-such").is_empty());
}
