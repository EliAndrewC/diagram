// A hold-out's reading of a commit as another's pick ([`same`]) on its own: a hold-out reads the batch's fix-up and its reverts by it.

use l7r_gate_core::ci::fixtures::{git, put, repo};

use super::same;

// A commit of `rel` on `dir`'s HEAD with the subject `subject`, its sha.
fn made(dir: &std::path::Path, rel: &str, subject: &str) -> String {
    put(dir, rel, subject);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", subject]);
    git(dir, &["rev-parse", "HEAD"])
}

#[test]
fn a_pick_is_its_commit_and_another_commit_is_not() {
    let dir = repo("lane-out-same");
    let base = git(&dir, &["rev-parse", "HEAD"]);
    let one = made(&dir, "a.txt", "one");
    let two = made(&dir, "b.txt", "two");
    // the copy on another parent: a pick onto `one`'s own parent fast-forwards to it
    git(&dir, &["checkout", "-q", "--detach", &base]);
    made(&dir, "c.txt", "three");
    git(&dir, &["cherry-pick", &one]);
    let copy = git(&dir, &["rev-parse", "HEAD"]);
    assert_ne!(copy, one);
    assert!(same(&dir, &one, &one));
    assert!(same(&dir, &copy, &one));
    assert!(!same(&dir, &two, &one));
}

// 497 T62: lane-621 landed nothing, yet its line said it landed past its held changes.
#[test]
fn the_held_changes_line_says_whether_the_batch_landed() {
    let of = |landed| super::said(("lane-1", landed), &[], &["a row".to_owned()], "", "at");
    assert!(of(true).contains("batch lane-1 landed with "));
    assert!(of(false).contains("batch lane-1 ended, nothing landed, with "));
}
