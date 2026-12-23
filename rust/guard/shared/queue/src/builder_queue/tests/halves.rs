// A build half run with no queue line (the run list's `Unlisted` work) hands in with a done line naming no entry. That line must not end
// the closing half's queue entry, though that entry is the first the queue holds for the task.

use super::*;
use l7r_base::names::POOL_LOG;

// Were it ended, the closing half would read `built`, never be READY, and never be briefed.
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
    // a done line whose tree was briefed as no build half (a fix, or no brief read) ends the entry
    let fix = format!("{}{}", brief("b1", "fix"), done("b1", "cccc"));
    assert_eq!(with(&fix), vec![built.clone()]);
    // a queue holding the build half too: the build half's done line ends it
    put(
        &dir.join("queue.txt"),
        "T3 build-half files=a\nT3 closing-half files=a\n",
    );
    assert_eq!(with(&half), vec![built.clone(), State::Ready]);
    // two build-half runs (a builder at its cap and its successor) end the one build-half entry, never the closing half
    let again = format!("{}{}", brief("b2", "build-half"), done("b2", "dddd"));
    assert_eq!(with(&format!("{half}{again}")), vec![built, State::Ready]);
}
