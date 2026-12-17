// The wait's three ends, each reached by a test whatever the machine's timing (477 T679)

use std::cell::Cell;
use std::time::Duration;

use super::until;

// A condition true at the first look: no sleep is taken, and the wait answers at once.
#[test]
fn a_thing_already_done_is_answered_at_the_first_look() {
    let looks = Cell::new(0);
    let done = until(Duration::from_secs(5), Duration::from_secs(60), || {
        looks.set(looks.get() + 1);
        true
    });
    assert!(done);
    assert_eq!(looks.get(), 1);
}

// A condition that comes true at the third look: a sleep between each look, and the wait answers true.
#[test]
fn a_thing_done_late_is_looked_at_again_after_each_sleep() {
    let looks = Cell::new(0);
    let done = until(Duration::from_secs(5), Duration::from_millis(1), || {
        looks.set(looks.get() + 1);
        looks.get() == 3
    });
    assert!(done);
    assert_eq!(looks.get(), 3);
}

// A condition never true: the wait ends at its bound, false; a zero bound looks once.
#[test]
fn a_thing_never_done_ends_at_the_bound() {
    let looks = Cell::new(0);
    let done = until(Duration::ZERO, Duration::from_millis(1), || {
        looks.set(looks.get() + 1);
        false
    });
    assert!(!done);
    assert_eq!(looks.get(), 1);
}
