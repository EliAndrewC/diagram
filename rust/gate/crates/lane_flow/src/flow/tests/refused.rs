// A CHECK OF PROMOTION'S THAT ANOTHER RUN'S LOCK REFUSED, THROUGH THE FLOW: T01's hand-in is on `staging`, and the first run of its check is
// refused by a run that still holds the tier's tree. Nothing is searched or put out: the check is asked again once that run has ended, and
// T01's work reaches `develop` in the same step.

use std::cell::Cell;
use std::path::Path;

use karo_gate_core::ci::fixtures::git;

use super::{handed, World, DEVELOP, WORK};

// Asserts RED_CHARGED_TO_ITS_CAUSE.unrun_check_is_no_red.
#[test]
fn a_check_a_lock_refused_puts_out_nothing_and_the_hand_in_is_promoted() {
    let w = World::new("flow-refused");
    handed(&w.hand_in());
    let mut holder = std::process::Command::new("sleep")
        .arg("0.3")
        .spawn()
        .unwrap();
    let (pid, runs) = (holder.id(), Cell::new(0));
    w.promote_saying(&|_: &Path, _: &str| {
        runs.set(runs.get() + 1);
        if runs.get() > 1 {
            return (0, String::new());
        }
        let said = format!("rust-checks: REFUSED - held; stop it (`kill {pid}`) and run again.\n");
        (2, said)
    });
    holder.wait().unwrap();
    assert_eq!(runs.get(), 2);
    let log = crate::log::read(&w.common).to_vec();
    assert!(log.iter().any(|l| l["event"] == "check-refused"));
    assert!(!log.iter().any(|l| l["event"] == "eject"));
    git(&w.root, &["cat-file", "-e", &format!("{DEVELOP}:{WORK}")]);
}
