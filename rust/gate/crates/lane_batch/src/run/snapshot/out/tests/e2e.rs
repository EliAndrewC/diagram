// THE ONE PICK TEST KEPT END TO END (491 T20): [`same`] reads each commit's author, author time and subject from git - git's own
// work, which no value stands in for; whether two readings are one commit is [`super::super::same_by`]'s, tested beside it on
// values.

use l7r_gate_core::ci::fixtures::{git, put, repo};

use super::super::same;

// In a repository: a commit picked onto another parent is read as the commit picked; another commit is not.
#[test]
fn git_reads_a_pick_as_its_commit() {
    let dir = repo("lane-out-same");
    let at = dir.path();
    let head = || git(at, &["rev-parse", "HEAD"]);
    let made = |file: &str, subject: &str| {
        put(at, file, "x\n");
        git(at, &["add", "-A"]);
        git(at, &["commit", "-qm", subject]);
        head()
    };
    let base = made("base.txt", "base");
    let one = made("a.txt", "one");
    let two = made("b.txt", "two");
    // `two` picked onto `base`, past `one`: another commit, read as `two`
    git(at, &["checkout", "-q", "--detach", &base]);
    git(at, &["cherry-pick", &two]);
    let copy = head();
    assert_ne!(copy, two);
    assert!(same(at, &copy, &two));
    assert!(!same(at, &one, &two));
}
