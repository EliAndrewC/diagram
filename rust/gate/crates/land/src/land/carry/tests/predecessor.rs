//! A CARRIED PREDECESSOR'S FILE THE BASE REWROTE (467 T47): a builder handed a tree at `develop` for a task whose file existed only in
//! a done commit `staging` held (467 T35 on T10's bca9d10f30, 2026-12-01) carried that commit by hand, so its scratch commit held
//! T10's change to `make_only_hooks.rs` beside its own work; applied onto `staging`, where 467 T11 had since rewritten T10's lines,
//! the no-commit end refused "the working tree does not hold the applied commit's `rust/guard/src/guards/make_only_hooks.rs`". The
//! change measured from a state of the file the base's own history passed through - a predecessor the commit's parent lacks - is the
//! commit's own, so a file the commit holds exactly as that predecessor left it is held, and a further change is held by its lines.

use std::path::PathBuf;

use l7r_shared::tempdir::TempDir;

use super::super::super::unfinished::tests::repo;
use super::super::{missing, Form};
use super::{commit, git};

const FILE: &str = "rust/make_only.rs";

/// The base `a`; a builder at it carrying the predecessor's `a b` with `builder_text` and its own file; the clone given the
/// predecessor (`a b`), its rewrite (`a B`) and `clone_text` after, and the builder's own file: the clone and the builder's sha.
fn world(tag: &str, builder_text: &str, clone_text: Option<&str>) -> (TempDir, PathBuf, String) {
    let (dir, root) = repo(tag);
    commit(&root, "the base", &[(FILE, "a\n")]);
    let builder = dir.join("builder");
    let path = builder.to_string_lossy().into_owned();
    git(&root, &["worktree", "add", "-q", "-b", "builder", &path]);
    commit(
        &builder,
        "T35: its own, the predecessor carried",
        &[(FILE, builder_text), ("rust/own.rs", "fn own() {}\n")],
    );
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    commit(&root, "T10: the predecessor", &[(FILE, "a\nb\n")]);
    commit(&root, "T11: its rewrite", &[(FILE, "a\nB\n")]);
    if let Some(text) = clone_text {
        commit(&root, "later", &[(FILE, text)]);
    }
    commit(&root, "T35 applied", &[("rust/own.rs", "fn own() {}\n")]);
    (dir, root, sha)
}

#[test]
fn a_file_the_commit_holds_as_a_predecessor_the_base_rewrote_left_it_is_held() {
    let (_dir, root, sha) = world("carry-predecessor-exact", "a\nb\n", None);
    assert_eq!(
        missing(&root, &sha, "HEAD", &[], Form::Commit),
        Ok((2, vec![]))
    );
    assert_eq!(
        missing(&root, &sha, "HEAD", &[], Form::NoCommit),
        Ok((2, vec![]))
    );
}

#[test]
fn a_further_change_past_the_predecessor_is_held_only_where_the_base_holds_its_lines() {
    let (_dir, root, sha) = world("carry-predecessor-held", "a\nb\nc\n", Some("a\nB\nc\n"));
    assert_eq!(
        missing(&root, &sha, "HEAD", &[], Form::Commit),
        Ok((2, vec![]))
    );
    let (_dir, root, sha) = world("carry-predecessor-lacks", "a\nb\nc\n", None);
    assert_eq!(
        missing(&root, &sha, "HEAD", &[], Form::Commit),
        Ok((2, vec![FILE.to_owned()]))
    );
}

#[test]
fn a_text_no_state_of_the_bases_history_had_still_lacks() {
    let (_dir, root, sha) = world("carry-predecessor-none", "a\nz\n", None);
    assert_eq!(
        missing(&root, &sha, "HEAD", &[], Form::NoCommit),
        Ok((2, vec![FILE.to_owned()]))
    );
}
