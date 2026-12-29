// What a hold-out reads from a real repository. [`same`] reads each commit's author, author time and subject from git, which no
// value given by a test can stand in for; whether two such readings are one commit is [`super::super::same_by`]'s, tested on
// values. What a held change made is read from git's own diffs.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put, repo};

use serde_json::json;

use super::super::super::red::candidate::reform;
use super::super::{hold_again, hold_out, ref_of, same};
use crate::run::bare::{lane_at, ID};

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

// A held change's new paths are read from its own diff. A file added into a directory it made, or an edit to a path it added, rests
// on it. A file of a directory that stood before does not, and nothing rests on a hold that added nothing.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.built_on_leaves_too.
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
    // only the paths that rest on what the held change made are listed, not those beside them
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

// The batch's own revert `r` of the change `a` was made on the held change, so its pick stops and the change is reverted again by
// itself. The batch's fix-up, on the held change's line too, is read as the fix-up. A candidate formed again holds the same change
// out again. Where a commit stands on `a`, the revert cannot be made again: the hold-out ends in an error with the tree left clean,
// since the ejected code would come back.
#[test]
fn a_hold_out_makes_the_batch_s_revert_again_and_stops_where_it_cannot() {
    let dir = repo("lane-out-revert");
    let at = dir.path();
    let common = at.join(".git");
    let wrote = |files: &[(&str, &str)], subject: &str| {
        for (file, text) in files {
            put(at, file, text);
        }
        git(at, &["add", "-A"]);
        git(at, &["commit", "-qm", subject]);
        git(at, &["rev-parse", "HEAD"])
    };
    let main = wrote(&[("f.txt", "1\n"), ("g.txt", "one\n")], "main");
    git(at, &["update-ref", "refs/remotes/origin/main", &main]);
    let l = lane_at(&common, &|| 1000.0);
    let name = ref_of(ID);
    let a = wrote(&[("f.txt", "2\n")], "the change ejected");
    let held = wrote(&[("f.txt", "3\n"), ("g.txt", "two\n")], "the change held");
    let r = wrote(&[("f.txt", "1\n")], "its revert");
    let fix = wrote(&[("g.txt", "three\n")], "the fix-up");
    git(at, &["update-ref", &name, &fix]);
    let line = json!({"batch": ID, "branch": name, "reverted": a, "to": r});
    l.append("revert", &line).unwrap();
    let made = hold_out(&l, ID, at, &[held.clone()], Some(&fix)).unwrap();
    assert!(made.built_on.is_empty(), "{made:?}");
    let text = |file: &str| git(at, &["show", &format!("{name}:{file}")]);
    assert_eq!(text("f.txt"), "1");
    assert_ne!(text("g.txt"), "two");
    let dropped = hold_again(&l, ID, at, Some(&fix));
    assert!(dropped.is_ok(), "{dropped:?}");
    assert_eq!(text("f.txt"), "1");
    // a commit on `a`'s line, before the held change
    git(at, &["checkout", "-q", "--detach", &a]);
    let on_it = wrote(&[("f.txt", "4\n")], "a change on it");
    let held = wrote(&[("f.txt", "5\n")], "the change held");
    let r = wrote(&[("f.txt", "1\n")], "its revert");
    git(at, &["update-ref", &name, &r]);
    let line = json!({"batch": ID, "branch": name, "reverted": a, "to": r});
    l.append("revert", &line).unwrap();
    let why = hold_out(&l, ID, at, &[held], None).unwrap_err();
    assert!(
        why.contains("cannot be made again past its held changes"),
        "{why}"
    );
    assert_eq!(git(at, &["status", "--porcelain"]), "");
    // nor is it at a candidate formed again there: the same error, the tree as clean
    assert!(reform(&l, ID, at, &on_it).is_err());
    assert_eq!(git(at, &["status", "--porcelain"]), "");
}
