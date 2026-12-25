// What a builder leaves in `.scratch/` of its tree must not reach `staging`. The hand-in sets a tree's untracked scratch, `.scratch/`
// and a root `*.out`, aside for its run, commits the work without it, says so in one line and puts it back.

use std::path::{Path, PathBuf};

use super::{done, handed, landed, nothing_done, pool};
use l7r_gate_core::ci::fixtures::{git, put};

// The tree's own aside directory.
fn aside(tree: &Path) -> PathBuf {
    PathBuf::from(git(tree, &["rev-parse", "--absolute-git-dir"])).join("l7r-scratch-aside")
}

// Asserts BUILDER_SCRATCH_NOT_COMMITTED.scratch_set_aside.
#[test]
fn a_builder_s_scratch_is_left_out_of_the_hand_in_said_and_put_back() {
    let (_dir, root, tree) = pool("hand-in-scratch");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    put(&tree, ".scratch/497-t13-done.log", "a log\n");
    put(&tree, ".scratch/deep/497-t13-branch.json", "{}\n");
    put(&tree, "main-r278-done.out", "");
    let said = handed(&tree, "clone", &super::clear);
    landed(&said);
    assert_eq!(done(&root).1, "rust/held.rs", "{}", said.stdout);
    let line = "hand-in: left out of the hand-in: 3 file(s) of a builder's scratch (.scratch/, a root *.out) - never committed, put back in the tree (497 T13)\n";
    assert!(said.stdout.starts_with(line), "{}", said.stdout);
    let back = |rel: &str| std::fs::read_to_string(tree.join(rel)).unwrap();
    assert_eq!(back(".scratch/497-t13-done.log"), "a log\n");
    assert_eq!(back(".scratch/deep/497-t13-branch.json"), "{}\n");
    assert_eq!(back("main-r278-done.out"), "");
    assert!(!aside(&tree).exists());
}

// Asserts BUILDER_SCRATCH_NOT_COMMITTED.scratch_set_aside.
#[test]
fn a_tree_with_no_scratch_says_nothing_of_it_and_an_out_file_below_the_root_is_work() {
    let (_dir, root, tree) = pool("hand-in-scratch-none");
    put(&tree, "rust/held.out", "kept\n");
    let said = handed(&tree, "clone", &super::clear);
    landed(&said);
    assert_eq!(done(&root).1, "rust/held.out");
    assert!(!said.stdout.contains("left out"), "{}", said.stdout);
}

// Asserts BUILDER_SCRATCH_NOT_COMMITTED.scratch_set_aside.
#[test]
fn scratch_a_killed_run_left_aside_is_put_back_by_the_next_run() {
    let (_dir, root, tree) = pool("hand-in-scratch-killed");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    put(&aside(&tree), ".scratch/497-t13-left.log", "left\n");
    let said = handed(&tree, "clone", &super::clear);
    landed(&said);
    assert_eq!(done(&root).1, "rust/held.rs");
    has_back(&tree, ".scratch/497-t13-left.log", "left\n");
    assert!(!aside(&tree).exists());
}

fn has_back(tree: &Path, rel: &str, text: &str) {
    assert_eq!(std::fs::read_to_string(tree.join(rel)).unwrap(), text);
}

// Asserts BUILDER_SCRATCH_NOT_COMMITTED.scratch_set_aside.
#[test]
fn scratch_that_cannot_be_set_aside_refuses_with_nothing_done_and_stays_in_the_tree() {
    let (_dir, root, tree) = pool("hand-in-scratch-refused");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    put(&tree, ".scratch/497-t13-done.log", "a log\n");
    // a file where the aside directory goes: no move into it can be made
    std::fs::write(aside(&tree), "in the way").unwrap();
    let said = handed(&tree, "clone", &super::clear);
    nothing_done(&root, &said, 2, "hand-in: refused - nothing done: ");
    has_back(&tree, ".scratch/497-t13-done.log", "a log\n");
}
