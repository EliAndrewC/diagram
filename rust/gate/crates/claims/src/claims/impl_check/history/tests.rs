use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use super::commits;
use crate::claims::tests::fixture;
use karo_gate_core::ci::fixtures::{commit_all, put};

fn subjects(root: &Path) -> Vec<String> {
    let mut all: Vec<String> = commits(root).iter().map(|(_, s)| s.clone()).collect();
    all.sort();
    all
}

fn git(root: &Path, args: &[&str]) {
    let mut git = std::process::Command::new("git");
    let done = karo_os::spawn::output(git.arg("-C").arg(root).args(args)).unwrap();
    assert!(done.status.success(), "{args:?}");
}

// Catches a history walked again for each feature, or whole again for a second commit, and a commit the second does not hold kept from
// the first.
#[test]
fn a_history_is_walked_once_and_another_commits_told_from_it() {
    let root = fixture("impl-check-history");
    put(&root, "a.md", "a");
    commit_all(&root, "500: on both");
    git(&root, &["branch", "both"]);
    put(&root, "b.md", "b");
    commit_all(&root, "500: on one alone");

    let asked = Rc::new(RefCell::new(Vec::new()));
    let before = karo_os::spawn::answering(None);
    let (seen, held) = (Rc::clone(&asked), before.clone());
    karo_os::spawn::answering(Some(Rc::new(move |cmd, input| {
        let words: Vec<_> = cmd.get_args().map(|a| a.to_string_lossy()).collect();
        if words[2] == "log" {
            seen.borrow_mut().push(words.last().unwrap().len() > 4);
        }
        held.as_ref().and_then(|h| h(cmd, input))
    })));
    let one = subjects(&root);
    assert_eq!(subjects(&root), one);
    git(&root, &["checkout", "-q", "both"]);
    put(&root, "c.md", "c");
    commit_all(&root, "500: on the other alone");
    let other = subjects(&root);
    karo_os::spawn::answering(before);

    // the whole history once, then the two ranges between the commits
    assert_eq!(*asked.borrow(), [false, true, true]);
    let has = |all: &[String], s: &str| all.iter().any(|a| a == s);
    assert!(has(&one, "500: on both") && has(&one, "500: on one alone"));
    assert!(has(&other, "500: on both") && has(&other, "500: on the other alone"));
    assert!(!has(&other, "500: on one alone"));

    // another repository does not hold the commit last read, and is walked whole
    let next = fixture("impl-check-history-next");
    put(&next, "d.md", "d");
    commit_all(&next, "501: elsewhere");
    let there = subjects(&next);
    assert!(has(&there, "501: elsewhere") && !has(&there, "500: on both"));
}

// Catches one repository's commits answered for a directory with none.
#[test]
fn a_directory_with_no_repository_has_no_commit() {
    let root = fixture("impl-check-history-none");
    put(&root, "a.md", "a");
    commit_all(&root, "500: a");
    assert!(!commits(&root).is_empty());
    let none = std::env::temp_dir().join("impl-check-history-no-such-directory");
    assert!(commits(&none).is_empty());
}
