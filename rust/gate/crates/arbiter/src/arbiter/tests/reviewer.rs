//! A capped round's `accept` says whether it upheld its reviewer or overturned it, in the field `reviewer` (479 T29): an accept
//! closes the unit either way, and of 8 modal accepts read in full on 2026-12-07, 7 upheld the reviewer and one (garden-pond's
//! modal-form) overturned it in its prose alone, so `make reviewer-calibration` could not count FR-028's overturns.

use serde_json::json;

use super::super::{record_batch, record_ruling};
use super::{clone_at, owe, own, refused, rows};

#[test]
fn a_round_accept_names_whether_its_reviewer_was_upheld() {
    let root = clone_at("reviewer-one");
    let t = "round:modal-form|modal:sheet/pond@3";
    owe(
        &root,
        &json!({t: {"kind": "round", "unit": "modal-form|modal:sheet/pond", "feature": "999-x", "t": 1}}),
    );
    let by = |v: serde_json::Value| record_ruling(&own(&root), t, &v, "round-arbiter", None, false);
    refused(
        by(json!({"ruling": "accept", "why": "w"})),
        "a round's `accept` names its reviewer `upheld` or `overturned`",
    );
    refused(
        by(json!({"ruling": "accept", "why": "w", "reviewer": "waived"})),
        "a round's `accept` names its reviewer `upheld` or `overturned`",
    );
    assert!(rows(&root).is_empty());
    let row = by(json!({"ruling": "accept", "why": "w", "reviewer": "overturned"})).unwrap();
    assert_eq!(row["reviewer"], json!("overturned"));
    assert_eq!(rows(&root)[0]["reviewer"], json!("overturned"));
}

#[test]
fn only_a_round_accept_owes_it() {
    let root = clone_at("reviewer-others");
    let ask = record_ruling(
        &own(&root),
        "ask:q",
        &json!({"ruling": "accept", "why": "w"}),
        "round-arbiter",
        None,
        false,
    )
    .unwrap();
    assert!(ask.get("reviewer").is_none());
    owe(
        &root,
        &json!({"round:modal-form|modal:sheet/pond@3": {"kind": "round", "unit": "modal-form|modal:sheet/pond", "feature": "999-x", "t": 1}}),
    );
    let more = record_ruling(
        &own(&root),
        "round:modal-form|modal:sheet/pond@3",
        &json!({"ruling": "continue", "why": "w", "reviewer": "upheld"}),
        "round-arbiter",
        None,
        false,
    )
    .unwrap();
    assert_eq!(more["reviewer"], json!("upheld"));
    refused(
        record_ruling(
            &own(&root),
            "ask:r",
            &json!({"ruling": "continue", "why": "w", "reviewer": "maybe"}),
            "round-arbiter",
            None,
            false,
        ),
        "`reviewer` is `upheld` or `overturned`",
    );
}

#[test]
fn a_batch_accept_names_it_once_and_an_exception_its_own() {
    let root = clone_at("reviewer-batch");
    owe(
        &root,
        &json!({"round:a|q:1@3": {"kind": "round", "unit": "a|q:1", "feature": "999-x", "t": 1}, "round:b|q:2@3": {"kind": "round", "unit": "b|q:2", "feature": "999-x", "t": 1}}),
    );
    let triggers = ["round:a|q:1@3", "round:b|q:2@3"];
    let by = |v: serde_json::Value| record_batch(&own(&root), &v, "round-arbiter", None);
    refused(
        by(
            json!({"ruling": "accept", "why": "w", "triggers": triggers, "exceptions": {"round:b|q:2@3": {"ruling": "accept", "why": "o", "reviewer": "overturned"}}}),
        ),
        "round:a|q:1@3: a round's `accept` names its reviewer",
    );
    assert!(rows(&root).is_empty());
    let done = by(json!({"ruling": "accept", "why": "w", "reviewer": "upheld", "triggers": triggers, "exceptions": {"round:b|q:2@3": {"ruling": "accept", "why": "o", "reviewer": "overturned"}}})).unwrap();
    assert_eq!(done[0]["reviewer"], json!("upheld"));
    assert_eq!(done[1]["reviewer"], json!("overturned"));
}
