//! A hand-in from a tree on its handout's task branch (463 T158, step 9's unit B1): the scratch commit is made with the tree
//! detached, so the branch moves only to the hand-in's own commit, and a hand-in undone leaves it at its base - before, the
//! scratch commit moved the branch, and an undone hand-in left it at a commit every reader of the hand-in refs read as done.

use super::*;

const BRANCH: &str = "refs/heads/task/9001-T01";

/// The pool's tree on its task branch at the clone's HEAD, the knob `hand-in-ref` at `branch`, as the handout leaves it.
fn on_branch(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root, tree) = pool(tag);
    let by = l7r_shared::tiers::By {
        why: "463 T158's test",
        who: "test",
        utc: "2026-12-05T04:00:00Z",
    };
    l7r_shared::tiers::set(&root, l7r_shared::tiers::HAND_IN_REF, "branch", by).unwrap();
    git(&tree, &["checkout", "-q", "-B", "task/9001-T01"]);
    (dir, root, tree)
}

#[test]
fn a_hand_in_undone_leaves_its_branch_at_its_base_and_one_that_ends_keeps_its_commit_there() {
    let (_dir, root, tree) = on_branch("hand-in-branch");
    let base = git(&root, &["rev-parse", BRANCH]);
    // a reference-transaction hook vetoes the scratch ref: the hand-in is undone
    let veto =
        "#!/bin/sh\n[ \"$1\" = prepared ] || exit 0\ngrep -q refs/l7r/hand-in/ || exit 0\nexit 1\n";
    let at = root.join(".git/hooks/reference-transaction");
    std::fs::create_dir_all(root.join(".git/hooks")).unwrap();
    write_executable(&at, veto);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    has(&said.stderr, "the work is back in the tree uncommitted");
    assert_eq!(git(&root, &["rev-parse", BRANCH]), base);
    std::fs::remove_file(&at).unwrap();
    // run again, it ends: the commit on the branch, no done ref
    landed(&handed(&tree, "clone", &clear));
    let sha = git(&root, &["rev-parse", BRANCH]);
    assert_eq!(git(&root, &["rev-parse", &format!("{sha}^")]), base);
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", &sha]),
        "rust/held.rs"
    );
    assert!(!holds(&root, DONE));
}
