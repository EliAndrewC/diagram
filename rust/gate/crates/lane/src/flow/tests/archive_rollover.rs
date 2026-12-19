// A HAND-IN ACROSS AN ARCHIVE ROLLOVER (477 T717): the base moved under a hand-in, `staging` rolling feature 900's archive over
// into a new part while the builder's work carried a copy at that part's name from an earlier base (2026-12-17, 477 T706's
// hand-in after its base moved four times: its scratch commit carried an earlier base's `plan-done/482-T651-T684.md`). The archive's
// merge rule renumbered `staging`'s part by `git mv` on a path still conflicted (`fatal: conflicted`) and the hand-in stuck, its
// tree left with the archive's conflicts. Now `staging`'s copy is taken before the move: the hand-in commits, `staging`'s part
// renumbered after the work's, the stray copy gone.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{handed, World, SPEC, STAGING};

// Feature 900's archive in `tree` with `task` ticked and folded into a part of its own (the tick's fold), its parts' names.
fn ticked(tree: &std::path::Path, task: &str) -> Vec<String> {
    put(
        tree,
        &format!("{SPEC}/tasks-done.md"),
        &format!("# 900-flow - ticked\n\n- [x] {task} ticked\n"),
    );
    l7r_records::features::archive::fold(&tree.join(SPEC), true).unwrap()
}

#[test]
fn a_hand_in_whose_base_rolled_its_archive_over_commits_with_the_part_renumbered() {
    let w = World::new("flow-hand-in-archive-rollover");
    let filing = w.root.parent().unwrap().join("rollover");
    let at = filing.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    // the base the builder's tree was handed out at: an archive of one part
    ticked(&filing, "T90");
    git(&filing, &["add", "-A"]);
    git(&filing, &["commit", "-qm", "the archive's first part"]);
    let base = git(&filing, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &base]);
    git(&w.tree, &["checkout", "-q", "--detach", &base]);
    // `staging` moves: its archive rolled over into part 002
    let rolled = ticked(&filing, "T91");
    assert_eq!(rolled, ["archive/tasks-done/002-T91-T91.md"]);
    git(&filing, &["add", "-A"]);
    git(&filing, &["commit", "-qm", "the archive rolled over"]);
    let tip = git(&filing, &["rev-parse", "HEAD"]);
    let staged_part = git(&filing, &["show", &format!("HEAD:{SPEC}/{}", rolled[0])]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    // the work carries its own part 002 and a stray copy at `staging`'s part's name, outside its index
    ticked(&w.tree, "T92");
    let stray = format!("{SPEC}/archive/tasks-done/002-T91-T91.md");
    put(&w.tree, &stray, "# a stray copy an earlier base left\n");
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    let listed = git(
        &w.root,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            &tip,
            "--",
            &format!("{SPEC}/archive/tasks-done/"),
        ],
    );
    let names: Vec<&str> = listed
        .lines()
        .map(|l| l.rsplit('/').next().unwrap())
        .collect();
    assert!(names.contains(&"002-T92-T92.md"), "{names:?}");
    assert!(names.contains(&"003-T91-T91.md"), "{names:?}");
    assert!(!names.contains(&"002-T91-T91.md"), "{names:?}");
    let moved = git(
        &w.root,
        &[
            "show",
            &format!("{tip}:{SPEC}/archive/tasks-done/003-T91-T91.md"),
        ],
    );
    assert_eq!(moved, staged_part.replacen("part 2 (", "part 3 (", 1));
}
