//! The content count's own cases (477 T215): a root commit, a commit the clone undid, a merge of staging, the git call that fails,
//! and the split of `git diff-tree --stdin`'s output.

use l7r_gate_core::ci::fixtures::{commit, git, repo, scratch};
use l7r_shared::tempdir::TempDir;

use super::{diffs, lacked, lacking, must, split, STAGING};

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
    // a git that cannot start: the failure said with the input file it was to read
    let err = crate::with_git("/nowhere/git", || diffs(&dir, &asked)).unwrap_err();
    let want = "git diff-tree --stdin (its input ";
    assert!(err.starts_with(want), "{err}");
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

/// 477 T219: the commits themselves, each with whether it is a merge and the paths of its change lacked - a merge of a side line
/// bringing a file staging lacks is lacked as a merge, for that path alone.
#[test]
fn the_lacked_commits_are_named_with_their_paths_and_merges() {
    let root = based("lacked-named");
    let base = git(&root, &["rev-parse", "HEAD"]);
    commit(&root, "a.md", "a\n");
    let side = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-q", "--detach", base.trim()]);
    commit(&root, "b.md", "b\n");
    git(&root, &["merge", "-q", "--no-edit", side.trim()]);
    let named = lacking(&root, STAGING, "HEAD").unwrap();
    let mut merges: Vec<(bool, Vec<String>)> =
        named.into_iter().map(|c| (c.merge, c.paths)).collect();
    merges.sort();
    assert_eq!(
        merges,
        vec![
            (false, vec!["a.md".to_owned()]),
            (false, vec!["b.md".to_owned()]),
            (true, vec!["a.md".to_owned()]),
        ]
    );
}

/// A git that cannot start is said as such.
#[test]
fn a_git_that_cannot_start_is_said() {
    let dir = scratch("lacked-no-git");
    let err = crate::with_git("/nonexistent/l7r-no-git", || {
        must(&dir, &["rev-parse", "HEAD"])
    })
    .unwrap_err();
    assert!(err.starts_with("git: "), "{err}");
}
