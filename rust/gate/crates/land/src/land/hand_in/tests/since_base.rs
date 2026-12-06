//! RED FIRST (468 T83; 468 T82's report, 2026-12-02): a carry done in a pool tree by hand (`make carry`'s cherry-pick commit) and
//! a builder's commit on top of it were lost to the hand-in, which committed only the tree's uncommitted work as its scratch commit
//! and applied that one commit's diff: the commits since the tree's base never reached the done commit. The hand-in now folds every
//! commit since the base the registry records for the tree into the work, so the done commit holds them all.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_shared::builder_pool::{self, Started};
use l7r_shared::tempdir::TempDir;

use super::super::none as clear;
use super::{commit, done, handed, landed, nothing_done, pool};

/// The tree's start recorded on the registry as a handout records it, its base `base`.
fn started_at(root: &Path, tree: &Path, base: &str) {
    let at = Started {
        start: "origin".to_owned(),
        base: base.to_owned(),
    };
    builder_pool::set_started(&root.join(".git"), tree, &at).unwrap();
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
    let said = handed(&tree, "clone", &clear);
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
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    let names = "rust/carried.rs\nrust/own.rs".to_owned();
    assert_eq!(done(&root), (head, names));
}

#[test]
fn a_refusal_leaves_the_tree_s_commits_as_they_were() {
    let (_dir, root, tree) = pool("hand-in-since-base-refused");
    let head = git(&root, &["rev-parse", "HEAD"]);
    started_at(&root, &tree, &head);
    commit(&tree, "carried", &[("Makefile", "all:\n")]);
    let tip = git(&tree, &["rev-parse", "HEAD"]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    let why = "builder-done: refused - nothing done: the commit changes a guard file (Makefile)";
    nothing_done(&root, &said, 2, why);
    // nothing done: the commit stands where it stood, the work still uncommitted on it
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), tip);
    assert_eq!(git(&tree, &["status", "--porcelain"]), "?? rust/held.rs");
}

#[test]
fn a_tree_with_no_recorded_start_folds_nothing() {
    let (_dir, root, tree) = pool("hand-in-since-base-none");
    // no start recorded: the commit is not the hand-in's, only the uncommitted work is
    commit(&tree, "kept", &[("rust/kept.rs", "fn kept() {}\n")]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(done(&root), (head, "rust/held.rs".to_owned()));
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
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    assert_eq!(done(&root), (head, "rust/held.rs".to_owned()));
}

#[test]
fn a_build_half_at_staged_folds_nothing_its_base_its_own_head() {
    use std::io::Write as _;
    let (_dir, root, tree) = pool("hand-in-since-base-build-half");
    let head = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    started_at(&root, &tree, &head);
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join(".git/builder-pool.log"))
        .unwrap();
    let brief = serde_json::json!({"event": "brief", "tree": tree, "detail": "9001 T01", "kind": "build-half"});
    writeln!(log, "{brief}").unwrap();
    // the commit is the build half's start, not folded: only the uncommitted work is the hand-in's
    commit(&tree, "kept", &[("rust/kept.rs", "fn kept() {}\n")]);
    let kept = git(&tree, &["rev-parse", "HEAD"]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "staged", &clear);
    landed(&said);
    assert_eq!(done(&root), (kept, "rust/held.rs".to_owned()));
}

/// RED FIRST (468 T242; 468 T241's hand-in, 2026-12-05): the tree handed out at `head`, another task's commit made on `head` and
/// kept under `kept_at`, and the tree's HEAD moved to it - as 468 T241's builder moved b1 to 468 T240's 26b0d2c702 - then the
/// builder's own work left uncommitted. The hand-in folded every commit since the recorded base, so the other task's commit was
/// handed in as this one's own.
fn moved_onto(tag: &str, kept_at: &str) -> (TempDir, PathBuf, PathBuf, String) {
    let (dir, root, tree) = pool(tag);
    let head = git(&root, &["rev-parse", "HEAD"]);
    started_at(&root, &tree, &head);
    commit(&tree, "468 T240's", &[("rust/other.rs", "fn other() {}\n")]);
    let other = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", kept_at, &other]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    (dir, root, tree, head)
}

#[test]
fn a_tree_moved_onto_another_task_s_branch_hands_in_only_its_own_work() {
    let (_dir, root, tree, head) = moved_onto("hand-in-moved-branch", "refs/heads/task/9001-T02");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    assert_eq!(done(&root), (head, "rust/held.rs".to_owned()));
}

#[test]
fn a_tree_moved_onto_staging_s_tip_hands_in_only_its_own_work() {
    let (_dir, root, tree, head) = moved_onto("hand-in-moved-staging", "refs/heads/staging");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    assert_eq!(done(&root), (head, "rust/held.rs".to_owned()));
}

#[test]
fn a_carry_by_hand_on_another_task_s_commit_is_still_folded() {
    let (_dir, root, tree, head) = moved_onto("hand-in-moved-carried", "refs/heads/task/9001-T02");
    // a carry by hand after the move: its cherry-pick's commit is no other's ref's, so it is the hand-in's
    commit(
        &tree,
        "carried",
        &[("rust/carried.rs", "fn carried() {}\n")],
    );
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    assert_eq!(
        done(&root),
        (head, "rust/carried.rs\nrust/held.rs".to_owned())
    );
}
