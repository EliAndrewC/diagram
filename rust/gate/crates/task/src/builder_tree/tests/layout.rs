//! THE POOL IN THE DEVELOP BRANCH LAYOUT (463 T063, step 3 unit T23): once the registry names the coordinator's tree
//! (`/diagram/.worktrees/coordinator`, `l7r_shared::layout`), every tree the pool makes or names is `<checkout>/.worktrees/<role>` as
//! the resolver answers it - a builder's `b<N>`, the lane's `land`, the correctness tier's `check` - and the checkout and the
//! coordinator's tree are no builder's to adopt. Today's shape is the rest of this suite, unchanged.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::git;
use l7r_shared::builder_pool::{self, Tree};

use super::{env, pool_of, words, world};
use crate::builder_tree::run;

/// `world`'s repository as the new layout's checkout: the coordinator's tree made at `.worktrees/coordinator` and named in the
/// registry, `.worktrees/` kept out of the checkout's status. Answers the checkout and the coordinator's tree.
fn layout_world(tag: &str) -> (l7r_shared::tempdir::TempDir, PathBuf, PathBuf) {
    let (dir, root) = world(tag);
    std::fs::create_dir_all(root.join(".git/info")).unwrap();
    std::fs::write(root.join(".git/info/exclude"), ".worktrees/\n").unwrap();
    let coordinator = root.join(".worktrees").join("coordinator");
    worktree(&root, &coordinator);
    let entry = Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    builder_pool::write(&root.join(".git"), &[entry]).unwrap();
    (dir, root, coordinator)
}

fn worktree(root: &Path, tree: &Path) {
    git(
        root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &tree.to_string_lossy(),
            "HEAD",
        ],
    );
}

#[test]
fn a_builder_s_new_tree_is_the_checkout_s_worktrees_b_n() {
    let (dir, root, coordinator) = layout_world("pool-layout-take");
    let e = env(&dir);
    let first = run(&words(&["take", "T01", "9001"]), &coordinator, &e);
    let b1 = root.join(".worktrees").join("b1");
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert_eq!(first.stdout, format!("{}\n", b1.display()));
    assert!(first.stderr.contains("is NEW and held by 9001 T01: COLD"));
    assert!(b1.join(".git").is_file());
    // asked from the checkout itself, the second is b2: the same pool, the coordinator's entry no builder's (nor counted)
    let second = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(
        second.stdout,
        format!("{}\n", root.join(".worktrees").join("b2").display())
    );
    assert!(second.stderr.contains("(2 of 2 now)"), "{}", second.stderr);
    assert_eq!(pool_of(&root).len(), 2);
}

#[test]
fn the_correctness_tier_s_tree_is_the_checkout_s_worktrees_check() {
    let (dir, root, coordinator) = layout_world("pool-layout-check");
    let made = run(&words(&["check"]), &coordinator, &env(&dir));
    assert_eq!(made.code, 0, "{}", made.stderr);
    assert_eq!(
        made.stdout,
        format!("{}\n", root.join(".worktrees").join("check").display())
    );
}

#[test]
fn the_lane_s_tree_is_the_checkout_s_worktrees_land_and_the_knob_s_name_stands_beside_it() {
    let (dir, root, coordinator) = layout_world("pool-layout-lane");
    let e = env(&dir);
    let land = root.join(".worktrees").join("land");
    let asked = run(&words(&["lane"]), &coordinator, &e);
    assert!(
        asked.code == 2
            && asked
                .stderr
                .contains(&format!("make builder-tree-adopt TREE={} ", land.display())),
        "{}",
        asked.stderr
    );
    worktree(&root, &land);
    let adopted = run(
        &words(&["adopt", &land.to_string_lossy()]),
        &coordinator,
        &e,
    );
    assert!(
        adopted.code == 0 && adopted.stdout.contains("as the lane's tree, held by lane"),
        "{}{}",
        adopted.stdout,
        adopted.stderr
    );
    // the knob's name is a tree beside the lane's own: `.worktrees/<name>`
    let e = super::Env {
        lane_tree: "lane-two".to_owned(),
        ..env(&dir)
    };
    let (_dir2, root2, coordinator2) = layout_world("pool-layout-lane-knob");
    let asked = run(&words(&["lane"]), &coordinator2, &e);
    assert!(
        asked.stderr.contains(&format!(
            "TREE={} ",
            root2.join(".worktrees").join("lane-two").display()
        )),
        "{}",
        asked.stderr
    );
}

#[test]
fn the_checkout_the_coordinator_s_tree_and_the_tools_trees_are_no_builder_s_to_adopt() {
    let (dir, root, coordinator) = layout_world("pool-layout-adopt");
    let e = env(&dir);
    let trees = root.join(".worktrees");
    for role in ["review", "tooling", "check", "t269"] {
        worktree(&root, &trees.join(role));
    }
    for not in [
        root.clone(),
        coordinator.clone(),
        trees.join("review"),
        trees.join("tooling"),
        trees.join("check"),
    ] {
        let said = run(&words(&["adopt", &not.to_string_lossy()]), &coordinator, &e);
        assert!(
            said.code == 2 && said.stderr.contains("is not a builder's worktree"),
            "{}: {}",
            not.display(),
            said.stderr
        );
    }
    let old = trees.join("t269");
    let held = run(
        &words(&["adopt", &old.to_string_lossy(), "T285", "451"]),
        &coordinator,
        &e,
    );
    assert_eq!(held.code, 0, "{}", held.stderr);
    assert!(held
        .stdout
        .contains("joins the pool under its own name (451 T285)"));
}
