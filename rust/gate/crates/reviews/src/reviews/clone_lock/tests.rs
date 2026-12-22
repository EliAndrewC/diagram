use super::{held, path, NAME};
use crate::reviews::tests::{bare, dir};

#[test]
fn the_lock_is_the_tree_s_own_and_names_its_holder_to_a_writer_that_waits_past_its_bound() {
    let d = bare("clone-lock");
    let lock = path(&d).unwrap();
    assert!(lock.ends_with(format!(".git/{NAME}")), "{}", lock.display());
    let first = held(&d, "make file-staged", 0.0).unwrap();
    let why = held(&d, "ledger-owed", 0.0).unwrap_err();
    let named = why.contains("is held past 0 s by make file-staged (pid ");
    assert!(named, "{why}");
    // a linked worktree's lock is its own, another file than the clone's (491 T44: until then `git rev-parse --absolute-git-dir`)
    let wt = crate::reviews::tests::linked_files(&d);
    assert_eq!(
        path(&wt).unwrap(),
        d.join(".git/worktrees/linked").join(NAME)
    );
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
    std::fs::create_dir_all(d.join(".git").join(NAME)).unwrap();
    let why = held(&d, "x", 0.0).unwrap_err();
    assert!(why.contains(NAME), "{why}");
}

// 477 T228, RED FIRST: a child another thread forked before its exec holds a copy of the lock's descriptor a moment, and a lock let
// go by the close alone stayed held through it (f79d35b7cd's "lock held past 0 s", passing on rerun). Dropped, the lock is free
// whoever still holds a copy: the child here holds one for its whole life.
#[test]
fn a_dropped_lock_is_free_while_a_child_still_holds_a_copy_of_its_descriptor() {
    let d = bare("clone-lock-copy");
    let first = held(&d, "make file-staged", 0.0).unwrap();
    let mut child = std::process::Command::new("sleep")
        .arg("30")
        .stdin(first.0.try_clone().unwrap())
        .spawn()
        .unwrap();
    drop(first);
    let again = held(&d, "ledger-owed", 0.0);
    let _ = child.kill();
    let _ = child.wait();
    let said = format!("{again:?}");
    assert!(said.starts_with("Ok(Held("), "{said}");
}
