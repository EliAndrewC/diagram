// The conditional waiter is backgrounded for the session. `make wait-for` blocks until its condition holds
// (`karo_lane_facts::wait_cond::parse`), and its exit is what wakes the session. In the foreground it would hold the turn until the Bash
// call's timeout killed it, and the wake would be lost. So the call is rewritten to `run_in_background` and the session told, as for a
// foreground file wait (`super::file_wait`); one already in the background passes untouched. `make owe` waits on nothing.

use serde_json::Value;

use super::Ctx;
use karo_hooks::protocol::Answer;

pub(super) const WAITER: &str = "Your conditional wait was backgrounded (run_in_background); a notice wakes you when its condition \
holds, at once if it already does.";

// The call backgrounded and told, where it runs the waiter in the foreground; None where it does not.
// PROCESS: `NO_POLLING.waiter_backgrounded`
pub(super) fn backgrounded(cx: &Ctx, ti: &Value) -> Option<Vec<Answer>> {
    if karo_base::wait::background(ti) {
        return None;
    }
    if !karo_base::make::targets(&cx.cmd).contains("wait-for") {
        return None;
    }
    cx.log("rewrote", "backgrounded-waiter");
    Some(cx.rewrite(None, true, WAITER))
}

#[cfg(test)]
mod tests;
