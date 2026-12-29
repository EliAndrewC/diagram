// What a builder leaves in `.scratch/` of its tree must not reach `staging`. The hand-in sets a tree's new scratch, `.scratch/`
// and a root `*.out`, aside for its run, commits the work without it, says so in one line and puts it back.

use std::path::{Path, PathBuf};

use super::{done, handed_at_head, landed, nothing_done, pool};
use karo_gate_core::ci::fixtures::{git, put};

// The tree's own aside directory.
fn aside(tree: &Path) -> PathBuf {
    PathBuf::from(git(tree, &["rev-parse", "--absolute-git-dir"])).join("karo-scratch-aside")
}

// Asserts BUILDER_SCRATCH_NOT_COMMITTED.scratch_set_aside.
#[test]
fn a_builder_s_scratch_is_left_out_of_the_hand_in_said_and_put_back() {
    let (_dir, root, tree) = pool("hand-in-scratch");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    put(&tree, ".scratch/497-t13-done.log", "a log\n");
    put(&tree, ".scratch/deep/497-t13-branch.json", "{}\n");
    put(&tree, "main-r278-done.out", "");
    let said = handed_at_head(&tree, &super::clear);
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
    let said = handed_at_head(&tree, &super::clear);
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
    let said = handed_at_head(&tree, &super::clear);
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
    put(&tree, ".scratch/497-t13-forced.log", "forced\n");
    git(&tree, &["add", "-f", ".scratch/497-t13-forced.log"]);
    // a file where the aside directory goes: no move into it can be made
    std::fs::write(aside(&tree), "in the way").unwrap();
    let said = handed_at_head(&tree, &super::clear);
    nothing_done(&root, &said, 2, "hand-in: refused - nothing done: ");
    has_back(&tree, ".scratch/497-t13-done.log", "a log\n");
    has_back(&tree, ".scratch/497-t13-forced.log", "forced\n");
    // the index too stands as the builder left it
    let staged = git(&tree, &["diff", "--cached", "--name-only"]);
    assert_eq!(staged, ".scratch/497-t13-forced.log");
}

// `git add -f` puts a file into the index past `.gitignore`: a set-aside that asks for untracked files alone misses it, and the
// hand-in commits it.
// Asserts BUILDER_SCRATCH_NOT_COMMITTED.scratch_set_aside.
#[test]
fn scratch_staged_by_force_is_left_out_and_comes_back_untracked() {
    let (_dir, root, tree) = pool("hand-in-scratch-forced");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    put(&tree, ".scratch/497-t13-done.log", "a log\n");
    put(&tree, ".scratch/497-t13-gone.log", "gone\n");
    put(&tree, "main-r278-done.out", "out\n");
    let forced = [
        ".scratch/497-t13-done.log",
        ".scratch/497-t13-gone.log",
        "main-r278-done.out",
    ];
    git(&tree, &[&["add", "-f", "--"][..], &forced].concat());
    // staged and then deleted: only the index holds it
    std::fs::remove_file(tree.join(forced[1])).unwrap();
    let said = handed_at_head(&tree, &super::clear);
    landed(&said);
    assert_eq!(done(&root).1, "rust/held.rs", "{}", said.stdout);
    let line = "hand-in: left out of the hand-in: 2 file(s) of a builder's scratch";
    assert!(said.stdout.starts_with(line), "{}", said.stdout);
    has_back(&tree, ".scratch/497-t13-done.log", "a log\n");
    has_back(&tree, "main-r278-done.out", "out\n");
    assert!(!tree.join(forced[1]).exists());
    let listed = ["ls-files", "--", ".scratch", "main-r278-done.out"];
    assert_eq!(git(&tree, &listed), "");
}

// `git add -N` names a file to the index with no content: neither a list of the untracked files nor a diff of the index shows it, and
// `git add -A` then stages it. Git's own, since the one in memory has no `-N`.
// Asserts BUILDER_SCRATCH_NOT_COMMITTED.scratch_set_aside.
#[test]
fn scratch_named_to_the_index_alone_is_set_aside_too() {
    super::world::on_git();
    let (_dir, _root, tree) = pool("hand-in-scratch-named");
    put(&tree, ".scratch/497-t13-meant.log", "meant\n");
    git(&tree, &["add", "-f", "-N", ".scratch/497-t13-meant.log"]);
    let aside = super::super::scratch::set_aside(&tree).unwrap();
    assert!(!tree.join(".scratch/497-t13-meant.log").exists());
    assert_eq!(git(&tree, &["ls-files", "--", ".scratch"]), "");
    drop(aside);
    has_back(&tree, ".scratch/497-t13-meant.log", "meant\n");
}

// A set-aside that took every file of the index under these places would drop the change of a file the project tracks.
// On git itself, which reads a path's `./` in a list of HEAD's files as in one of the index.
// Asserts BUILDER_SCRATCH_NOT_COMMITTED.scratch_set_aside.
#[test]
fn a_change_to_a_file_head_holds_there_is_work() {
    super::world::on_git();
    let (_dir, _root, tree) = pool("hand-in-scratch-tracked");
    put(&tree, ".scratch/kept.txt", "old\n");
    put(&tree, "kept.out", "old\n");
    git(&tree, &["add", "-f", ".scratch/kept.txt", "kept.out"]);
    git(&tree, &["commit", "-q", "-m", "tracked"]);
    put(&tree, ".scratch/kept.txt", "new\n");
    put(&tree, "kept.out", "new\n");
    git(&tree, &["add", "-f", "kept.out"]);
    let aside = super::super::scratch::set_aside(&tree).unwrap();
    assert_eq!(aside.said(), "");
    has_back(&tree, ".scratch/kept.txt", "new\n");
    let staged = git(&tree, &["diff", "--cached", "--name-only"]);
    assert_eq!(staged, "kept.out");
}
