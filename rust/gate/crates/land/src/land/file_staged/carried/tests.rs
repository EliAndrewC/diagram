//! The session's uncommitted edits carried onto the tip a filing moved to (468 T139): each ground that leaves the clone where it
//! stands, its edits as they were.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::unfinished::tests::repo;
use super::carried;

const F: &str = "notes.md";

/// A repository at a commit holding `F`, a second commit `to` beside it that appends a line: (its dir, its top, head, to).
fn world(
    tag: &str,
) -> (
    l7r_shared::tempdir::TempDir,
    std::path::PathBuf,
    String,
    String,
) {
    let (dir, root) = repo(tag);
    put(&root, F, "a\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "head"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    put(&root, F, "a\nt\n");
    put(&root, "gone.md", "g\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "to"]);
    let to = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-q", "--detach", &head]);
    (dir, root, head, to)
}

fn text(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

#[test]
fn each_ground_that_does_not_carry_leaves_the_clone_and_its_edits_as_they_stand() {
    let (_d, root, head, to) = world("carried-grounds");
    // nothing both changed
    assert_eq!(carried(&root, &head, &to), Ok(false));
    // staged
    put(&root, F, "a\ns\n");
    git(&root, &["add", F]);
    assert_eq!(carried(&root, &head, &to), Ok(false));
    git(&root, &["reset", "-q"]);
    // a rewrite that does not lay
    put(&root, F, "b\n");
    assert_eq!(carried(&root, &head, &to), Ok(false));
    assert_eq!(text(&root, F), "b\n");
    // gone from the tree
    std::fs::remove_file(root.join(F)).unwrap();
    assert_eq!(carried(&root, &head, &to), Ok(false));
    git(&root, &["checkout", "-q", "--", F]);
    // gone from the tip
    git(&root, &["rm", "-q", F]);
    git(&root, &["commit", "-qm", "without"]);
    let without = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-q", "--detach", &head]);
    put(&root, F, "a\ns\n");
    assert_eq!(carried(&root, &head, &without), Ok(false));
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), head);
}

#[test]
fn a_checkout_another_file_stops_puts_the_edit_back_and_one_that_lays_moves_the_clone() {
    let (_d, root, head, to) = world("carried-stopped");
    put(&root, F, "s\na\n");
    // an untracked file the tip would overwrite stops the checkout after the edit was put back
    put(&root, "gone.md", "mine\n");
    assert_eq!(carried(&root, &head, &to), Ok(false));
    assert_eq!(text(&root, F), "s\na\n");
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), head);
    std::fs::remove_file(root.join("gone.md")).unwrap();
    assert_eq!(carried(&root, &head, &to), Ok(true));
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), to);
    assert_eq!(text(&root, F), "s\na\nt\n");
}

#[test]
fn a_checkout_that_cannot_start_gives_the_session_its_edit_back() {
    // review f206: the base was written over the edit before the checkout; its start failing returned with the edit lost
    let (_d, root, head, to) = world("carried-unstartable");
    put(&root, F, "s\na\n");
    let out =
        super::super::super::unfinished::unstartable("checkout", || carried(&root, &head, &to));
    let said = out.as_ref().is_err_and(|e| e.starts_with("git: "));
    assert!(said, "{out:?}");
    assert_eq!(text(&root, F), "s\na\n");
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), head);
}

#[test]
fn a_file_that_cannot_be_written_is_said_and_its_edit_kept() {
    use std::os::unix::fs::PermissionsExt;
    let (_d, root, head, to) = world("carried-unwritable");
    put(&root, F, "s\na\n");
    let file = root.join(F);
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();
    let out = carried(&root, &head, &to);
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(out.as_ref().is_err_and(|e| e.starts_with(F)), "{out:?}");
    assert_eq!(text(&root, F), "s\na\n");
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), head);
}

#[test]
fn a_laid_write_that_fails_after_the_move_keeps_the_laid_text_and_says_the_clone_moved() {
    // tier review f207: once the checkout had moved the clone to the tip, a failed laid write wrote every file's pre-move text
    // back, undoing the tip's change to it, and the error never said the clone had moved
    use std::os::unix::fs::PermissionsExt;
    let (_d, root, _, _) = world("carried-after-move");
    put(&root, "z.md", "a\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "z"]);
    let zed = git(&root, &["rev-parse", "HEAD"]);
    put(&root, F, "a\nt\n");
    put(&root, "z.md", "a\nt\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "to"]);
    let tip = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-q", "--detach", &zed]);
    put(&root, F, "s\na\n");
    put(&root, "z.md", "s\na\n");
    // the checkout's own hook makes the second file unwritable, so only its laid write fails
    put(&root, "hooks/post-checkout", "#!/bin/sh\nchmod 444 z.md\n");
    let hook = root.join("hooks/post-checkout");
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    git(
        &root,
        &[
            "config",
            "core.hooksPath",
            &root.join("hooks").to_string_lossy(),
        ],
    );
    let out = carried(&root, &zed, &tip);
    std::fs::set_permissions(root.join("z.md"), std::fs::Permissions::from_mode(0o644)).unwrap();
    let said = out
        .as_ref()
        .is_err_and(|e| e.starts_with("z.md: ") && e.contains(&tip));
    assert!(said, "{out:?}");
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), tip);
    assert_eq!(text(&root, F), "s\na\nt\n");
}
