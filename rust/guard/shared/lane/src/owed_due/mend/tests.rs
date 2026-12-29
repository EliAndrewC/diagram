// A mend stands owed until its batch passes, once however often it is recorded, and neither wakes the session nor holds its stop.

use serde_json::json;

use karo_os::tempdir::TempDir;

use super::super::{due_open, open_ids, FILE};
use super::{close, keep, open_lines, red_now, standing, Mend};

// Asserts COORDINATOR_KEPT_AWAKE.mend_owed_till_passed.
#[test]
fn a_mend_stands_once_and_silent_until_it_is_closed() {
    let dir = TempDir::new("owed-mend");
    let at = dir.path();
    std::fs::write(at.join(FILE), "{\"note\":\"other\",\"state\":\"open\"}\n").unwrap();
    let batches = ["check-1".to_owned(), "check-2".to_owned()];
    let mut m = Mend {
        commit: "0123456789abcdef",
        subject: "S9: the list",
        batches: &batches[..1],
        answers: "1. a b",
    };
    keep(at, 60, &m).unwrap();
    m.batches = &batches;
    keep(at, 120, &m).unwrap();
    assert_eq!(standing(at), [(2, "0123456789abcdef".to_owned())]);
    let said = open_lines(at);
    assert_eq!(said, ["#2 a mend of promotion's red check-1, check-2: 0123456789 (S9: the list) - NOT FIXED YET since 1970-01-01T00:02:00Z"]);
    assert_eq!(open_ids(at), [1]);
    assert!(due_open(at, u64::MAX / 2).is_empty());
    close(at, 180, "other", "x").unwrap();
    assert_eq!(standing(at).len(), 1);
    close(at, 180, m.commit, "check-3 passed with it").unwrap();
    assert!(standing(at).is_empty() && open_lines(at).is_empty());
    let text = std::fs::read_to_string(at.join(FILE)).unwrap();
    assert!(text.contains("check-3 passed with it") && text.lines().count() == 2);
    assert!(keep(&at.join("none"), 0, &m).unwrap_err().contains(FILE));
}

// A search's prefix runs say nothing of the batch, and a move of `develop` ends its red.
// Asserts COORDINATOR_KEPT_AWAKE.mend_owed_till_passed.
#[test]
fn promotion_stands_red_from_a_whole_red_run_until_develop_moves() {
    let run = |code: i64| json!({"tier": "check", "event": "run", "id": "check-7", "code": code});
    let prefix =
        json!({"tier": "check", "event": "run", "id": "check-7", "code": 0, "prefix": "a"});
    let moved = json!({"tier": "check", "event": "moved", "id": "check-7"});
    assert_eq!(red_now(&[run(2), prefix]), Some("check-7".to_owned()));
    assert_eq!(red_now(&[run(2), moved]), None);
    assert_eq!(red_now(&[run(0)]), None);
    assert_eq!(red_now(&[]), None);
}
