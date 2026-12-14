//! The listing between two revisions says which of its units are answered (477 T520), beside `tests.rs` for the 1,000-line bar.

use super::run;
use crate::record::testkit::{commit, edit_everything, git, record};

/// `make record-owed BETWEEN=` listed every unit the delta owes and read '48 unit(s) owed', answered or not; the session took it
/// for unanswered and chased answers the store already held (2026-12-14). It marks the answered ones, and `--unanswered` drops them.
#[test]
fn the_listing_between_two_revisions_marks_its_answered_units() {
    let root = record("owed-between-answered");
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
    commit(&root, "edits");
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
