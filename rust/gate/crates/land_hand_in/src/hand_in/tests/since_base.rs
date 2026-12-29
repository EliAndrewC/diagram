// A tree may hold commits of its own past its base: a carry done by hand (`make carry`'s cherry-pick) and a builder's commit on top of
// it. A hand-in that took only the uncommitted work would lose them. So it folds into the work every commit since the base that the
// registry records for the tree, and the done commit holds them all.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put};
use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{self, Started};

use super::super::none as clear;
use super::super::since_base::fold;
use super::{commit, done, found_saying, handed_at_head, landed, nothing_done, pool};

// The tree's start recorded on the registry as a handout records it, its base `base`.
fn started_at(root: &Path, tree: &Path, base: &str) {
    let at = Started {
        start: "origin".to_owned(),
        base: base.to_owned(),
    };
    builder_pool::set_started(&root.join(".git"), tree, &at).unwrap();
}

// What `tree` hands in once its commits are folded: the commit it then stands on, and the files it changes from there. Two whole hand-ins
// below show that it is what gets committed, and that a refusal puts it back.
fn folded(tree: &Path) -> (String, String) {
    fold(&found_saying(tree, "9001 T01: the work"), tree).unwrap();
    git(tree, &["add", "-A"]);
    let names = git(tree, &["diff", "--cached", "--name-only", "HEAD"]);
    (git(tree, &["rev-parse", "HEAD"]), names)
}

#[test]
fn a_two_commit_tree_hands_in_every_commit_since_its_base() {
    let (_dir, root, tree) = pool("hand-in-since-base");
    let head = git(&root, &["rev-parse", "HEAD"]);
    started_at(&root, &tree, &head);
    // the carry's own commit, then the builder's commit on it, then the work still uncommitted
    commit(
        &tree,
        "carried",
        &[("rust/carried.rs", "fn carried() {}\n")],
    );
    commit(&tree, "own", &[("rust/own.rs", "fn own() {}\n")]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed_at_head(&tree, &clear);
    landed(&said);
    let names = "rust/carried.rs\nrust/held.rs\nrust/own.rs".to_owned();
    assert_eq!(done(&root), (head, names));
}

#[test]
fn a_tree_whose_work_is_all_committed_hands_it_in() {
    let (_dir, root, tree) = pool("hand-in-since-base-committed");
    let head = git(&root, &["rev-parse", "HEAD"]);
    started_at(&root, &tree, &head);
    commit(
        &tree,
        "carried",
        &[("rust/carried.rs", "fn carried() {}\n")],
    );
    commit(&tree, "own", &[("rust/own.rs", "fn own() {}\n")]);
    let names = "rust/carried.rs\nrust/own.rs".to_owned();
    assert_eq!(folded(&tree), (head, names));
}

#[test]
fn a_refusal_leaves_the_tree_s_commits_as_they_were() {
    let (_dir, root, tree) = pool("hand-in-since-base-refused");
    let head = git(&root, &["rev-parse", "HEAD"]);
    started_at(&root, &tree, &head);
    commit(&tree, "carried", &[("Makefile", "all:\n")]);
    let tip = git(&tree, &["rev-parse", "HEAD"]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed_at_head(&tree, &clear);
    let why = "builder-done: refused - nothing done: the commit changes a guard file (Makefile)";
    nothing_done(&root, &said, 2, why);
    // nothing done: the commit stands where it stood, the work still uncommitted on it
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), tip);
    assert_eq!(git(&tree, &["status", "--porcelain"]), "?? rust/held.rs");
}

#[test]
fn a_tree_with_no_recorded_start_folds_nothing() {
    let (_dir, _root, tree) = pool("hand-in-since-base-none");
    // no start recorded: the commit is not the hand-in's, only the uncommitted work is
    commit(&tree, "kept", &[("rust/kept.rs", "fn kept() {}\n")]);
    let kept = git(&tree, &["rev-parse", "HEAD"]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    assert_eq!(folded(&tree), (kept, "rust/held.rs".to_owned()));
}

#[test]
fn a_recorded_base_the_tree_does_not_descend_from_folds_nothing() {
    let (_dir, root, tree) = pool("hand-in-since-base-off");
    let head = git(&root, &["rev-parse", "HEAD"]);
    commit(&root, "later", &[("rust/later.rs", "fn later() {}\n")]);
    let later = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/off", &later]);
    git(&root, &["reset", "-q", "--hard", &head]);
    started_at(&root, &tree, &later);
    commit(&tree, "kept", &[("rust/kept.rs", "fn kept() {}\n")]);
    let kept = git(&tree, &["rev-parse", "HEAD"]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    assert_eq!(folded(&tree), (kept, "rust/held.rs".to_owned()));
}

// The tree handed out at `head`, another task's commit made on `head` and kept under `kept_at`, the tree's HEAD moved to it, and the
// builder's own work left uncommitted: the tree and that commit. Folding every commit since the recorded base would hand in the other task's commit as this one's
// own.
fn moved_onto(tag: &str, kept_at: &str) -> (TempDir, PathBuf, String) {
    let (dir, root, tree) = pool(tag);
    let head = git(&root, &["rev-parse", "HEAD"]);
    started_at(&root, &tree, &head);
    commit(&tree, "468 T240's", &[("rust/other.rs", "fn other() {}\n")]);
    let other = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", kept_at, &other]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    (dir, tree, other)
}

#[test]
fn a_tree_moved_onto_other_work_hands_in_only_its_own() {
    for (tag, kept_at) in [
        ("hand-in-moved-branch", "refs/heads/task/9001-T02"),
        ("hand-in-moved-staging", "refs/heads/staging"),
    ] {
        let (_dir, tree, other) = moved_onto(tag, kept_at);
        assert_eq!(folded(&tree), (other, "rust/held.rs".to_owned()), "{tag}");
    }
}

#[test]
fn a_carry_by_hand_on_another_task_s_commit_is_still_folded() {
    let (_dir, tree, other) = moved_onto("hand-in-moved-carried", "refs/heads/task/9001-T02");
    // a carry by hand after the move: its cherry-pick's commit is no other's ref's, so it is the hand-in's
    commit(
        &tree,
        "carried",
        &[("rust/carried.rs", "fn carried() {}\n")],
    );
    let names = "rust/carried.rs\nrust/held.rs".to_owned();
    assert_eq!(folded(&tree), (other, names));
}
