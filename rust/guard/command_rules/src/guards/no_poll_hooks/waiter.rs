// The conditional waiter is backgrounded for the session. `make wait-for`, and `make owe` whose `WHEN=` is a condition
// (`l7r_lane_facts::wait_cond::parse`), block until their condition holds, and their exit is what wakes the session. In the foreground they
// would hold the turn until the Bash call's timeout killed them, and the wake would be lost. So the call is rewritten to
// `run_in_background` and the session told, as for a foreground file wait (`super::file_wait`); one already in the background passes
// untouched. A `make owe` with a date or a trigger in words returns at once and is left alone.

use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::Ctx;
use l7r_hooks::protocol::Answer;

pub(super) const WAITER: &str = "Your conditional wait was backgrounded (run_in_background); a notice wakes you when its condition \
holds, at once if it already does.";

// A `WHEN=` word's value: double-quoted, single-quoted or bare.
static WHEN: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r#"(?:^|\s)WHEN=(?:"([^"]*)"|'([^']*)'|(\S+))"#)
        .unwrap_or_else(|e| unreachable!("the waiter's own pattern: {e}"))
});

// Whether `cmd` gives a `WHEN=` that is a condition, well formed.
fn conditional(cmd: &str) -> bool {
    WHEN.captures_iter(cmd).map_while(Result::ok).any(|c| {
        let text = (1..=3).find_map(|i| c.get(i)).map_or("", |m| m.as_str());
        matches!(l7r_lane_facts::wait_cond::parse(text), Some(Ok(_)))
    })
}

// The call backgrounded and told, where it runs the waiter in the foreground; None where it does not.
// PROCESS: `NO_POLLING.waiter_backgrounded`
pub(super) fn backgrounded(cx: &Ctx, ti: &Value) -> Option<Vec<Answer>> {
    if l7r_base::wait::background(ti) {
        return None;
    }
    let targets = l7r_base::make::targets(&cx.cmd);
    let waits = targets.contains("wait-for") || (targets.contains("owe") && conditional(&cx.cmd));
    if !waits {
        return None;
    }
    cx.log("rewrote", "backgrounded-waiter");
    Some(cx.rewrite(None, true, WAITER))
}

#[cfg(test)]
mod tests;
