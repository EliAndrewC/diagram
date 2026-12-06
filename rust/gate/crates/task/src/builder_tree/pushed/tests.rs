//! A hold its push landed (461 T174): a builder's tree whose work - uncommitted or committed - `origin/main` holds is named by the
//! push's `pushed` and by `list`, and left held (468 T168); a tree with no work, or work main lacks, is named by neither.

use l7r_gate_core::ci::fixtures::{commit, git, put};

use crate::builder_tree::run;
use crate::builder_tree::tests::{env, layout_world, pool_of, words};

#[test]
fn a_push_that_lands_a_held_tree_s_work_names_it_and_the_list_names_it_first() {
    let (dir, root) = layout_world("pool-pushed");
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
                "builder-tree: {} is held by 9001 {t}, whose work origin/main now holds: left held - its builder's make builder-done frees it, or make builder-tree-release T={t} F=9001 once that builder has ended\n",
                b.display()
            )),
            "{}",
            pushed.stderr
        );
    }
    assert!(
        !pushed.stderr.contains("T03") && !pushed.stderr.contains("T04"),
        "{}",
        pushed.stderr
    );
    let mut holders: Vec<String> = pool_of(&root)
        .iter()
        .map(l7r_shared::builder_pool::Tree::holder)
        .collect();
    holders.sort();
    assert_eq!(holders, ["9001 T01", "9001 T02", "9001 T03", "9001 T04"]);
    // released by hand, nothing more is named
    run(&words(&["release", "T01,T02", "9001"]), &root, &e);
    assert_eq!(run(&words(&["pushed"]), &root, &e).stderr, "");
    // origin/main unreadable: nothing said
    git(&root, &["update-ref", "-d", "refs/remotes/origin/main"]);
    put(&b3, "scripts/a.py", "x = 2\n");
    let unread = run(&words(&["pushed"]), &root, &e);
    assert_eq!((unread.code, unread.stderr.as_str()), (0, ""));
    assert!(!run(&words(&["list"]), &root, &e).stdout.contains("LANDED"));
}

/// 468 T168: at 05:08:00Z 2026-12-05 lane-172's push released b2 (463 T150, repair r226) and b3 (463 T156, r227) from under their
/// running builders - each handout had re-applied a change `origin/main` already held, so the trees' work read as landed - and b2 went
/// to r228 four seconds later; both hand-ins were refused ("holds no pool tree"). A held tree is freed only by its own builder's
/// `make builder-done` or `make builder-tree-release`: the push names it, releases nothing, and the next handout passes it over.
#[test]
fn a_push_landing_a_running_builder_s_work_leaves_its_tree_held_and_never_handed_out() {
    let (dir, root) = layout_world("pool-pushed-live");
    let mut e = env(&dir);
    (e.cap, e.builders) = (4, 4);
    git(&root, &["push", "-q", "origin", "main"]);
    let taken = run(&words(&["take", "T150", "463"]), &root, &e);
    let b2 = std::path::PathBuf::from(taken.stdout.trim());
    // the repair's handout re-applied a change main already holds, uncommitted; its builder is still at work
    put(&b2, "scripts/a.py", "x = 2\n");
    put(&root, "scripts/a.py", "x = 2\n");
    git(&root, &["add", "-A"]);
    git(
        &root,
        &["commit", "-qm", "the change, landed by another route"],
    );
    git(&root, &["push", "-q", "origin", "main"]);
    let pushed = run(&words(&["pushed"]), &root, &e);
    assert_eq!(pushed.code, 0, "{}", pushed.stderr);
    let named = format!(
        "builder-tree: {} is held by 463 T150, whose work origin/main now holds: left held - its builder's make builder-done frees it, or make builder-tree-release T=T150 F=463 once that builder has ended\n",
        b2.display()
    );
    assert_eq!(pushed.stderr, named);
    assert!(!pushed.stderr.contains("released"), "{}", pushed.stderr);
    assert!(pool_of(&root)
        .iter()
        .any(|t| t.tree == b2 && t.holder() == "463 T150"));
    // the next handout, r228's, is given another tree
    let next = run(&words(&["take", "T149", "463"]), &root, &e);
    assert_eq!(next.code, 0, "{}", next.stderr);
    assert_ne!(std::path::PathBuf::from(next.stdout.trim()), b2);
    // its own release frees it
    let freed = run(&words(&["release", "T150", "463"]), &root, &e);
    assert!(
        freed.stdout.contains("is free (463 T150 released)"),
        "{}",
        freed.stdout
    );
}
