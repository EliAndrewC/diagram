//! A PRE-WARM CUT SHORT KEEPS WHAT IT BUILT (468 T237): each build that ended green is kept as warm at the commit it built for
//! (`prewarm-jobs`, the tree's own git directory), so the next pre-warm from the same base asks only what is left and the tree's
//! warm commit advances once nothing is. Before it, b3 to b6 counted 35 crates moved since 454d97c622 on every handout from
//! 2026-12-02 and each pre-warm was cut short by its builder's own run, so none ever advanced.

use std::path::Path;

use super::prewarm::{builds, built, git, knobs, moved_tree, since, still_building, until_calls};
use super::prewarm_slow::{Slow, SLOW};
use super::runlock::{me, stage};
use super::{world_with, World};
use crate::rustc::prewarm::run;
use crate::rustc::runlock::RECORD;

/// The tree's record of the builds warm at a commit, empty where none is kept.
fn jobs(root: &Path) -> String {
    std::fs::read_to_string(root.join(".git/prewarm-jobs")).unwrap_or_default()
}

/// A pre-warm from `from` that a real run in the tree ends once `rust/a`'s test build, its first, is done; the run then gone.
fn cut_after_first(world: &World, root: &Path, from: &str) {
    let done = std::thread::scope(|s| {
        let slow = Slow::lay(world);
        let going = s.spawn(|| run(world, &since(from), &knobs(60_000)));
        until_calls(world, 1);
        stage(&world.target, 4242, me().start);
        still_building(root);
        drop(slow);
        going.join().unwrap()
    });
    std::fs::remove_file(world.target.join(RECORD)).unwrap();
    assert!(
        done.stdout.contains("1 crate(s) left to it"),
        "{}",
        done.stdout
    );
}

#[test]
fn a_pre_warm_a_run_cut_short_keeps_what_it_built_and_the_next_asks_only_the_rest() {
    let (root, from) = moved_tree("a");
    let world = world_with(&root, SLOW);
    let head = git(&root, &["rev-parse", "HEAD"]);
    cut_after_first(&world, &root, &from);
    assert_eq!(built(&root), "");
    assert_eq!(jobs(&root), format!("{head}\trust/a\ttest\n"));
    // the next handout measures from the same base: `a`'s test build is warm at this commit and is not asked again
    let done = run(&world, &since(&from), &knobs(60_000));
    assert!(
        done.stdout.contains(
            "prewarm: 1 build(s) warm at this commit from an earlier pre-warm, not asked again\n"
        ),
        "{}",
        done.stdout
    );
    let b = root.join("rust/b/Cargo.toml");
    assert_eq!(builds(&world).len(), 2, "{:?}", builds(&world));
    assert!(builds(&world)[1].ends_with(&b.display().to_string()));
    // nothing left: the tree's warm commit advances, and the record it no longer needs goes
    assert_eq!(built(&root), head);
    assert_eq!(jobs(&root), "");
}

#[test]
fn a_build_kept_warm_is_asked_again_once_its_crate_moved_or_its_commit_is_unknown() {
    let (root, from) = moved_tree("a");
    let world = world_with(&root, SLOW);
    cut_after_first(&world, &root, &from);
    // `a` moved again since the commit its build was kept warm at: asked again, beside `b`
    std::fs::write(root.join("rust/a/src/lib.rs"), "//! z\n").unwrap();
    git(&root, &["commit", "-qam", "three"]);
    let done = run(&world, &since(&from), &knobs(60_000));
    assert!(!done.stdout.contains("not asked again"), "{}", done.stdout);
    assert_eq!(builds(&world).len(), 3, "{:?}", builds(&world));
    // a commit git does not hold is no evidence of a warm build
    let (root, from) = moved_tree("a");
    let world = world_with(&root, "exit 0");
    std::fs::write(
        root.join(".git/prewarm-jobs"),
        format!("{}\trust/a\ttest\n", "0".repeat(40)),
    )
    .unwrap();
    let done = run(&world, &since(&from), &knobs(60_000));
    assert!(!done.stdout.contains("not asked again"), "{}", done.stdout);
    assert_eq!(builds(&world).len(), 2, "{:?}", builds(&world));
}
