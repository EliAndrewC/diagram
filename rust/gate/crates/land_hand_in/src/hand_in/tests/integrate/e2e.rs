// The tests on real git: the live `builder-green.sh` starts a git of its own, and the repository in memory signs nothing.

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

// Would catch a merge's resolution handed in untested, or one that asks for a green over what `main` alone changed.
#[test]
fn a_merge_s_repair_is_asked_for_a_green_over_what_it_wrote_itself() {
    on_git();
    for (tag, text, own) in [
        ("integrate-green", "fn s() {}\nfn m() {}\n", true),
        ("integrate-green-theirs", "fn m() {}\n", false),
    ] {
        let (_dir, root, tree, _staging, _main) = main_world(tag, true);
        // the crate's manifest and the script stand in the tree and are no part of the work
        let beside = "/rust/Cargo.toml\n/scripts/\n";
        std::fs::create_dir_all(root.join(".git/info")).unwrap();
        std::fs::write(root.join(".git/info/exclude"), beside).unwrap();
        put(&tree, "rust/Cargo.toml", "[package]\n");
        put(&tree, "scripts/gates/builder-green.sh", "#!/bin/sh\n");
        put(&tree, "rust/lib.rs", text);
        git(&tree, &["add", "-A"]);
        if own {
            let said = handed(&tree, "r1", "main");
            assert_eq!(said.code, 2);
            has(&said.stderr, "CRATE=\"rust\"");
            super::super::super::confirmed::tests::green(&tree, &["rust"]);
        }
        let said = handed(&tree, "r1", "main");
        assert_eq!(said.code, 0, "{}", said.stderr);
        answered(&root, "r1");
    }
}
