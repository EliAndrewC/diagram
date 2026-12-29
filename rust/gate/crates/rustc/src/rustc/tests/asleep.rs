// A step that the machine slept through: what its line and the run's output say of it.

use std::path::Path;
use std::time::Duration;

use karo_event_log::guards::event_log_hooks::{began, phase_row};

// Catches a step the machine slept through whose line or output says nothing of it, so that it reads as a build that hung; and an awake
// step told as slept.
// Asserts GATE_TIME_ATTRIBUTED.suspend_told.
#[test]
fn a_step_the_machine_slept_through_says_so() {
    let from = began();
    let line = |secs: u64| {
        let to = from + Duration::from_secs(secs);
        phase_row(
            "rust",
            "build",
            (from, to),
            0,
            "m",
            Path::new("/nonexistent"),
        )
    };
    let said = super::super::phase::suspended("build", &line(2797)).unwrap();
    assert!(said.contains("suspended for 46 min"), "{said}");
    assert!(said.contains("this build step"), "{said}");
    assert_eq!(super::super::phase::suspended("build", &line(0)), None);
}
