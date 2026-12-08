use super::{held, path, NAME};
use crate::reviews::tests::{dir, sh};

#[test]
fn the_lock_is_the_tree_s_own_and_names_its_holder_to_a_writer_that_waits_past_its_bound() {
    let d = dir("clone-lock");
    sh(&d, "git init -q .");
    let lock = path(&d).unwrap();
    assert!(lock.ends_with(format!(".git/{NAME}")), "{}", lock.display());
    let first = held(&d, "make file-staged", 0.0).unwrap();
    let why = held(&d, "ledger-owed", 0.0).unwrap_err();
    let named = why.contains("is held past 0 s by make file-staged (pid ");
    assert!(named, "{why}");
    drop(first);
    let again = held(&d, "ledger-owed", 0.0);
    assert!(again.is_ok(), "{again:?}");
}

#[test]
fn a_tree_in_no_repository_or_an_unopenable_lock_is_refused() {
    let d = dir("clone-lock-none");
    let why = held(&d.join("absent"), "x", 0.0).unwrap_err();
    assert!(why.contains("is in no repository"), "{why}");
    let why = held(&d, "x", 0.0).unwrap_err();
    assert!(why.contains("is in no repository"), "{why}");
    // the lock's place a directory: it cannot be opened
    sh(&d, "git init -q . && mkdir .git/l7r-clone-commit.lock");
    let why = held(&d, "x", 0.0).unwrap_err();
    assert!(why.contains(NAME), "{why}");
}
