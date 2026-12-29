// The rule of a carried commit, on values.

use std::collections::BTreeSet;
use std::path::Path;

use super::{held_by, keyed, matched};

fn set(of: &[&str]) -> BTreeSet<String> {
    of.iter().map(|s| (*s).to_owned()).collect()
}

// Catches a commit picked onto a rev under another sha read as not held there, one on a side branch alone read as held, one the object
// store lost given a place, and a commit asked by its sha and its prefix held or named under only one.
#[test]
fn a_commit_is_held_by_its_author_s_time_and_subject_under_each_name_asked() {
    let log =
        "aaaa1111\t100\ta file\nbbbb2222\t100\tonly on the side\nno key\ncccc3333\tnever\tx\n";
    let read = keyed(log);
    let two = [
        ("aaaa1111", 100, "a file"),
        ("bbbb2222", 100, "only on the side"),
    ];
    assert_eq!(read, two);
    // the rev holds the first by its pick, and a commit of the second's subject at another time
    let rev = set(&["100\ta file", "101\tonly on the side"]);
    let asked = ["aaaa", "aaaa1111", "bbbb2222", "dddd4444"].map(str::to_owned);
    let (held, subjects) = matched(&asked, &read, &rev);
    assert_eq!(held, set(&["aaaa", "aaaa1111"]));
    let named: Vec<(&str, &str)> = subjects.iter().map(|(k, v)| (&**k, &**v)).collect();
    let want = [("aaaa1111", "a file"), ("bbbb2222", "only on the side")];
    assert_eq!(named, want);
}

// Catches a question of no commits asked of git at all: the directory is none it could answer in.
#[test]
fn no_commits_are_held_by_none() {
    assert!(held_by(Path::new("/no/such/clone"), "origin/main", &[]).is_empty());
}

// The kept history of a shared branch gives the keys git's own log gives, those since a time alone.
#[test]
fn the_keys_of_a_kept_branch_are_those_git_logs() {
    let dir = crate::testkit::held_repo("held-keys");
    let root = dir.join("repo");
    let git = |args: &[&str]| karo_gate_core::ci::fixtures::git(&root, args);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let own = super::keys_since(&root, "HEAD~0", 0);
    assert_eq!(own.len(), 1);
    assert_eq!(super::keys_since(&root, "refs/heads/staging", 0), own);
    assert!(super::keys_since(&root, "refs/heads/staging", u64::MAX).is_empty());
}
