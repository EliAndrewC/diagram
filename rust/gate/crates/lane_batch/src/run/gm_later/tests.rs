// The rule on rows held in memory. Git's reading of them, at a bisection's prefix and at the candidate, is tested on a real
// repository in `rust/gate/crates/lane_snapshot/src/run/tests/snapshot/red.rs`, and how the bisection ends on a prefix it gates
// alone in `rust/gate/crates/lane_snapshot/src/run/snapshot/red/bisect/step/tests.rs`.

use super::*;

fn row(question: &str, status: &str) -> Value {
    serde_json::json!({"kind": "question", "question": question, "status": status})
}

// A question is matched by its text, not its place. One left unanswered is not settled, and a feature that owes none settles
// nothing.
// Asserts GM_REVIEW_AFTER_LANDING.owed_question_holds.
#[test]
fn every_question_owed_here_must_be_settled_later() {
    let here = [row("One?", "owed"), row("Two?", "kept")];
    assert_eq!(
        settles(&here, &[row("New?", "owed"), row("One?", "cut")]),
        Some(true)
    );
    assert_eq!(settles(&here, &[row("One?", "owed")]), Some(false));
    assert_eq!(settles(&here, &[]), Some(false));
    let mut reviewed = row("One?", "owed");
    reviewed["reviewed"] = serde_json::json!("2026-12-03");
    assert_eq!(settles(&here, &[reviewed]), Some(true));
    assert_eq!(settles(&[row("Two?", "kept")], &[]), None);
    assert!(every(&[None, Some(true)]));
    assert!(!every(&[Some(true), Some(false)]));
    assert!(!every(&[None]) && !every(&[]));
}

#[test]
fn only_the_gm_questions_row_is_one() {
    assert!(is_row(&format!(
        "first-pass push-checks: {ROW} (make gm-review)"
    )));
    assert!(!is_row("first-pass spec-lint: specs/465-a/tasks.md:22"));
}
