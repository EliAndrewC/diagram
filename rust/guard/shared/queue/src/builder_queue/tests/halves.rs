// 477 T538: a build half run with no queue line (the run list's `Unlisted` work) hands in with a done line naming no entry, and
// that line ended the closing half's queue entry - the task's first line - so the closing half read `built` and was never READY.
// GUARD_EDIT_OK: feature 477 T538 - a test of a build half's unentried done line ending no closing-half entry

use super::*;
use l7r_base::names::POOL_LOG;

// RED FIRST (477 T538; 486 T06 and T12, 2026-12-14): 486 T12's build half, briefed from the run list, wrote a done line with no
// `"entry"`; its closing half, queued after, read `built` (the carry of T12's done commit owed), and the runner never briefed it.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn a_build_halfs_unentried_done_line_ends_no_closing_half_entry() {
    let (_dir, clone) = world("halves", "T3 closing-half files=a\n", POOL);
    let common = clone.join(".git");
    let dir = clone.join("specs/451-x");
    let trees = l7r_base::builder_pool::read(&common);
    let built = State::Built("carried, its landing owed".to_owned());
    let with = |log: &str| {
        put(&common.join(POOL_LOG), log);
        board(&clone, &common, &dir, &trees).unwrap().states
    };
    let brief = |tree: &str, kind: &str| {
        format!("{{\"event\":\"brief\",\"tree\":\"{tree}\",\"detail\":\"451 T3\",\"kind\":\"{kind}\"}}\n")
    };
    let done = |tree: &str, commit: &str| {
        format!("{{\"event\":\"done\",\"tree\":\"{tree}\",\"detail\":\"451 T3\",\"commit\":\"{commit}\",\"handed_in\":true}}\n")
    };
    let half = format!("{}{}", brief("b1", "build-half"), done("b1", "aaaa"));
    // the build half's done line ends no closing-half entry: the closing half is READY, its handout built on that commit
    assert_eq!(with(&half), vec![State::Ready]);
    // the closing half's own done line, unentried too, ends it
    let closing = format!(
        "{half}{}{}",
        brief("b2", "closing-half"),
        done("b2", "bbbb")
    );
    assert_eq!(with(&closing), vec![built.clone()]);
    // a done line whose tree was briefed as no build half (a fix, or no brief read) counts as before
    let fix = format!("{}{}", brief("b1", "fix"), done("b1", "cccc"));
    assert_eq!(with(&fix), vec![built.clone()]);
    // a queue holding the build half too: the build half's done line ends it, as before
    put(
        &dir.join("queue.txt"),
        "T3 build-half files=a\nT3 closing-half files=a\n",
    );
    assert_eq!(with(&half), vec![built.clone(), State::Ready]);
    // two build-half runs (a builder at its cap and its successor) end the one build-half entry, never the closing half
    let again = format!("{}{}", brief("b2", "build-half"), done("b2", "dddd"));
    assert_eq!(with(&format!("{half}{again}")), vec![built, State::Ready]);
}
