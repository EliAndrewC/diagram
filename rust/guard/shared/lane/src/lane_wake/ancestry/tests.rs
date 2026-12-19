// Which commits `origin/main` holds, asked at once (477 T249): the answer `merge-base --is-ancestor` gives each, a missing or
// non-commit object and a missing main holding none.

use std::path::Path;
use std::process::Command;

use super::contained;
use l7r_base::tempdir::TempDir;

const MAIN: &str = "refs/remotes/origin/main";

fn git(repo: &Path, args: &[&str]) -> String {
    let out = l7r_base::spawn::output(
        Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn commit(repo: &Path, subject: &str) -> String {
    git(repo, &["commit", "-q", "--allow-empty", "-m", subject]);
    git(repo, &["rev-parse", "HEAD"])
}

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
    git(t.path(), &["init", "-q"]);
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

// Nothing asked spawns nothing; a repository with no main, or none at all, holds nothing.
#[test]
fn nothing_asked_no_main_or_no_repository_holds_nothing() {
    let t = TempDir::new("ancestry-none");
    let before = l7r_base::spawn::SPAWNED.with(std::cell::Cell::get);
    assert!(contained(t.path(), [], MAIN).is_empty());
    assert_eq!(l7r_base::spawn::SPAWNED.with(std::cell::Cell::get), before);
    assert!(contained(&t.path().join("gone"), ["HEAD"], MAIN).is_empty());
    git(t.path(), &["init", "-q"]);
    let a = commit(t.path(), "a");
    assert!(contained(t.path(), [a.as_str()], MAIN).is_empty());
    assert!(contained(t.path(), ["nonsense"], MAIN).is_empty());
}
