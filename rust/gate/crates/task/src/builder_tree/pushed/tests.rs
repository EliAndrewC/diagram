//! A hold its push landed (461 T174): a builder's tree whose work - uncommitted or committed - `origin/main` holds is released by
//! the push's `pushed` and named by `list`; a tree with no work, or work main lacks, stays held.

use l7r_gate_core::ci::fixtures::{commit, git, put};

use crate::builder_tree::run;
use crate::builder_tree::tests::{env, pool_of, words, world};

#[test]
fn a_push_that_lands_a_held_tree_s_work_releases_it_and_the_list_names_it_first() {
    let (dir, root) = world("pool-pushed");
    let mut e = env(&dir);
    // four builders: the count bounds the trees held (470 T66)
    (e.cap, e.builders) = (4, 4);
    git(&root, &["push", "-q", "origin", "main"]);
    let carried = run(&words(&["take", "T01", "9001"]), &root, &e);
    let committed = run(&words(&["take", "T02", "9001"]), &root, &e);
    let unlanded = run(&words(&["take", "T03", "9001"]), &root, &e);
    run(&words(&["take", "T04", "9001"]), &root, &e);
    let tree = |r: &l7r_gate_core::Reply| std::path::PathBuf::from(r.stdout.trim());
    let (b1, b2, b3) = (tree(&carried), tree(&committed), tree(&unlanded));
    // T01's builder stopped short: its work is uncommitted, and the session carries it to the clone by hand (462 T604, 2026-11-29)
    put(&b1, "scripts/a.py", "x = 2\n");
    put(&root, "scripts/a.py", "x = 2\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "T01 carried by the session"]);
    // T02's builder committed in its tree, and the session cherry-picked it
    commit(&b2, "scripts/b.py", "y = 1\n");
    let sha = git(&b2, &["rev-parse", "HEAD"]);
    git(&root, &["cherry-pick", sha.trim()]);
    // T03's work is not what landed
    put(&b3, "scripts/a.py", "x = 3\n");
    // before the push nothing is landed, and the list says none
    let before = run(&words(&["pushed"]), &root, &e);
    assert_eq!(
        (before.code, before.stdout.as_str(), before.stderr.as_str()),
        (0, "", "")
    );
    assert!(!run(&words(&["list"]), &root, &e).stdout.contains("LANDED"));
    git(&root, &["push", "-q", "origin", "main"]);
    let listed = run(&words(&["list"]), &root, &e).stdout;
    let landed = "LANDED - its work is on origin/main: make builder-tree-release T=T01 F=9001";
    let ok = listed.contains("9001 T01  since")
        && listed.contains(landed)
        && listed.contains("make builder-tree-release T=T02 F=9001")
        && !listed.contains("T=T03")
        && !listed.contains("T=T04");
    assert!(ok, "{listed}");
    let pushed = run(&words(&["pushed"]), &root, &e);
    assert_eq!(pushed.code, 0, "{}", pushed.stderr);
    for (t, b) in [("T01", &b1), ("T02", &b2)] {
        assert!(
            pushed.stderr.contains(&format!(
                "builder-tree: {} was held by 9001 {t}, whose work this push landed on origin/main: released",
                b.display()
            )),
            "{}",
            pushed.stderr
        );
    }
    assert!(
        pushed.stderr.contains("is free (9001 T01 released)"),
        "{}",
        pushed.stderr
    );
    let mut holders: Vec<String> = pool_of(&root)
        .iter()
        .map(l7r_shared::builder_pool::Tree::holder)
        .collect();
    holders.sort();
    assert_eq!(holders, ["9001 T03", "9001 T04", "free", "free"]);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
    // asked again, nothing more is landed
    assert_eq!(run(&words(&["pushed"]), &root, &e).stderr, "");
    // origin/main unreadable: nothing said, nothing released
    git(&root, &["update-ref", "-d", "refs/remotes/origin/main"]);
    put(&b3, "scripts/a.py", "x = 2\n");
    let unread = run(&words(&["pushed"]), &root, &e);
    assert_eq!((unread.code, unread.stderr.as_str()), (0, ""));
    assert!(!run(&words(&["list"]), &root, &e).stdout.contains("LANDED"));
}
