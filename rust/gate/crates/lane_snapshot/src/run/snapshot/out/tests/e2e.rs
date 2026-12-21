// THE PICK TEST KEPT END TO END (491 T20): [`same`] reads each commit's author, author time and subject from git - git's own
// work, which no value stands in for; whether two readings are one commit is [`super::super::same_by`]'s, tested beside it on
// values. Beside it repair r674's reading of what a held change made, from git's own diffs.

use std::path::Path;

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

// Repair r674 (lane-628): a held change's new paths, read from its own diff - a file added into the directory it made, or an edit to a
// path it added, rests on it; a file of a directory that stood before does not, and nothing rests on a hold that added nothing.
#[test]
fn a_commit_touching_what_a_held_change_made_rests_on_it() {
    use super::super::rests::{made_by, rests_on, under};
    let repo_dir = repo("lane-out-rests");
    let dir = repo_dir.path();
    made(dir, "old/a.txt", "base");
    let split = made(dir, "new/deep/Cargo.toml", "the split");
    let added_in = made(dir, "new/deep/src/tests.rs", "a file in the split's crate");
    let edit = made(
        dir,
        "new/deep/Cargo.toml",
        "an edit to the split's manifest",
    );
    let beside = made(dir, "old/b.txt", "a file beside");
    let footprint = made_by(dir, &[split]);
    assert!(rests_on(dir, &added_in, &footprint));
    assert!(rests_on(dir, &edit, &footprint));
    assert!(!rests_on(dir, &beside, &footprint));
    // 499 T59: the paths of a commit's change on what the held change made, those beside it left
    put(dir, "new/deep/src/fix.rs", "fix\n");
    let fix = made(dir, "old/c.txt", "a fix-up in the split and beside it");
    assert_eq!(under(dir, &fix, &footprint), ["new/deep/src/fix.rs"]);
    assert!(under(dir, &fix, &made_by(dir, &[])).is_empty());
    let none = made_by(dir, &[]);
    assert!(!rests_on(dir, &added_in, &none));
}

// A commit of `file`, written `subject`, in the repository at `at`: its sha.
fn made(at: &Path, file: &str, subject: &str) -> String {
    put(at, file, &format!("{subject}\n"));
    git(at, &["add", "-A"]);
    git(at, &["commit", "-qm", subject]);
    git(at, &["rev-parse", "HEAD"])
}
