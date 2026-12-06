//! A PRE-WARM YIELDS TO THE NEXT BUILDER (468 T240): a pool tree's pre-warm now starts at its release too, while the tree is idle,
//! so a handout can find one running. The handout brings the tree to its start, moving HEAD: a pre-warm whose tree's HEAD is no
//! longer the commit it builds for ends once its build in flight is done, and the handout's own pre-warm waits its turn on the
//! tree's `prewarm.lock` for as long as a pre-warm lasts, where it once gave up after a second and started nothing.

use std::time::Duration;

use super::prewarm::{builds, built, git, knobs, moved_tree, since, still_building, until_calls};
use super::prewarm_slow::{Slow, SLOW};
use super::world_with;
use crate::rustc::prewarm::{run, Knobs};

#[test]
fn a_pre_warm_whose_tree_moved_on_ends_once_the_build_in_flight_is_done() {
    let (root, from) = moved_tree("a");
    let world = world_with(&root, SLOW);
    let was = git(&root, &["rev-parse", "HEAD"]);
    let done = std::thread::scope(|s| {
        let slow = Slow::lay(&world);
        let going = s.spawn(|| run(&world, &since(&from), &knobs(60_000)));
        // cargo is in the first crate's build when a handout brings the tree on to another commit: the build is not cut
        until_calls(&world, 1);
        git(
            &root,
            &["commit", "-q", "--allow-empty", "-m", "the handout's start"],
        );
        still_building(&root);
        drop(slow);
        going.join().unwrap()
    });
    let now = git(&root, &["rev-parse", "HEAD"]);
    let said = done.stdout;
    assert!(
        said.contains("prewarm: rust/a - its test build is warm ("),
        "{said}"
    );
    let moved = format!(
        "prewarm: the tree moved from {} to {} (a handout brought it on, or a commit was made) - it builds for a commit no longer there: 1 crate(s) left to it, and 4 lint pass(es) with them\n",
        &was[..10],
        &now[..10]
    );
    assert!(said.contains(&moved), "{said}");
    // the second crate was never asked, and the warm commit stays where it was
    assert_eq!(builds(&world).len(), 1);
    assert_eq!(built(&root), "");
}

#[test]
fn a_pre_warm_waits_its_turn_on_the_tree_s_lock_for_as_long_as_a_pre_warm_lasts() {
    let (root, from) = moved_tree("a");
    let world = world_with(&root, "exit 0");
    let live = Knobs::of(&world);
    assert!((live.lock_s - live.ceiling.as_secs_f64()).abs() < f64::EPSILON);
    // another pre-warm of the tree holds the lock, and lets it go a moment later: this one then builds
    let one = l7r_shared::tool::flock_within(&world.target.join("prewarm.lock"), 30.0).unwrap();
    let done = std::thread::scope(|s| {
        let going = s.spawn(|| run(&world, &since(&from), &knobs(60_000)));
        std::thread::sleep(Duration::from_millis(200));
        drop(one);
        going.join().unwrap()
    });
    assert!(
        done.stdout
            .contains("prewarm: rust/a - its test build is warm ("),
        "{}",
        done.stdout
    );
    assert_eq!(built(&root), git(&root, &["rev-parse", "HEAD"]));
}
