//! The superseded fix-ups the next one asked takes (468 T58): those ended since the last fix-up asked, a folded one left out.

use serde_json::{json, Value};

use super::{pending, remeasured};

fn fixup(batch: &str, repair: &str) -> Value {
    json!({"event": "fixup", "batch": batch, "repair": repair})
}

fn superseded(batch: &str) -> Value {
    json!({"event": "landed", "batch": batch, "ended": {"why": "superseded"}})
}

#[test]
fn the_fix_ups_ended_superseded_since_the_last_one_asked_are_pending_until_folded() {
    let own = |v: &[(&str, &str)]| -> Vec<(String, String)> {
        v.iter()
            .map(|(r, b)| ((*r).to_owned(), (*b).to_owned()))
            .collect()
    };
    // lane-1's ended before lane-2 asked its own: lane-2's asking clears it
    let mut lines = vec![
        fixup("lane-1", "r1"),
        superseded("lane-1"),
        fixup("lane-2", "r2"),
    ];
    assert!(pending(&lines).is_empty());
    // lane-2's ended too, and lane-3's - each its last fix-up's repair; a landed batch, or a batch ended otherwise, is none
    lines.extend([
        fixup("lane-2", "r2"),
        superseded("lane-2"),
        json!({"event": "landed", "batch": "lane-9", "landed": ["x"]}),
        json!({"event": "landed", "batch": "lane-8", "ended": {"why": "ruled"}}),
        json!({"event": "landed", "ended": {"why": "superseded"}}),
        superseded("lane-7"),
        fixup("lane-3", "r3"),
        superseded("lane-3"),
    ]);
    assert_eq!(pending(&lines), own(&[("r3", "lane-3")]));
    lines.insert(lines.len() - 2, superseded("lane-2"));
    assert_eq!(pending(&lines), own(&[("r3", "lane-3")]));
    let lines = vec![
        fixup("lane-1", "r1"),
        fixup("lane-2", "r2"),
        superseded("lane-1"),
        superseded("lane-2"),
    ];
    assert_eq!(pending(&lines), own(&[("r1", "lane-1"), ("r2", "lane-2")]));
    // a folded one is pending no more
    let mut folded = lines.clone();
    folded.push(json!({"event": "folded", "repair": "r1", "into": "r3"}));
    assert_eq!(pending(&folded), own(&[("r2", "lane-2")]));
}

/// 468 T84: the reds a gate measures again - a crate's or a file's lint, format, test or cover-run, a guard message - are left to the
/// next batch's gate; a tier review's finding, a first-pass row (though its text ends in a step's word) and an unknown form are not.
#[test]
fn a_red_a_gate_measures_is_left_and_a_finding_or_a_row_is_folded() {
    for unit in [
        "rust/gate lint",
        "rust/gate format",
        "rust/gate/crates/lane test",
        "rust/gate/crates/pages/src/runner.rs cover-run",
        "guard-message 0b50ae8fabfd0e8e discard-hooks refuse: NEW OR CHANGED, NOT REVIEWED",
    ] {
        assert!(remeasured(unit), "{unit}");
    }
    for unit in [
        "review f119 edge",
        "first-pass push-checks: the coverage of x lint",
        "lint",
        "rust/gate build",
    ] {
        assert!(!remeasured(unit), "{unit}");
    }
}
