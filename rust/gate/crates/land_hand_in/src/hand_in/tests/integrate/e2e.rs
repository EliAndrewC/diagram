// The tests on real git: the repository in memory signs nothing.

use super::super::on_git;
use super::*;

#[test]
fn a_lost_swap_whose_merge_does_not_start_puts_the_work_back_on_its_head() {
    on_git();
    let (_dir, root, tree, _staging, main) = main_world("integrate-back-merge", true);
    resolved(&tree);
    // a merge refused before it starts, nothing left unmerged: git's own check of the merged commit's signature
    let (said, other) = back(&tree, &root, |_, root| {
        git(root, &["config", "merge.verifySignatures", "true"]);
    });
    has(&said.stderr, "did not start: ");
    has(&said.stderr, "does not have a GPG signature");
    // the resolution back uncommitted, nothing of the merge in progress
    has(&git(&tree, &["status", "--porcelain"]), "rust/lib.rs");
    let merging = git(&tree, &["rev-parse", "--git-path", "MERGE_HEAD"]);
    assert!(!tree.join(merging).exists());
    // the cause gone, the next run carries it onto the tip that stands
    git(&root, &["config", "--unset", "merge.verifySignatures"]);
    let said = handed(&tree, "r1", "main");
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    let ps = parents(&root, &tip(&root));
    assert_eq!(ps, [other, main]);
    answered(&root, "r1");
}
