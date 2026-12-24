// A carried predecessor's file that the base rewrote. A builder's task needs a file that so far exists only in another task's hand-in
// on `staging`, so the builder carries that commit in by hand, and the work's own commit holds the predecessor's change beside its own.
// On the base, `staging`, a third task has rewritten the predecessor's lines since. The predecessor is a state of the file that the
// base's own history passed through and the commit's parent lacks. The commit's own change is measured from that state: a file that the
// commit holds exactly as the predecessor left it is held, and a further change is held by its lines.

use std::path::PathBuf;

use l7r_base::tempdir::TempDir;

use super::super::{missing, Form};
use super::{commit, git};
use crate::held::repo;

const FILE: &str = "rust/make_only.rs";

// The base holds `a`. A builder at it carries the predecessor's `a b`, with `builder_text`, and adds a file of its own. The clone is
// given the predecessor (`a b`), its rewrite (`a B`) and then `clone_text`, and the builder's own file. Returns the clone and the
// builder's sha.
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
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.carry_verified.
    let (_dir, root, sha) = world("carry-predecessor-none", "a\nz\n", None);
    assert_eq!(
        missing(&root, &sha, "HEAD", &[], Form::NoCommit),
        Ok((2, vec![FILE.to_owned()]))
    );
}
