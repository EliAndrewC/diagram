// The kept history: what a branch gained is put in front, and a branch that no longer holds what was kept is read whole again.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};

use super::{of, rows};
use crate::testkit::held_repo;

const STAGING: &str = "refs/heads/staging";

fn subjects(root: &Path, rev: &str) -> Vec<String> {
    let text = of(root, rev).unwrap();
    rows(&text).map(|r| r.subject.to_owned()).collect()
}

fn commit(root: &Path, subject: &str) {
    put(root, "docs/a.md", subject);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", subject]);
}

#[test]
fn a_shared_branch_s_history_is_kept_and_grown_by_what_it_gains() {
    let dir = held_repo("history");
    let root = dir.join("repo");
    git(&root, &["update-ref", STAGING, "HEAD"]);
    assert_eq!(subjects(&root, STAGING), ["base"]);
    let file = root.join(".git/karo-cache/history-refs-heads-staging.tsv");
    // the kept file answers where nothing moved: a mark written into it is read back
    let kept = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, kept.replace("\tbase", "\tkept")).unwrap();
    assert_eq!(subjects(&root, STAGING), ["kept"]);
    // and only what the branch gained is asked of git, the newest first
    commit(&root, "one");
    commit(&root, "two\tof two");
    git(&root, &["update-ref", STAGING, "HEAD"]);
    assert_eq!(subjects(&root, STAGING), ["two\tof two", "one", "kept"]);
    // a branch moved back holds none of what it lost
    git(&root, &["update-ref", STAGING, "HEAD~1"]);
    assert_eq!(subjects(&root, STAGING), ["one", "base"]);
    // a torn file is read whole again
    std::fs::write(&file, "half").unwrap();
    assert_eq!(subjects(&root, STAGING), ["one", "base"]);
    // the coordinator's HEAD, here the repository's one tree, has a file of its own
    assert_eq!(subjects(&root, "HEAD"), ["two\tof two", "one", "base"]);
}

#[test]
fn no_other_revision_is_kept_nor_one_that_does_not_stand() {
    let dir = held_repo("history-none");
    let root = dir.join("repo");
    assert!(of(&root, "HEAD~0").is_none());
    assert!(of(&root, STAGING).is_none());
    assert!(of(Path::new("/no/such/clone"), STAGING).is_none());
}

#[test]
fn a_row_is_a_sha_two_times_and_a_subject() {
    let text = "aa\t5\t7\ts\tt\nbb\t5\tnever\ts\ncc\t5\n";
    let read: Vec<_> = rows(text)
        .map(|r| (r.sha, r.at, r.committed, r.subject))
        .collect();
    assert_eq!(read, [("aa", "5", 7, "s\tt")]);
}

// The copy of a commit that the lane's end carried is found in the kept history as in git's own log.
#[test]
fn a_carried_copy_is_found_in_the_kept_history_and_in_git_s() {
    let dir = held_repo("history-copies");
    let root = dir.join("repo");
    let (one, two) = ("a".repeat(40), "b".repeat(40));
    let mark = crate::carried::mark(&one);
    commit(&root, &format!("lane-end: batch 1 {mark}"));
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let copy = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    for rev in [STAGING, "HEAD~0"] {
        let copies = crate::carried::copies(&root, rev, &[one.clone(), two.clone()]);
        let found: Vec<_> = copies.into_iter().collect();
        assert_eq!(found, [(one.clone(), copy.clone())], "{rev}");
    }
}
