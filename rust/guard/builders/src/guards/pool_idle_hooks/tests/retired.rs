// The coordinator's Stop over a free tree and the policy's pick is not held, and neither `SCHED_OK` nor `POOL_IDLE_OK` is read at
// it. The lane's runner briefs the run list, and the watchdog's `pick` wake (`l7r-lane`'s `watchdog::find`) names any other pick
// to an idle session.

use super::{put, stop, world};
use crate::guards::pool_idle_hooks::GUARD;
use l7r_hooks::protocol::{run, Event};

// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_free_tree_and_a_ready_pick_hold_no_stop_and_its_escapes_are_not_read() {
    l7r_base::log::quiet();
    let (_dir, clone) = world("retired", "T3 fix crates=rust/guard files=-\n");
    l7r_base::env::set("POOL_IDLE_ROOT", &clone);
    let ask = |message: &str| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input: stop(message),
        };
        run(&mut event, &[GUARD]).stdout
    };
    // A free tree, a READY entry that overlaps nothing in flight, and the count of builders not reached.
    assert_eq!(ask("Two builders are running."), "");
    // The two escape words mean nothing here: a bare one is not held for its missing reason.
    assert_eq!(ask("SCHED_OK:"), "");
    assert_eq!(ask("POOL_IDLE_OK:"), "");
    assert_eq!(ask("POOL_IDLE_OK: the count is held for a measurement"), "");
    // an unlisted open task with no queue line, the policy's pick by its brief: nothing held either
    put(&clone.join("specs/451-x/queue.txt"), "");
    assert_eq!(ask("done"), "");
    l7r_base::env::unset("POOL_IDLE_ROOT");
}
