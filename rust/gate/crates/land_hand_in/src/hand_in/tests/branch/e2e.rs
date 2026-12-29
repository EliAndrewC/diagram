// The test on real git: the repository in memory runs no hook.

use karo_gate_core::write_executable;

use super::super::on_git;
use super::*;

const BRANCH: &str = "refs/heads/task/9001-T01";

// The pool's tree on its task branch at the clone's HEAD, as the handout leaves it.
fn on_branch(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root, tree) = pool(tag);
    git(&tree, &["checkout", "-q", "-B", "task/9001-T01"]);
    (dir, root, tree)
}

#[test]
fn a_hand_in_undone_leaves_its_branch_at_its_base_and_one_that_ends_keeps_its_commit_there() {
    on_git();
    let (_dir, root, tree) = on_branch("hand-in-branch");
    let base = git(&root, &["rev-parse", BRANCH]);
    // a reference-transaction hook vetoes the scratch ref: the hand-in is undone
    let veto =
        "#!/bin/sh\n[ \"$1\" = prepared ] || exit 0\ngrep -q refs/karo/hand-in/ || exit 0\nexit 1\n";
    let at = root.join(".git/hooks/reference-transaction");
    std::fs::create_dir_all(root.join(".git/hooks")).unwrap();
    write_executable(&at, veto);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed_at_head(&tree, &clear);
    has(&said.stderr, "the work is back in the tree uncommitted");
    assert_eq!(git(&root, &["rev-parse", BRANCH]), base);
    std::fs::remove_file(&at).unwrap();
    // run again, it ends: the commit on the branch, no done ref
    landed(&handed_at_head(&tree, &clear));
    let sha = git(&root, &["rev-parse", BRANCH]);
    assert_eq!(git(&root, &["rev-parse", &format!("{sha}^")]), base);
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", &sha]),
        "rust/held.rs"
    );
    assert!(!holds(&root, CARRIED));
}
