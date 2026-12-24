use super::super::{commit, git, init, put, scratch};
use super::Kept;

// Three files whose paths end an index entry in different counts of zero bytes, one of them in a directory of its own.
fn three() -> Kept {
    Kept::of("kept-three", |dir| {
        init(dir);
        put(dir, "a", "one\n");
        put(dir, "bb.txt", "two\n");
        commit(dir, "deep/er/ccc.txt", "three\n");
    })
}

#[test]
fn a_copy_is_the_repository_git_made() {
    let kept = three();
    let dir = scratch("kept-copy");
    let at = dir.join("made/here");
    kept.write(&at);
    // these two never read a file whose times moved, so they list each one the index holds the wrong times of
    assert_eq!(git(&at, &["diff-files"]), "");
    assert_eq!(git(&at, &["diff-index", "HEAD"]), "");
    assert_eq!(git(&at, &["ls-files"]), "a\nbb.txt\ndeep/er/ccc.txt");
    git(&at, &["fsck", "--strict"]);
    assert!(at.join(".git/hooks").is_dir());
    assert_eq!(std::fs::read_dir(at.join(".git/hooks")).unwrap().count(), 0);
}

#[test]
fn a_change_in_one_copy_is_seen_there_and_in_no_other() {
    let kept = three();
    let (one, two) = (scratch("kept-one"), scratch("kept-two"));
    kept.write(&one);
    kept.write(&two);
    put(&one, "a", "changed\n");
    assert_eq!(git(&one, &["status", "--porcelain"]), "M a");
    commit(&one, "d", "four\n");
    assert_eq!(git(&one, &["rev-list", "--count", "HEAD"]), "2");
    assert_eq!(git(&two, &["status", "--porcelain"]), "");
    assert_eq!(git(&two, &["rev-list", "--count", "HEAD"]), "1");
}

#[test]
fn a_test_whose_git_is_answered_from_values_keeps_a_real_repository() {
    let nothing = |_: &std::process::Command, _: &str| {
        Some(std::process::Output {
            status: std::process::ExitStatus::default(),
            stdout: Vec::new(),
            stderr: Vec::new(),
        })
    };
    let before = crate::spawn::answering(Some(std::rc::Rc::new(nothing)));
    let kept = three();
    crate::spawn::answering(before);
    let dir = scratch("kept-answered");
    kept.write(&dir);
    assert_eq!(git(&dir, &["rev-list", "--count", "HEAD"]), "1");
}
