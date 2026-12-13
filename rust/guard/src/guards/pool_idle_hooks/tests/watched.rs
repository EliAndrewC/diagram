//! RED FIRST (477 T494, T488's third part): a running `make watchdog` of the clone - its lock held - is a wake source for the lane
//! rule's `Held` block as a lane-wait is (it takes the lane's owed lines past the read mark), and for its `Stalled` block where no
//! lane runner lives (its own stall finding's case); with a runner alive the stall still asks the wait, which alone writes the
//! heartbeat each ceiling.
// GUARD_EDIT_OK: feature 477 T494 - a running watchdog passes the lane rule's Held and runner-less Stalled holds, its cases

use std::path::Path;

use super::{lane_world, stalled_world, stop};
use crate::guards::pool_idle_hooks::{judge_lane, Lane};
use crate::shared::lane_wake::{dir, RUNNER_LOCK, WATCHDOG_LOCK};
use crate::shared::tool::flock_within;

/// The lock `name` of the clone's lane held for the returned file's life.
fn hold(clone: &Path, name: &str) -> std::fs::File {
    let lock = dir(&clone.join(".git")).join(name);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    flock_within(&lock, 5.0).unwrap().unwrap()
}

#[test]
fn a_running_watchdog_passes_an_open_batch_as_a_lane_wait_does() {
    let (_dir, clone, proc) = lane_world("watched");
    let held = judge_lane(&stop("The batch runs."), Some(&clone), &proc);
    assert!(matches!(held, Lane::Held { .. }), "{held:?}");
    let _watch = hold(&clone, WATCHDOG_LOCK);
    let said = judge_lane(&stop("The batch runs."), Some(&clone), &proc);
    assert_eq!(said, Lane::Quiet);
}

#[test]
fn a_running_watchdog_passes_a_stall_only_where_no_runner_lives() {
    let (_dir, clone, proc) = stalled_world("watched", Some("2026-11-30T12:26:00Z"));
    let stalled = judge_lane(&stop("done"), Some(&clone), &proc);
    assert!(matches!(stalled, Lane::Stalled { .. }), "{stalled:?}");
    let _watch = hold(&clone, WATCHDOG_LOCK);
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
    // a claim that the runners will wake the session stands while the watchdog runs, as it does while a lane-wait runs
    let claim = "Waiting.\nLANE_WAIT_OK: the runners will wake me when the batch lands";
    assert_eq!(
        judge_lane(&stop(claim), Some(&clone), &proc),
        Lane::Escaped("the runners will wake me when the batch lands".to_owned())
    );
    // a runner alive: the watchdog finds no stall then, so the wait is still asked
    let _runner = hold(&clone, RUNNER_LOCK);
    let again = judge_lane(&stop("done"), Some(&clone), &proc);
    assert!(matches!(again, Lane::Stalled { .. }), "{again:?}");
}
