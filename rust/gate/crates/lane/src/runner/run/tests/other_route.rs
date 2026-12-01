//! A REFUSED TICK SAID ONCE (feature 465 T18): a hand-in a batch's line names stays the lane's after its done ref goes
//! (`lane_log::on_lane`), so each step asked its tick on main again and wrote the same `owed` line again - 465 T14's "has no
//! report.md" three times on 2026-12-01 between 06:55Z and 07:03Z, each waking `make lane-wait` for nothing it could act on. A
//! refusal is said once; a task `staging` already ticks (the staged setting) is not ticked on main and says nothing: the snapshot
//! carries its tick there.

use super::*;

/// The `owed` lines of the lane's log.
fn owed(w: &World) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == "owed")
        .collect()
}

/// A hand-in of 461 T09 (no box in the world's `tasks.md`, so its tick is refused) pushed to `origin/main` by hand.
fn refused_on_main(w: &World) -> String {
    let one = w.hand_in("461", "T09", "a.txt", "a\n");
    git(&w.clone, &["push", "-q", "origin", &format!("{one}:main")]);
    one
}

/// The same refusal across two polls is one line: the hand-in still the lane's at the second step (its done ref back, as a batch's
/// line keeps 465 T14's), the tick asked again and refused again, nothing said again.
#[test]
fn the_same_refused_tick_across_two_polls_is_one_owed_line() {
    let w = world("lane-other-route-once");
    let one = refused_on_main(&w);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(false));
    assert_eq!(owed(&w).len(), 1, "{:?}", owed(&w));
    git(&w.clone, &["update-ref", "refs/l7r/done/461-T09", &one]);
    assert_eq!(step(&l), Ok(false));
    assert_eq!(owed(&w).len(), 1, "{:?}", owed(&w));
}

/// A task `staging` already ticks, under the staged setting, is no tick owed on main: no `owed` line, main's boxes untouched.
#[test]
fn a_refused_tick_staging_already_ticks_is_not_said() {
    let w = world("lane-other-route-staging");
    put(
        &w.clone,
        "dev/switches.json",
        r#"{"hand-in-base": {"state": "staged"}, "review-tier": {"state": "builder"}}"#,
    );
    let base = git(&w.clone, &["rev-parse", "origin/main"]);
    git(&w.clone, &["update-ref", "refs/heads/develop", &base]);
    // staging: the world's tasks with T09's box, ticked
    let tree = w.dir.path().join("staging-tree");
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &tree.to_string_lossy(),
            &base,
        ],
    );
    let tasks = std::fs::read_to_string(tree.join("specs/461-x/tasks.md")).unwrap();
    put(
        &tree,
        "specs/461-x/tasks.md",
        &format!("{tasks}- [x] T09 nine\n"),
    );
    git(&tree, &["commit", "-qam", "461 T09 ticked on staging"]);
    let staging = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", "refs/heads/staging", &staging]);
    refused_on_main(&w);
    let _ = step(&lane_of(&w));
    assert!(
        owed(&w)
            .iter()
            .all(|x| x["why"] != super::super::other_route::OWED),
        "{:?}",
        owed(&w)
    );
    let boxes = super::landed::main_boxes(&w);
    assert!(!boxes.contains("T09"), "{boxes}");
}
