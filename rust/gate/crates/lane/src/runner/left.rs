//! The changes of an open batch still to run (moved out of `runner.rs` at its 1,000-line bar, 477 T485): those its own lines did
//! not eject and a hold-out did not take off its candidate, and `origin/main` does not hold.
//!
//! A HOLD-OUT'S CHANGES ARE NOT RUN AGAIN (477 T485): a `held-out` line's `held` and `built_on` (`run/snapshot/out.rs`'s
//! [`held_all`], a picked copy read as its change) left the batch's candidate as an `eject` line's change did, so a resume of the batch
//! - its fix-up taken (`fixup::poll`), its review's reply, a killed runner's - leaves them out of its `set`. WHY: lane-446's attempt 1
//! held 83e1cadc4a out and 7 changes with it as built on it; its fix-up's resume ran attempt 3 with 10 changes on the ref
//! dd6bb566bc holding 3, the 7's ticks refused and each ejected (r492-r498), and where the run had landed, `Attempt::Pushed` would
//! have named changes whose work main lacks as landed.

use std::collections::BTreeSet;

use crate::log::Batch;
use crate::runner::run::snapshot::held_all;

/// Two names of one commit: equal, or one a prefix of the other (a run's `set` holds short shas).
pub(super) fn same(a: &str, b: &str) -> bool {
    !a.is_empty() && !b.is_empty() && (a.starts_with(b) || b.starts_with(a))
}

/// The changes of `b` still to run: not ejected by its own lines, not held out of its candidate by them, and not among `on_main`
/// (already landed).
#[must_use]
pub fn remaining(b: &Batch, on_main: &BTreeSet<String>) -> Vec<String> {
    let mut gone: Vec<String> = b
        .lines
        .iter()
        .filter(|l| l["event"] == "eject")
        .filter_map(|l| l["change"].as_str())
        .map(str::to_owned)
        .collect();
    gone.extend(held_all(&b.lines, &b.id));
    b.changes
        .iter()
        .filter(|c| !gone.iter().any(|e| same(c, e)))
        .filter(|c| !on_main.iter().any(|m| same(c, m)))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests;
