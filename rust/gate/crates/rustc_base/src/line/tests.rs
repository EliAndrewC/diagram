use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use super::Line;

// `s` seconds since the epoch.
fn at(s: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(s)
}

fn row(line: &Line) -> Value {
    Value::Object(line.fields().into_iter().collect())
}

// Catches a kind told as another: each word a ticket may begin with, as `Pool::kind` and `_build_slot_kind` write them.
#[test]
fn a_ticket_s_kind_is_told_by_its_line_and_its_count_of_places() {
    let told = |kind: &str| row(&Line::stood(kind, kind, at(7)));
    for (kind, line, places) in [
        ("wait-0-4-2-8-111-", "ordinary", 8),
        ("wait-1-4-2-10-111-", "short", 10),
        ("wait-2-0-0-8-111-", "critical", 8),
        ("wait-first-0-4-2-5-111-", "first", 5),
        ("wait-gate-4-2-8-111-", "gate", 8),
    ] {
        let ticket = &kind[5..kind.len() - 1];
        let want = json!({"line": line, "places": places, "ticket": ticket, "line_since": 7.0});
        assert_eq!(told(kind), want);
    }
    // a kind this does not know is still written whole
    assert_eq!(
        told("wait-9-1-"),
        json!({"ticket": "9-1", "line_since": 7.0})
    );
}

// Catches a moved count, or a time out of the line, left unsaid: either is a reason to be passed.
#[test]
fn a_wait_says_the_line_it_moved_to_and_that_it_left_it() {
    let (five, nine) = ("wait-0-4-2-5-111-", "wait-0-4-2-9-111-");
    let moved = json!({"line": "ordinary", "places": 5, "ticket": "0-4-2-5-111", "ticket_end": "0-4-2-9-111", "line_since": 8.0});
    assert_eq!(row(&Line::stood(five, nine, at(8))), moved);
    let twice = Line::stood(five, five, at(7))
        .left()
        .and(Line::stood(nine, nine, at(8)));
    let mut left = moved;
    left["left_line"] = json!(true);
    assert_eq!(row(&twice), left);
    let after = Line::default().left().and(Line::stood(five, five, at(9)));
    assert_eq!(row(&after)["left_line"], json!(true));
    assert_eq!(row(&after)["ticket"], json!("0-4-2-5-111"));
    assert_eq!(row(&Line::default().left()), json!({"left_line": true}));
}

#[test]
fn a_shell_s_word_is_read_and_one_that_is_none_refused() {
    let (five, nine) = ("wait-0-4-2-5-111-", "wait-gate-4-2-9-111-");
    let read = |w: String| Line::read(&w);
    assert_eq!(
        read(format!("{five},{nine},8000000,")),
        Some(Line::stood(five, nine, at(8)))
    );
    assert_eq!(
        read(format!("{five},{five},8000000,left")),
        Some(Line::stood(five, five, at(8)).left())
    );
    assert_eq!(read(",,,left".to_owned()), Some(Line::default().left()));
    for no in [
        "",
        "x,y,",
        "wait-0-4-2-5-111-,,",
        "wait-0-4-2-many-111-,wait-0-4-2-5-111-,",
        "wait-0-4-,wait-0-4-,",
    ] {
        assert_eq!(Line::read(no), None, "{no}");
    }
}
