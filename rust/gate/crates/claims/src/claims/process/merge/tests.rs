// The process claims' index and blocks merged from three sides: a row one side touched, a row both did, and the blocks the rows cite.

use serde_json::{json, Value};

use super::{blocks, index};
use crate::claims::index::{index_text, store_text};

fn text(rows: &Value) -> String {
    index_text(rows.as_object().unwrap())
}

fn store(blocks: &Value) -> String {
    store_text(blocks.as_object().unwrap())
}

fn row(note: &str) -> Value {
    json!({"note": note, "verdict": "IN-STEP"})
}

fn touched(note: &str) -> Value {
    json!({"note": note, "triage": "touched", "verdict": "IN-STEP"})
}

// The key `k` as the three sides hold it, Null for a side without it, merged beside a row no side moves: the merged row, Null for none.
fn one(sides: [Value; 3]) -> Result<Value, String> {
    let [base, ours, theirs] = sides.map(|row| {
        let mut rows = json!({"z": {"note": "stands"}});
        if !row.is_null() {
            rows["k"] = row;
        }
        text(&rows)
    });
    let merged: Value = serde_json::from_str(&index(&base, &ours, &theirs)?).unwrap();
    assert_eq!(merged["z"], json!({"note": "stands"}));
    Ok(merged["k"].clone())
}

#[test]
fn a_row_one_side_added_changed_or_removed_is_that_sides() {
    let (was, now) = (row("was"), row("now"));
    for (base, side) in [
        (Value::Null, now.clone()),
        (was.clone(), now),
        (was, Value::Null),
    ] {
        let ours = one([base.clone(), side.clone(), base.clone()]);
        assert_eq!(ours, Ok(side.clone()));
        let theirs = one([base.clone(), base, side.clone()]);
        assert_eq!(theirs, Ok(side));
    }
}

#[test]
fn a_row_both_sides_changed_alike_is_taken() {
    assert_eq!(one([row("was"), row("now"), row("now")]), Ok(row("now")));
    assert_eq!(one([Value::Null, row("now"), row("now")]), Ok(row("now")));
    assert_eq!(one([row("was"), Value::Null, Value::Null]), Ok(Value::Null));
}

// Catches a merge that takes the clearing side, by which a check that a triage asked for would be lost with nothing said.
#[test]
fn of_two_changes_the_one_that_leaves_the_claim_owed_wins() {
    let (was, owed, clear) = (row("was"), touched("was"), row("cleared"));
    let ours = one([was.clone(), owed.clone(), clear.clone()]);
    assert_eq!(ours, Ok(owed.clone()));
    let theirs = one([was.clone(), clear.clone(), owed.clone()]);
    assert_eq!(theirs, Ok(owed.clone()));
    // both owed: the clone's own
    let both = one([was.clone(), owed.clone(), touched("other")]);
    assert_eq!(both, Ok(owed));
    // a claim with no row is new, so a removal leaves it owed too
    let gone = one([was.clone(), Value::Null, clear.clone()]);
    assert_eq!(gone, Ok(Value::Null));
    assert_eq!(one([was, clear, Value::Null]), Ok(Value::Null));
}

#[test]
fn two_changes_of_which_neither_leaves_the_claim_owed_stop_and_name_it() {
    let said = one([row("was"), row("one"), row("other")]);
    assert_eq!(
        said,
        Err("both sides changed a claim's row, and neither leaves it owed a check: k".to_owned())
    );
}

#[test]
fn a_side_that_is_no_json_object_stops() {
    assert!(index("{}", "<<<<<<<", "{}").is_err());
    assert!(index("{}", "{}", "[]").is_err());
    assert!(blocks("{}", &["[]".to_owned()]).is_err());
}

#[test]
fn the_blocks_are_those_the_merged_rows_cite_from_whichever_side_holds_them() {
    let cites = |digest: &str| json!({"pages": {"A_RULE": {"blocks": [digest, "both"]}}});
    let rows = text(&json!({"a": cites("mine"), "b": cites("yours"), "c": {"note": "no pages"}}));
    let ours = store(&json!({"both": "B", "dropped": "D", "mine": "M"}));
    let theirs = store(&json!({"both": "B", "yours": "a \u{201c}quoted\u{201d} word"}));
    assert_eq!(
        blocks(&rows, &[ours.clone(), theirs]),
        Ok("{\n\"both\": \"B\",\n\"mine\": \"M\",\n\"yours\": \"a \u{201c}quoted\u{201d} word\"\n}\n".to_owned())
    );
    let other = store(&json!({"mine": "another text"}));
    assert_eq!(
        blocks(&rows, &[ours, other]),
        Err("two texts under one digest: mine".to_owned())
    );
}
