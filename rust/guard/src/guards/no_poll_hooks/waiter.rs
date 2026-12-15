//! THE CONDITIONAL WAITER IS BACKGROUNDED FOR YOU (477 T397): `make wait-for`, and `make owe` whose `WHEN=` is a condition
//! (`shared::wait_for::parse`), block until their condition holds - their exit is what wakes the session - so in the foreground they
//! would hold the turn until the Bash call's timeout killed them, the wake lost. Like a foreground file wait ([`super::file_wait`]),
//! the call is rewritten to `run_in_background` and told so; a call already in the background passes untouched. A `make owe` with
//! a date or a trigger in words returns at once and is left alone.
// GUARD_EDIT_OK: feature 477 T397 - adding an operation: the conditional waiter backgrounded for you

use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::Ctx;
use crate::protocol::Answer;

/// The notice of the rewrite.
pub(super) const WAITER: &str = "Your conditional wait was backgrounded (run_in_background); a notice wakes you when its condition \
holds, at once if it already does.";

/// A `WHEN=` word's value: double-quoted, single-quoted or bare.
static WHEN: LazyLock<Regex> = LazyLock::new(|| {
    crate::shared::regex::build(r#"(?:^|\s)WHEN=(?:"([^"]*)"|'([^']*)'|(\S+))"#)
        .unwrap_or_else(|e| unreachable!("the waiter's own pattern: {e}"))
});

/// Whether `cmd` gives a `WHEN=` that is a condition, well formed.
fn conditional(cmd: &str) -> bool {
    WHEN.captures_iter(cmd).map_while(Result::ok).any(|c| {
        let text = (1..=3).find_map(|i| c.get(i)).map_or("", |m| m.as_str());
        matches!(crate::shared::wait_for::parse(text), Some(Ok(_)))
    })
}

/// The call backgrounded and told, where it runs the waiter in the foreground; None where it does not.
/// PROCESS: `NO_POLLING.waiter_backgrounded` - A wait the harness tracks is not polled: a sleeping loop is refused, a file wait backgrounded
pub(super) fn backgrounded(cx: &Ctx, ti: &Value) -> Option<Vec<Answer>> {
    if crate::shared::wait::background(ti) {
        return None;
    }
    let targets = crate::shared::make::targets(&cx.cmd);
    let waits = targets.contains("wait-for") || (targets.contains("owe") && conditional(&cx.cmd));
    if !waits {
        return None;
    }
    cx.log("rewrote", "backgrounded-waiter");
    Some(cx.rewrite(None, true, WAITER))
}

#[cfg(test)]
mod tests;
