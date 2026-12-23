// WHICH RUNNER STARTS THE POOL'S BUILDERS, asked here alone: where hand-ins land on `staging`, promotion's (the correctness tier's),
// which goes on while validation is held or switched off; at any other base there is no promotion and the lane's runner does.

// GUARD_EDIT_OK: feature 511 T23 - adding an operation, which of the two runners starts the builders

use std::path::Path;

use super::{lock_held, runner_or_restart, CHECK_LOCK, SUPERVISE_CHECK_LOCK};

// Whether promotion's runner starts them: the hand-in base is `staged` and the `run-dispatch` knob `runner`.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
#[must_use]
pub fn promotion_dispatches(common: &Path) -> bool {
    in_promotion(common) && crate::tiers::run_dispatches(common)
}

// Whether the pool's builders are promotion's runner's to look after, whatever the `run-dispatch` knob says.
#[must_use]
pub fn in_promotion(common: &Path) -> bool {
    crate::tiers::hand_in_base(common) == Ok(l7r_base::builder_pool::Base::Staged)
}

// Whether the runner that starts the builders lives or its supervisor is restarting it, as [`runner_or_restart`] asks of the lane's.
#[must_use]
pub fn dispatcher_lives(common: &Path) -> bool {
    if in_promotion(common) {
        return lock_held(common, CHECK_LOCK) || lock_held(common, SUPERVISE_CHECK_LOCK);
    }
    runner_or_restart(common)
}

#[cfg(test)]
mod tests;
