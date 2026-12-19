// The rule on rows held in memory (468 T118, 491 T11). Git's reading of them, at a bisection's prefix and at the candidate, is the kept
// bisection's (`tests/snapshot/red.rs`); the bisection's end on a prefix it gates alone is `snapshot/red/bisect/step/tests.rs`'s.

use super::*;

fn row(question: &str, status: &str) -> Value {
    serde_json::json!({"kind": "question", "question": question, "status": status})
}

// 468 T118: a question is matched by its text, not its place; one unanswered, or a feature that owes none, settles nothing.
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
