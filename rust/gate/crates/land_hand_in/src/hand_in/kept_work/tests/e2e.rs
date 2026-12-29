// The work kept through an index of git's own, which the hand-in goes on with.

use std::cell::Cell;
use std::process::Command;
use std::rc::Rc;

use karo_gate_core::ci::fixtures::{git, put};

use super::super::super::tests::{at_head, commit, handed_out, on_git, pool};
use super::super::super::{none as clear, run};

// The work is read and written to git's store once, as it is kept, and an edit made after that is still in the commit. Would catch a
// hand-in that stages the whole work again for its scratch commit, and one that takes the kept index for what the tree holds now.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.hand_in_work_kept.
#[test]
fn the_work_is_staged_once_and_an_edit_made_since_goes_in_with_it() {
    on_git();
    for edited in [false, true] {
        let (_dir, root, tree) = pool("hand-in-staged-once");
        at_head(&tree);
        put(&tree, "rust/new.rs", "fn one() {}\n");
        let (adds, commits, own) = (Rc::new(Cell::new(0)), Cell::new(0), Rc::new(Cell::new(0)));
        let (added, again, at) = (Rc::clone(&adds), Rc::clone(&own), tree.clone());
        let seen = move |cmd: &Command, _: &str| {
            let has = |w: &str| cmd.get_args().any(|x| x == w);
            if has("add") && has("rust/new.rs") {
                added.set(added.get() + 1);
            }
            if has("commit-tree") && has("-F") {
                again.set(again.get() + 1);
            }
            // the first is the kept work's: the edit comes once its index is written
            if has("commit-tree") && commits.replace(1) == 0 && edited {
                put(&at, "rust/new.rs", "fn edited_since() {}\n");
            }
            None
        };
        karo_os::spawn::answering(Some(Rc::new(seen)));
        let args = ["T01".to_owned(), "9001".to_owned()];
        let said = run(&args, &tree, ("9001 T01: the work", "", ""), &clear);
        karo_os::spawn::answering(None);
        assert_eq!(said.code, 0, "{}", said.stderr);
        assert_eq!(adds.get(), 1 + usize::from(edited));
        // the scratch commit is the one the work was kept in
        assert_eq!(own.get(), 0);
        let text = git(&root, &["show", "refs/heads/staging:rust/new.rs"]);
        assert_eq!(text.contains("edited_since"), edited);
    }
}

// An edit made while the hand-in runs, to a file `staging` brings, stops the checkout; the tree is put back as the work was kept, and the
// edit is a commit on that. Would catch a way back that drops it.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.hand_in_work_kept.
#[test]
fn an_edit_made_since_that_stops_the_checkout_is_kept_as_a_commit() {
    on_git();
    let (_dir, root, tree) = pool("hand-in-late-edit");
    commit(&root, "held", &[("rust/both.rs", "fn both() {}\n")]);
    handed_out(&root, &tree);
    commit(&root, "staging's", &[("rust/both.rs", "fn theirs() {}\n")]);
    at_head(&tree);
    put(&tree, "rust/new.rs", "fn one() {}\n");
    let (commits, at) = (Cell::new(0), tree.clone());
    let seen = move |cmd: &Command, _: &str| {
        if cmd.get_args().any(|x| x == "commit-tree") && commits.replace(1) == 0 {
            put(&at, "rust/both.rs", "fn mine() {}\n");
        }
        None
    };
    karo_os::spawn::answering(Some(Rc::new(seen)));
    let args = ["T01".to_owned(), "9001".to_owned()];
    let said = run(&args, &tree, ("9001 T01: the work", "", ""), &clear);
    karo_os::spawn::answering(None);
    assert_eq!(said.code, 2, "{}", said.stdout);
    let kept = "refs/karo/hand-in-work/9001-T01";
    let line = format!("on its old base, and an edit made while this ran stands in {kept}");
    assert!(said.stderr.contains(&line), "{}", said.stderr);
    let held = |path: &str| git(&root, &["show", &format!("{kept}:{path}")]);
    assert_eq!(held("rust/both.rs"), "fn mine() {}");
    assert_eq!(held("rust/new.rs"), "fn one() {}");
    assert_eq!(git(&tree, &["status", "--porcelain"]), "?? rust/new.rs");
}

// Without the index the work was staged in, the scratch commit is made of the tree itself. Would catch a commit taken with an index that
// does not hold it, which leaves every file of the work looking changed.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.hand_in_work_kept.
#[test]
fn work_whose_index_is_gone_is_staged_and_committed_again() {
    on_git();
    let (_dir, root, tree) = pool("hand-in-index-gone");
    at_head(&tree);
    put(&tree, "rust/new.rs", "fn one() {}\n");
    let index = git(&tree, &["rev-parse", "--absolute-git-dir"]) + "/karo-hand-in-staged-index";
    let (made, commits) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let told = Rc::clone(&commits);
    let gone = Rc::clone(&made);
    let seen = move |cmd: &Command, _: &str| {
        let has = |w: &str| cmd.get_args().any(|x| x == w);
        // the kept commit is of a message in words, the tree's own of one in a file
        if has("commit-tree") && has("-F") {
            told.set(told.get() + 1);
        }
        if has("commit-tree") && gone.replace(1) == 0 {
            std::fs::remove_file(&index).unwrap();
        }
        None
    };
    karo_os::spawn::answering(Some(Rc::new(seen)));
    let args = ["T01".to_owned(), "9001".to_owned()];
    let said = run(&args, &tree, ("9001 T01: the work", "", ""), &clear);
    karo_os::spawn::answering(None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(commits.get(), 1);
    let text = git(&root, &["show", "refs/heads/staging:rust/new.rs"]);
    assert_eq!(text, "fn one() {}");
}
