// The listing between two revisions says which of its units are answered.

use super::run;
use crate::record::testkit::{edit_everything, held};
use karo_gate_core::ci::fixtures::{commit_all, git};

// `make record-owed BETWEEN=` lists every unit the delta owes, answered or not, so it marks the answered ones, or its count would be
// read as answers still to get; `--unanswered` drops them.
// Asserts RECORD_CHECKS_OWED_BY_WORDS.listing_marks_answered.
#[test]
fn the_listing_between_two_revisions_marks_its_answered_units() {
    let root = held("owed-between-answered");
    edit_everything(&root);
    let answer = [
        "--answer",
        "record-format",
        "--result",
        "r",
        "--q",
        "94",
        "--reason",
        "a stated reason",
    ];
    assert_eq!(run(&root, &answer).code, 0);
    let base = git(&root, &["rev-parse", "HEAD"]);
    commit_all(&root, "edits");
    let between = run(&root, &["--between", &base, "HEAD"]).stdout;
    assert!(
        between.contains("still unanswered")
            && between.contains("  [answered] record-format:0094  - "),
        "{between}"
    );
    let open = run(
        &root,
        &["--between", &base, "HEAD", "--unanswered", "--slugs"],
    )
    .stdout;
    assert!(
        !open.contains("record-format:0094\n") && !open.is_empty(),
        "{open}"
    );
}
