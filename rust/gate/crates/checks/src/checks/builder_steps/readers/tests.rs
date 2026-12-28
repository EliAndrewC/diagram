// Who reads a row, by moves given as values: no repository stands here.

use serde_json::json;

use super::*;

fn asked(rows: &[(&str, &str)]) -> Value {
    let rows: Vec<Value> = rows
        .iter()
        .map(|(s, k)| json!({"step": s, "key": k}))
        .collect();
    json!({"move": ASKED, "rows": rows})
}

fn ended(step: &str, key: &str, verdict: Option<&str>) -> Value {
    json!({"move": JUDGED, "utc": "2026-12-28T14:00:00Z", "rows": [{"step": step, "key": key, "verdict": verdict}]})
}

// Would catch a reader at work read as nobody, a verdict on other answers taken for these, and a reader that fails asked for without end.
// Asserts BUILDER_STEP_WEIGHED.reader_asked_as_it_lands
#[test]
fn a_reading_is_known_by_the_step_and_the_answers_it_was_asked_of() {
    let mut moves = vec![asked(&[("one", "k1"), ("two", "k2")])];
    assert_eq!(reading(&moves, "two", "k2"), Reading::Out);
    assert_eq!(reading(&moves, "two", "k3"), Reading::Nobody(0));
    moves.push(ended("two", "k2", Some("adopt")));
    assert_eq!(reading(&moves, "one", "k1"), Reading::Out);
    assert_eq!(
        reading(&moves, "two", "k2"),
        Reading::Said("adopt".to_owned())
    );
    for n in 1..TRIES {
        moves.push(ended("one", "k1", None));
        let again = Reading::Again(n, "2026-12-28T14:00:00Z".to_owned());
        assert_eq!(reading(&moves, "one", "k1"), again);
        moves.push(asked(&[("one", "k1")]));
    }
    moves.push(ended("one", "k1", None));
    assert_eq!(reading(&moves, "one", "k1"), Reading::Nobody(TRIES));
}

// Would catch a verdict given to a step whose name opens another's, one read out of the reasons, and a step left out taken for adopted.
// Asserts BUILDER_STEP_WEIGHED.reader_asked_as_it_lands
#[test]
fn each_step_s_verdict_is_read_from_the_line_that_opens_with_it() {
    let steps = [
        "builder-done: carry",
        "builder-done: carry-on",
        "brief",
        "read: docs/a.md",
    ];
    let reply = "**ADOPT builder-done: carry-on**\n- `seen`: HOLDS, I would not REFUSE brief\n`REFUSE builder-done: carry` - it waits\nADOPT \"read: docs/a.md\"\nADOPT nothing known\n";
    let want = [Some("refuse"), Some("adopt"), None, Some("adopt")];
    assert_eq!(verdicts(reply, &steps), want);
    // Asserts BUILDER_STEP_WEIGHED.reader_notes_filed.
    let reply =
        "ADOPT brief\n- NOTE brief: FEW - \"a\"\nNOTE brief: TWICE - \"b\"\nNOTE brief-two: FEW\n";
    assert_eq!(notes(reply, "brief"), ["FEW - \"a\"", "TWICE - \"b\""]);
}

// Would catch a verdict written on answers changed since they were read, or on a row that is gone, and one filed twice.
// Asserts BUILDER_STEP_WEIGHED.verdict_files_itself
#[test]
fn a_verdict_is_put_on_the_answers_it_was_given_on_alone() {
    let text =
        r#"{"steps": [{"step": "one", "minutes_day": 2}, {"step": "gone", "state": "out"}]}"#;
    let key = key_of(text, "one").unwrap();
    let by = ("adopt", "r1", "2026-12-28");
    let new = judged(text, ("one", &key), by).unwrap().unwrap();
    assert_eq!(key_of(&new, "one").as_deref(), Some(&*key));
    assert_eq!(
        held_of(&list::parsed(&new).unwrap(), "one", &key).as_deref(),
        Some("adopt")
    );
    assert_eq!(judged(&new, ("one", &key), by), Ok(None));
    let gone = key_of(text, "gone").unwrap();
    for (step, key) in [("one", "k"), ("none", &*key), ("gone", &*gone)] {
        assert!(judged(text, (step, key), by)
            .unwrap_err()
            .contains("has no row on staging"));
    }
    assert!(judged("[]", ("one", &key), by)
        .unwrap_err()
        .contains("is no list of steps"));
}

// Would catch a row read though it asks no more than it did.
// Asserts BUILDER_STEP_WEIGHED.reader_asked_as_it_lands
#[test]
fn a_row_that_asks_more_wants_a_reader_and_one_that_asks_less_none() {
    let faults =
        json!({"what": "w", "count": 4, "days": 1, "when": "caught", "min_each": 2.5, "from": "f"});
    let row = |minutes: u32| vec![json!({"step": "one", "minutes_day": minutes, "faults": faults})];
    let read = |_: &str| Some("4 of 2.5".to_owned());
    let owed = unread_of(&row(3), &row(2), &read);
    assert_eq!(owed, [("one".to_owned(), list::key(&row(3)[0]))]);
    assert!(unread_of(&row(1), &row(2), &read).is_empty());
    // its own figures refuse it: no reader is spent on it
    assert!(unread_of(&row(11), &row(2), &read).is_empty());
}
