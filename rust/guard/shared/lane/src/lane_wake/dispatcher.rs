// THE RUNNER THAT STARTS THE POOL'S BUILDERS: promotion's (the correctness tier's), which goes on while validation is held or
// switched off.

use std::path::Path;

use super::{CHECK_LOCK, SUPERVISE_CHECK_LOCK};
use karo_lane_facts::runner::lock_held;

// Whether promotion's runner starts them: the `run-dispatch` knob is `runner`.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
#[must_use]
pub fn promotion_dispatches(common: &Path) -> bool {
    crate::tiers::run_dispatches(common)
}

// Whether the runner that starts the builders lives or its supervisor is restarting it.
#[must_use]
pub fn dispatcher_lives(common: &Path) -> bool {
    lock_held(common, CHECK_LOCK) || lock_held(common, SUPERVISE_CHECK_LOCK)
}

#[cfg(test)]
mod tests;
