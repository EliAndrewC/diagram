// GUARD_EDIT_OK: feature 468 T245 - RED FIRST, the automatic sync-in's merge that stops on a conflict is aborted by the hook
//! A SYNC-IN'S MERGE THAT DOES NOT FINISH IS ABORTED (468 T245): twice on 2026-12-05 the prompt's automatic sync-in merged main into
//! the coordinator's tree, stopped on the main-vs-develop conflict promotion's integrate repair was already resolving, and left
//! `MERGE_HEAD` and conflicted files for the coordinator to abort by hand. The hook aborts the merge it began, the tree left as it was,
//! and says in one line which files stopped it and who resolves them.

use std::path::Path;

use super::layout::switched;
use super::{git, refused, script, World};

/// `tree` commits `f` as `ours` and the mirror commits it as `theirs`, `origin/main` following, so a merge of main into `tree` stops
/// on `f`; the tree's sync script is that merge.
fn conflicting(w: &World, tree: &Path, merge: &str) {
    std::fs::write(tree.join("f"), "ours\n").unwrap();
    git(tree, &["add", "f"]);
    git(tree, &["commit", "-q", "-m", "ours"]);
    std::fs::write(w.main.join("f"), "theirs\n").unwrap();
    git(&w.main, &["add", "f"]);
    git(&w.main, &["commit", "-q", "-m", "theirs"]);
    git(&w.main, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(tree, &["fetch", "-q", "origin"]);
    let path = tree.join("scripts/sync-with-main.sh");
    let _ = std::fs::remove_file(&path);
    script(
        &path,
        &format!("git -c user.name=t -c user.email=t@t merge -q {merge}"),
    );
}

/// The tree as the hook found it: no merge in progress and nothing uncommitted.
fn as_it_was(tree: &Path) -> bool {
    !git(tree, &["rev-parse", "-q", "--verify", "MERGE_HEAD"]).ok()
        && git(tree, &["status", "--porcelain"]).out.trim().is_empty()
}

#[test]
fn a_clones_sync_in_that_stops_on_a_conflict_is_aborted_and_the_files_named() {
    let w = World::new("unwind-clone");
    w.claim("s", &w.clone);
    conflicting(&w, &w.clone, "origin/main");
    let head = git(&w.clone, &["rev-parse", "HEAD"]).out;
    let said = w.prompt("s", "");
    assert!(as_it_was(&w.clone), "{said}");
    assert_eq!(git(&w.clone, &["rev-parse", "HEAD"]).out, head);
    let c = w.clone.display();
    assert_eq!(
        said,
        format!(
            "clone-sync: the auto sync-in could not finish in {c}. Its merge stopped on a conflict in f and was aborted. Resolve it \
by hand: cd {c} && scripts/sync-with-main.sh sync-in"
        )
    );
}

#[test]
fn the_coordinators_sync_in_that_stops_on_a_conflict_is_aborted_and_left_to_the_repair() {
    let w = World::new("unwind-coordinator");
    let tree = switched(&w);
    conflicting(&w, &tree, "main");
    let t = tree.display();
    let why = "Its merge stopped on a conflict in f and was aborted. \
Promotion's integrate repair owns that conflict: resolve nothing here.";
    // the edit's fast-forward: refused as stale, the merge aborted
    let got = w.edit("s", "", &tree.join("a.txt"));
    assert!(as_it_was(&tree), "{got:?}");
    assert!(
        refused(&got, &format!("could not fast-forward it. {why}")),
        "{got:?}"
    );
    // the prompt's sync
    assert_eq!(
        w.prompt("s", ""),
        format!("clone-sync: the auto sync-in could not finish in {t}. {why}")
    );
    assert!(as_it_was(&tree));
}
