// The pool rule's per-turn demand retired (477 T633, the GM 2026-12-16 in 477's request, "the per-turn scheduler demand"): the
// coordinator's Stop over a free tree and the policy's pick is no longer held, and neither `SCHED_OK` nor `POOL_IDLE_OK` is read
// at it - the lane's runner briefs the run list, and the watchdog's `pick` wake (`l7r-lane`'s `watchdog::find`) names any other
// pick to an idle session.

use super::{put, stop, world};
use crate::guards::pool_idle_hooks::GUARD;
use crate::protocol::{run, Event};

// GUARD_EDIT_OK: feature 477 T633 - the pool rule's Stop demand retired: a free tree and a READY pick hold no Stop
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_free_tree_and_a_ready_pick_hold_no_stop_and_its_escapes_are_not_read() {
    crate::shared::log::quiet();
    let (_dir, clone) = world("retired", "T3 fix crates=rust/guard files=-\n");
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let ask = |message: &str| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input: stop(message),
        };
        run(&mut event, &[GUARD]).stdout
    };
    // a free tree, a READY entry overlapping nothing in flight, the count unreached: the old Stop's block
    assert_eq!(ask("Two builders are running."), "");
    // the escapes the demand read are words now: a bare one is held no more, nor one over the pick
    assert_eq!(ask("SCHED_OK:"), "");
    assert_eq!(ask("POOL_IDLE_OK:"), "");
    assert_eq!(ask("POOL_IDLE_OK: the count is held for a measurement"), "");
    // an unlisted open task with no queue line, the policy's pick by its brief: nothing held either
    put(&clone.join("specs/451-x/queue.txt"), "");
    assert_eq!(ask("done"), "");
    crate::shared::env::unset("POOL_IDLE_ROOT");
}
