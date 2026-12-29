// A fix-up's tree whose work is kept, or cannot be: real, since the work is kept by `git` as a commit made from a worktree's own files,
// at a ref that `git` will not make twice.

use karo_gate_core::ci::fixtures::{commit, git, repo};
use karo_text::builder_pool;

use super::{answer, fixup, held, never, tree};
use crate::end::fixup_tree::freed;

// Asserts REPAIR_CLOSED_WITHOUT_BUILD.ended_fixup_tree_freed.
#[test]
fn a_kept_ref_already_standing_leaves_the_tree_held_and_a_refused_release_is_named() {
    let dir = repo("fixup-tree-kept");
    commit(dir.path(), "a.rs", "a\n");
    let dir = held(dir, &[]);
    let p = dir.path();
    let common = p.join(".git");
    let b1 = p.join(".worktrees/b1");
    git(
        p,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &b1.to_string_lossy(),
            "HEAD",
        ],
    );
    std::fs::write(b1.join("new.rs"), "work\n").unwrap();
    builder_pool::write(&common, &[tree(&b1, &["T01", "T02"])]).unwrap();
    // a ref already standing at the kept name is never moved
    git(p, &["update-ref", "refs/karo/fixup-ended/lane-7", "HEAD"]);
    let said = freed(&common, &fixup(), "lane-7", &never);
    let head = format!("; its fix-up r9's tree {} left held: its uncommitted work could not be kept (git update-ref exited", b1.display());
    assert!(said.starts_with(&head), "{said}");
    let end = said.ends_with(" - save it, then make builder-tree-release");
    assert!(end, "{said}");
    // kept, then the release refused: named with its first line
    git(p, &["update-ref", "-d", "refs/karo/fixup-ended/lane-7"]);
    let said = freed(&common, &fixup(), "lane-7", &answer(1));
    let kept = " left held (its uncommitted work kept at refs/karo/fixup-ended/lane-7, ";
    assert!(said.contains(kept), "{said}");
    let refused = said.ends_with("): builder-tree: refused - its builder reads as at work there");
    assert!(refused, "{said}");
    assert!(!common.join("karo-lane/fixup-ended-lane-7.index").exists());
}
