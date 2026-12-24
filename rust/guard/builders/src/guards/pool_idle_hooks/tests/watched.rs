// A running `make watchdog` of the clone, its lock held, is a wake source for the lane rule's `Held` and `Stalled` blocks as a
// lane-wait is, a lane runner alive or not. It takes the wait's own steps: the lane's owed lines past the read mark, and the
// heartbeat written each ceiling.

use std::path::Path;

use super::{lane_world, stalled_world, stop};
use crate::guards::pool_idle_hooks::{judge_lane, Lane};
use l7r_base::names::lane_dir;
use l7r_base::tool::flock_within;
use l7r_lane::lane_wake::WATCHDOG_LOCK;
use l7r_lane_facts::runner::RUNNER_LOCK;

// The lock `name` of the clone's lane held for the returned file's life.
fn hold(clone: &Path, name: &str) -> std::fs::File {
    let lock = lane_dir(&clone.join(".git")).join(name);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    flock_within(&lock, 5.0).unwrap().unwrap()
}

// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_running_watchdog_passes_an_open_batch_as_a_lane_wait_does() {
    let (_dir, clone, proc) = lane_world("watched");
    let held = judge_lane(&stop("The batch runs."), Some(&clone), &proc);
    assert!(matches!(held, Lane::Held { .. }), "{held:?}");
    let _watch = hold(&clone, WATCHDOG_LOCK);
    let said = judge_lane(&stop("The batch runs."), Some(&clone), &proc);
    assert_eq!(said, Lane::Quiet);
}

// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_running_watchdog_passes_a_stall_a_runner_alive_or_not() {
    let (_dir, clone, proc) = stalled_world("watched", Some("2026-11-30T12:26:00Z"));
    let stalled = judge_lane(&stop("done"), Some(&clone), &proc);
    assert!(matches!(stalled, Lane::Stalled { .. }), "{stalled:?}");
    let watch = hold(&clone, WATCHDOG_LOCK);
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
    // a claim that the runners will wake the session stands while the watchdog runs, as it does while a lane-wait runs
    let claim = "Waiting.\nLANE_WAIT_OK: the runners will wake me when the batch lands";
    assert_eq!(
        judge_lane(&stop(claim), Some(&clone), &proc),
        Lane::Escaped("the runners will wake me when the batch lands".to_owned())
    );
    // A runner alive: the watchdog still passes it, since it writes the heartbeat each ceiling itself.
    let _runner = hold(&clone, RUNNER_LOCK);
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
    // Let go by `flock -u`, not by the drop alone: a forked child keeps a copy of the descriptor.
    assert!(l7r_base::tool::flock(&watch, "-u"));
    drop(watch);
    let again = judge_lane(&stop("done"), Some(&clone), &proc);
    assert!(matches!(again, Lane::Stalled { .. }), "{again:?}");
}

// The Stop runs the pool-idle check beside the watchdog's restart, which takes the lock only once started, so the check can read
// the lock free. A starter of the clone's watchdog alive passes the stop at once; its lock taken passes it; with neither, the
// hold stands.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_watchdog_the_stop_is_starting_passes_an_open_batch_once_it_holds_its_lock() {
    let (_dir, clone, proc) = lane_world("starting");
    let argv = "bash\0/diagram/scripts/hooks/l7r-guard.sh\0--watchdog-start\0";
    super::process(&proc, "40", argv, &clone);
    // The turn end's check waits no time for the lock: its bound, not a clock, which a loaded machine moves.
    assert_eq!(super::super::starting::START_WAIT_S.to_bits(), 0);
    assert_eq!(
        judge_lane(&stop("The batch runs."), Some(&clone), &proc),
        Lane::Quiet
    );
    // the starter gone with its lock taken: the running watchdog passes it
    std::fs::remove_dir_all(proc.join("40")).unwrap();
    let watch = hold(&clone, WATCHDOG_LOCK);
    assert_eq!(
        judge_lane(&stop("The batch runs."), Some(&clone), &proc),
        Lane::Quiet
    );
    // Neither a starter nor the lock: the stop is held.
    assert!(l7r_base::tool::flock(&watch, "-u"));
    drop(watch);
    let held = judge_lane(&stop("The batch runs."), Some(&clone), &proc);
    assert!(matches!(held, Lane::Held { .. }), "{held:?}");
}
