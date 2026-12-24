// The answer for each commit against the real git's own `merge-base --is-ancestor`: what git says of an abbreviation, a tree and a name
// that is no object is the question, so nothing written by hand stands in for it.

use std::path::Path;
use std::process::Command;

use super::{commit, git, MAIN};
use crate::lane_wake::ancestry::contained;
use l7r_base::tempdir::TempDir;

fn is_ancestor(repo: &Path, c: &str) -> bool {
    l7r_base::spawn::output(Command::new("git").arg("-C").arg(repo).args([
        "merge-base",
        "--is-ancestor",
        c,
        MAIN,
    ]))
    .unwrap()
    .status
    .success()
}

// Each commit's answer is `merge-base --is-ancestor`'s: main's own tip and its ancestors (one by its abbreviation) held; one past
// main, one on a side branch, a missing object, a tree and a name that is no object not.
#[test]
fn each_commit_is_held_exactly_where_merge_base_says_it_is_an_ancestor() {
    let t = TempDir::new("ancestry-held");
    let made = Command::new("git")
        .args(["init", "-q"])
        .arg(t.path())
        .output();
    assert!(made.unwrap().status.success());
    let a = commit(t.path(), "a");
    let b = commit(t.path(), "b");
    git(t.path(), &["update-ref", MAIN, &b]);
    let past = commit(t.path(), "past");
    git(t.path(), &["checkout", "-q", "-b", "side", &a]);
    let side = commit(t.path(), "side");
    let tree = git(t.path(), &["rev-parse", "HEAD^{tree}"]);
    let missing = "0123456789012345678901234567890123456789";
    let short = &a[..10];
    let asked = [
        a.as_str(),
        short,
        &b,
        &past,
        &side,
        missing,
        &tree,
        "nonsense",
    ];
    let held = contained(t.path(), asked, MAIN);
    for c in asked {
        assert_eq!(held.contains(c), is_ancestor(t.path(), c), "{c}");
    }
    assert_eq!(held.len(), 3);
}
