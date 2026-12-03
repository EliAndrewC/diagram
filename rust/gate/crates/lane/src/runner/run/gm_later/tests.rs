//! The reading alone (468 T118); the bisection's end on it is `tests/snapshot/red/gm_cut.rs`'s.

use super::*;
use l7r_gate_core::ci::fixtures::{commit, git as run, repo};

const ROWS_AT: &str = "specs/461-x/gm-review.jsonl";

const OWED: &str =
    "{\"kind\": \"question\", \"question\": \"Talk first?\", \"status\": \"owed\"}\n";

#[test]
fn a_question_the_candidate_still_holds_owed_is_not_settled_later_and_one_it_kept_is() {
    let dir = repo("lane-gm-later");
    // no owed question in the prefix: the row is another cause
    assert!(!settled_later(&dir, "HEAD"));
    commit(&dir, ROWS_AT, OWED);
    let prefix = run(&dir, &["rev-parse", "HEAD"]);
    // the candidate is the prefix itself: still owed there
    assert!(!settled_later(&dir, &prefix));
    commit(
        &dir,
        ROWS_AT,
        "{\"kind\": \"question\", \"question\": \"Talk first?\", \"status\": \"kept\"}\n",
    );
    let kept = run(&dir, &["rev-parse", "HEAD"]);
    run(&dir, &["checkout", "-q", &prefix]);
    assert!(settled_later(&dir, &kept));
}
