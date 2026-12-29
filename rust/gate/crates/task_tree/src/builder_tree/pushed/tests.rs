// A builder's tree whose work - uncommitted or committed - `origin/main` holds is named by the push's `pushed` and by `list`, and
// left held; a tree with no work, or with work main lacks, is named by neither.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};
use karo_text::builder_pool::Tree;

use crate::builder_tree::{run, Env};
use crate::told::{layout_world, Told};
use crate::world::{env, pool_of, words};

// The clone's HEAD on `origin/main`, as a push leaves it.
fn push(root: &Path) {
    git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    crate::world::develops(root);
}

// A pool of four builders with `tasks` of 9001 each holding a tree, the clone pushed: the trees in the tasks' order.
fn holding(tag: &str, tasks: &[&str]) -> (Told, PathBuf, Env, Vec<PathBuf>) {
    let (dir, root) = layout_world(tag);
    let mut e = env(&dir);
    // four builders: the count bounds the trees held
    (e.cap, e.builders) = (4, 4);
    push(&root);
    let take = |t: &&str| {
        let taken = run(&words(&["take", t, "9001"]), &root, &e);
        assert_eq!(taken.code, 0, "{}", taken.stderr);
        PathBuf::from(taken.stdout.trim())
    };
    let trees = tasks.iter().map(take).collect();
    (dir, root, e, trees)
}

// The push's line on `tree`, held by 9001 `task`.
fn named(tree: &Path, task: &str) -> String {
    format!(
        "builder-tree: {} is held by 9001 {task}, whose work develop now holds: left held - its builder's make builder-done frees it, or make builder-tree-release T={task} F=9001 once that builder has ended\n",
        tree.display()
    )
}

#[test]
fn a_push_that_lands_a_held_tree_s_work_names_it_and_the_list_names_it_first() {
    let (_dir, root, e, trees) = holding("pool-pushed", &["T01", "T02"]);
    let (b1, b2) = (&trees[0], &trees[1]);
    // T01's builder stopped short: its work is uncommitted, and the session carries it to the clone by hand
    put(b1, "scripts/a.py", "x = 2\n");
    commit(&root, "scripts/a.py", "x = 2\n");
    // T02's builder committed in its tree, and the session cherry-picked it
    commit(b2, "scripts/b.py", "y = 1\n");
    let sha = git(b2, &["rev-parse", "HEAD"]);
    git(&root, &["cherry-pick", sha.trim()]);
    // before the push nothing is landed, and the list says none
    let before = run(&words(&["pushed"]), &root, &e);
    assert_eq!(
        (before.code, before.stdout.as_str(), before.stderr.as_str()),
        (0, "", "")
    );
    assert!(!run(&words(&["list"]), &root, &e).stdout.contains("LANDED"));
    push(&root);
    let listed = run(&words(&["list"]), &root, &e).stdout;
    let landed = "LANDED - its work is on develop: make builder-tree-release T=T01 F=9001";
    let ok = listed.contains("9001 T01  since")
        && listed.contains(landed)
        && listed.contains("make builder-tree-release T=T02 F=9001");
    assert!(ok, "{listed}");
    let pushed = run(&words(&["pushed"]), &root, &e);
    assert_eq!(pushed.code, 0, "{}", pushed.stderr);
    for (t, b) in [("T01", b1), ("T02", b2)] {
        assert!(pushed.stderr.contains(&named(b, t)), "{}", pushed.stderr);
    }
    let pool = pool_of(&root);
    let mut holders: Vec<String> = pool.iter().map(Tree::holder).collect();
    holders.sort();
    assert_eq!(holders, ["9001 T01", "9001 T02"]);
    // released by hand, nothing more is named
    run(&words(&["release", "T01,T02", "9001"]), &root, &e);
    assert_eq!(run(&words(&["pushed"]), &root, &e).stderr, "");
}

#[test]
fn a_held_tree_with_no_work_or_with_work_main_lacks_is_named_by_neither() {
    let (_dir, root, e, trees) = holding("pool-pushed-lacks", &["T03", "T04"]);
    let b3 = &trees[0];
    // T03's work is not what landed, and T04 has none
    put(b3, "scripts/a.py", "x = 3\n");
    commit(&root, "scripts/a.py", "x = 2\n");
    push(&root);
    let asked = |what: &str| run(&words(&[what]), &root, &e);
    assert!(!asked("list").stdout.contains("LANDED"));
    assert_eq!(asked("pushed").stderr, "");
    // T03's made what landed: named, and T04 still not
    put(b3, "scripts/a.py", "x = 2\n");
    assert_eq!(asked("pushed").stderr, named(b3, "T03"));
    let listed = asked("list").stdout;
    let ok = listed.contains("T=T03 F=9001") && !listed.contains("T=T04");
    assert!(ok, "{listed}");
    assert_eq!(pool_of(&root).iter().filter(|t| !t.free()).count(), 2);
    // origin/main and develop unreadable: nothing said
    for gone in ["refs/remotes/origin/main", "refs/heads/develop"] {
        git(&root, &["update-ref", "-d", gone]);
    }
    let unread = asked("pushed");
    assert_eq!((unread.code, unread.stderr.as_str()), (0, ""));
    assert!(!asked("list").stdout.contains("LANDED"));
}

// A held tree is freed only by its own builder's `make builder-done` or by `make builder-tree-release`. A repair's handout
// applies again a change that `origin/main` may already hold, so its tree reads as landed while its builder still works; freed
// then, it would go to another builder and both hand-ins would be refused. The push names it, releases nothing, and the next
// handout passes it over.
#[test]
fn a_push_landing_a_running_builder_s_work_leaves_its_tree_held_and_never_handed_out() {
    let (dir, root) = layout_world("pool-pushed-live");
    let mut e = env(&dir);
    (e.cap, e.builders) = (4, 4);
    push(&root);
    let taken = run(&words(&["take", "T150", "463"]), &root, &e);
    let b2 = PathBuf::from(taken.stdout.trim());
    // the repair's handout re-applied a change main already holds, uncommitted; its builder is still at work
    put(&b2, "scripts/a.py", "x = 2\n");
    put(&root, "scripts/a.py", "x = 2\n");
    git(&root, &["add", "-A"]);
    git(
        &root,
        &["commit", "-qm", "the change, landed by another route"],
    );
    push(&root);
    let pushed = run(&words(&["pushed"]), &root, &e);
    assert_eq!(pushed.code, 0, "{}", pushed.stderr);
    let named = format!(
        "builder-tree: {} is held by 463 T150, whose work develop now holds: left held - its builder's make builder-done frees it, or make builder-tree-release T=T150 F=463 once that builder has ended\n",
        b2.display()
    );
    assert_eq!(pushed.stderr, named);
    assert!(!pushed.stderr.contains("released"), "{}", pushed.stderr);
    assert!(pool_of(&root)
        .iter()
        .any(|t| t.tree == b2 && t.holder() == "463 T150"));
    // the next handout is given another tree
    let next = run(&words(&["take", "T149", "463"]), &root, &e);
    assert_eq!(next.code, 0, "{}", next.stderr);
    assert_ne!(PathBuf::from(next.stdout.trim()), b2);
    // its own release frees it
    let freed = run(&words(&["release", "T150", "463"]), &root, &e);
    assert!(
        freed.stdout.contains("is free (463 T150 released)"),
        "{}",
        freed.stdout
    );
}
