//! A FREE TREE'S PARKED WORK PINNED, THEN TAKEN (470 T28): a released tree left holding uncommitted work no longer refuses the
//! handout - the work, a newly added file among it, is committed to `refs/l7r/keep/<holder>-parked` (a second park under one holder
//! `-parked-2`) and the tree is taken clean.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{common_of, env, layout_world, words};
use crate::builder_tree::run;

#[test]
fn a_free_tree_s_parked_work_is_pinned_to_a_keep_ref_and_the_tree_taken() {
    // RED FIRST (t271, 472 T23, 2026-12-02): the handout refused outright, and the session pinned the work by hand through a scratch
    // index, `git stash create` having refused on the newly added file
    let (dir, root) = layout_world("pool-pin");
    let e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    run(&words(&["take", "T01", "9001"]), &root, &e);
    put(&b1, "scripts/new.py", "parked\n");
    git(&b1, &["add", "scripts/new.py"]);
    put(&b1, "scripts/w.py", "untracked\n");
    run(&words(&["release", "T01", "9001"]), &root, &e);
    let taken = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(taken.code, 0, "{}", taken.stderr);
    let kept = git(&root, &["rev-parse", "refs/l7r/keep/9001-T01-parked"]);
    assert!(
        taken.stderr.contains(&format!(
            "builder-tree: {} was free and held by 9001 T01's uncommitted work as released (scripts/new.py, scripts/w.py): kept at refs/l7r/keep/9001-T01-parked ({}), `git checkout refs/l7r/keep/9001-T01-parked -- .` brings it back (470 T28)\n",
            b1.display(),
            &kept[..10]
        )),
        "{}",
        taken.stderr
    );
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
    assert_eq!(
        git(
            &root,
            &["show", "refs/l7r/keep/9001-T01-parked:scripts/new.py"]
        ),
        "parked"
    );
    assert_eq!(
        git(
            &root,
            &["show", "refs/l7r/keep/9001-T01-parked:scripts/w.py"]
        ),
        "untracked"
    );
    assert!(
        std::fs::read_to_string(common_of(&root).join("builder-pool.log"))
            .unwrap()
            .contains("\"event\":\"pin\"")
    );
    // parked again under the same holder: a second ref, the first kept as it was
    run(&words(&["release", "T02", "9001"]), &root, &e);
    run(&words(&["take", "T01", "9001"]), &root, &e);
    put(&b1, "scripts/x.py", "again\n");
    run(&words(&["release", "T01", "9001"]), &root, &e);
    let again = run(&words(&["take", "T03", "9001"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(
        again
            .stderr
            .contains("kept at refs/l7r/keep/9001-T01-parked-2 ("),
        "{}",
        again.stderr
    );
    assert_eq!(
        git(
            &root,
            &["show", "refs/l7r/keep/9001-T01-parked-2:scripts/x.py"]
        ),
        "again"
    );
    assert_eq!(
        git(&root, &["rev-parse", "refs/l7r/keep/9001-T01-parked"]),
        kept
    );
}

#[test]
fn a_pin_that_cannot_write_its_ref_refuses_as_before_saying_why() {
    let (dir, root) = layout_world("pool-pin-refused");
    let e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    run(&words(&["take", "T01", "9001"]), &root, &e);
    put(&b1, "scripts/w.py", "untracked\n");
    run(&words(&["release", "T01", "9001"]), &root, &e);
    // a file where the keep refs' directory goes: no ref can be written under it
    put(&common_of(&root), "refs/l7r/keep", "");
    let held = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(held.code, 2);
    assert!(
        held.stderr.contains("is free and held by uncommitted work that is not in the clone's HEAD: scripts/w.py (not pinned: git update-ref exited")
            && held.stderr.contains("DISCARD="),
        "{}",
        held.stderr
    );
    assert_eq!(git(&b1, &["status", "--porcelain"]), "?? scripts/w.py");
    assert!(!dir.join("repo/.worktrees/b2").exists());
}
