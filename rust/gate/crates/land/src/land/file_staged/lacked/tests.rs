//! The content count's own cases (477 T215): a root commit, a commit the clone undid, a merge of staging, the git call that fails,
//! and the split of `git diff-tree --stdin`'s output.

use l7r_gate_core::ci::fixtures::{commit, git, repo, scratch};
use l7r_shared::tempdir::TempDir;

use super::super::super::branches::STAGING;
use super::{diffs, lacked, split};

/// A repository at `tag` with one commit, `staging` at it.
fn based(tag: &str) -> TempDir {
    let root = repo(tag);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    root
}

#[test]
fn a_change_the_clone_undid_reads_held_and_a_merge_of_staging_brings_nothing() {
    let root = based("lacked-undone");
    commit(&root, "l7r/diagram/m.py", "x = 2\n");
    commit(&root, "l7r/diagram/m.py", "x = 1\n");
    assert_eq!(lacked(&root, "HEAD").unwrap(), 0);
    // staging moves on; the clone merges it and changes a file of its own: only that commit is lacked
    let at = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-q", "--detach", STAGING]);
    commit(&root, "s.md", "s\n");
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(&root, &["checkout", "-q", "--detach", at.trim()]);
    git(&root, &["merge", "-q", "--no-edit", STAGING]);
    commit(&root, "c.md", "c\n");
    assert_eq!(lacked(&root, "HEAD").unwrap(), 1);
}

#[test]
fn a_root_commit_beside_staging_s_history_is_lacked_for_what_it_holds() {
    let root = based("lacked-root");
    git(&root, &["checkout", "-q", "--orphan", "other"]);
    git(&root, &["rm", "-rq", "--cached", "."]);
    std::fs::remove_dir_all(root.join("l7r")).unwrap();
    commit(&root, "r.md", "r\n");
    assert_eq!(lacked(&root, "HEAD").unwrap(), 1);
}

#[test]
fn a_git_call_that_fails_is_said() {
    let dir = scratch("lacked-no-repo");
    let asked = [("0".repeat(40), None)];
    let err = diffs(&dir, &asked).unwrap_err();
    assert!(err.starts_with("git diff-tree --stdin failed: "), "{err}");
    assert!(lacked(&dir, "HEAD").unwrap_err().contains("rev-parse"));
}

#[test]
fn the_output_is_cut_at_each_asked_commit_one_asked_twice_included() {
    let (k, c) = ("k".repeat(40), "c".repeat(40));
    let asked = [
        (k.clone(), Some(c.clone())),
        (k.clone(), Some(c.clone())),
        (c.clone(), None),
    ];
    let out = format!("{k}\0x.md\0y.md\0{k}\0{c}\0z.md\0");
    assert_eq!(
        split(&out, &asked),
        vec![
            vec!["x.md".to_owned(), "y.md".to_owned()],
            Vec::new(),
            vec!["z.md".to_owned()]
        ]
    );
}
