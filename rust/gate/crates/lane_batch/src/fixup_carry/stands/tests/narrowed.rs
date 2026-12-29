// The one test of the narrowing that asks git, held in memory: [`narrowed`] reads a delta's files, their blobs and both sides' hunks from git, and
// writes the narrowed texts as blobs and one commit on the delta's parent, which no value given in a test can stand in for. Which
// hunks are held is decided by [`super::super::unheld`], tested in `stands/tests.rs` on hunks as given.

use std::path::Path;

use karo_gate_core::ci::fixtures::{commit, git, held_repo as repo};

use super::super::narrowed;
use super::lines;

// A repository with `f.txt` at `base` and `g.txt`, `staging` writing `tip` over it, and a fix-up on the base writing `fix`, adding
// `new.txt` and deleting `g.txt`: the repository, staging's tip and the fix-up.
fn world(
    tag: &str,
    base: &str,
    tip: &str,
    fix: &str,
) -> (karo_os::tempdir::TempDir, String, String) {
    let dir = repo(tag);
    let p: &Path = dir.path();
    commit(p, "g.txt", "g\n");
    commit(p, "f.txt", base);
    let at = git(p, &["rev-parse", "HEAD"]);
    commit(p, "f.txt", tip);
    let tip = git(p, &["rev-parse", "HEAD"]);
    git(p, &["checkout", "-q", "--detach", &at]);
    std::fs::write(p.join("f.txt"), fix).unwrap();
    std::fs::write(p.join("new.txt"), "n\n").unwrap();
    std::fs::remove_file(p.join("g.txt")).unwrap();
    git(p, &["add", "-A"]);
    git(p, &["commit", "-qm", "the fix-up"]);
    let fix = git(p, &["rev-parse", "HEAD"]);
    (dir, tip, fix)
}

#[test]
fn a_delta_is_narrowed_by_its_held_hunks_into_a_commit_on_its_parent() {
    let base = lines(1, 10);
    let fix = base.replace("5\n", "5\nheld\n").replace("9\n", "9\nmine\n");
    let tip = base.replace("4\n", "4\nheld\n");
    let (dir, tip, delta) = world("lane-carry-stands-narrow", &base, &tip, &fix);
    let p: &Path = dir.path();
    let (made, paths) = narrowed(p, &tip, &delta);
    assert_eq!(paths, ["f.txt"]);
    assert_eq!(
        git(p, &["rev-parse", &format!("{made}^")]),
        git(p, &["rev-parse", &format!("{delta}^")])
    );
    assert_eq!(
        git(p, &["show", &format!("{made}:f.txt")]) + "\n",
        base.replace("9\n", "9\nmine\n")
    );
    let names = git(p, &["diff", "--name-status", &format!("{made}^"), &made]);
    assert_eq!(names, "M\tf.txt\nD\tg.txt\nA\tnew.txt");
    // nothing held: the delta itself
    let (same, paths) = narrowed(p, &format!("{delta}^"), &delta);
    assert_eq!((same, paths.len()), (delta.clone(), 0));
    // a delta git cannot read: itself
    assert_eq!(
        narrowed(p, &tip, "nothing"),
        ("nothing".to_owned(), Vec::new())
    );
}
