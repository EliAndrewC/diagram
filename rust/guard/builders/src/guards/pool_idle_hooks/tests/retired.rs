// The coordinator's Stop over a free tree and the policy's pick is not held, and neither `SCHED_OK` nor `POOL_IDLE_OK` is read at
// it. The lane's runner briefs the run list, and the watchdog's `pick` wake (`karo-lane`'s `watchdog::find`) names any other pick
// to an idle session.

use super::{stop, world};
use crate::guards::pool_idle_hooks::GUARD;
use karo_hooks::protocol::{run, Event};

// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn a_free_tree_and_a_ready_pick_hold_no_stop_and_its_escapes_are_not_read() {
    karo_os::log::quiet();
    let (_dir, clone) = world("retired", super::OPEN_SPEC);
    karo_text::env::set("POOL_IDLE_ROOT", &clone);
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
    karo_text::env::unset("POOL_IDLE_ROOT");
}
