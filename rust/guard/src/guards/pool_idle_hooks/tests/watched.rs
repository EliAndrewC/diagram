// RED FIRST (477 T494, T488's third part): a running `make watchdog` of the clone - its lock held - is a wake source for the lane
// rule's `Held` block as a lane-wait is (it takes the lane's owed lines past the read mark), and for its `Stalled` block where no
// lane runner lives (its own stall finding's case) - and since 477 T548 where one lives too: it runs the wait's own step, which
// writes the heartbeat each ceiling.
// GUARD_EDIT_OK: feature 477 T548 - one wake-up a session: the watchdog passes the stall a runner alive or not
// GUARD_EDIT_OK: feature 477 T494 - a running watchdog passes the lane rule's Held and runner-less Stalled holds, its cases

use std::path::Path;
use std::time::{Duration, Instant};

use super::{lane_world, stalled_world, stop};
use crate::guards::pool_idle_hooks::{judge_lane, Lane};
use crate::shared::lane_wake::{dir, RUNNER_LOCK, WATCHDOG_LOCK};
use crate::shared::tool::flock_within;

// The lock `name` of the clone's lane held for the returned file's life.
fn hold(clone: &Path, name: &str) -> std::fs::File {
    let lock = dir(&clone.join(".git")).join(name);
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
    // RED FIRST (477 T548): a runner alive, the watchdog still passes it - it runs the wait's own step, which writes the heartbeat
    // each ceiling, so no lane-wait need run beside it
    let _runner = hold(&clone, RUNNER_LOCK);
    assert_eq!(judge_lane(&stop("done"), Some(&clone), &proc), Lane::Quiet);
    // let go by `flock -u`, not the drop alone (461 T14: a forked child keeps a copy of the descriptor)
    assert!(crate::shared::tool::flock(&watch, "-u"));
    drop(watch);
    let again = judge_lane(&stop("done"), Some(&clone), &proc);
    assert!(matches!(again, Lane::Stalled { .. }), "{again:?}");
}

// GUARD_EDIT_OK: feature 477 T560 - a watchdog the Stop's own entry is starting passes the hold once its lock is taken, its case
// RED FIRST (477 T560): the Stop runs the pool-idle check beside the watchdog's restart (477 T515), which takes the lock only once
// started - so the check read the lock free and held the stop with "no watchdog of this clone runs" (twice on 2026-12-15). A
// starter of the clone's watchdog alive, the check waits for the lock; a starter that ends without it leaves the hold.
// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_watchdog_the_stop_is_starting_passes_an_open_batch_once_it_holds_its_lock() {
    let (_dir, clone, proc) = lane_world("starting");
    let argv = "bash\0/diagram/scripts/hooks/l7r-guard.sh\0--watchdog-start\0";
    super::process(&proc, "40", argv, &clone);
    let late = clone.clone();
    let taker = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        let watch = hold(&late, WATCHDOG_LOCK);
        std::thread::sleep(Duration::from_secs(2));
        assert!(crate::shared::tool::flock(&watch, "-u"));
    });
    let said = judge_lane(&stop("The batch runs."), Some(&clone), &proc);
    taker.join().unwrap();
    assert_eq!(said, Lane::Quiet);
    // a starter that ends without the lock (refused, a gate that could not run) holds the stop as before, the wait cut short
    let gone = proc.join("40");
    let ender = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        std::fs::remove_dir_all(gone).unwrap();
    });
    let began = Instant::now();
    let held = judge_lane(&stop("The batch runs."), Some(&clone), &proc);
    ender.join().unwrap();
    assert!(matches!(held, Lane::Held { .. }), "{held:?}");
    assert!(
        began.elapsed() < Duration::from_secs(5),
        "{:?}",
        began.elapsed()
    );
}
