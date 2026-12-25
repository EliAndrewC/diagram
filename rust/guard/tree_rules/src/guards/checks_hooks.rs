// `checks-hooks`: each check's launch and return, recorded in the state the freeze and the round rule read, and a held plan section written
// back. It refuses only a call that changed held text, once that text is written back. It calls `handle` in three modes: `after` on a
// `PostToolUse` or `PostToolUseFailure` of a Bash, Write or Edit call (a command that exits non-zero fires the second alone), `launched` on
// a `PostToolUse` of an Agent or a `TaskStop`, `returned` on a `SubagentStop`. A foreground call moved to the background, at its timeout or
// a subagent's 180 s cap, has its one `PostToolUse` at the move and none at its end, so the write-back sees only what the call had changed
// by the move.

use serde_json::Value;

use l7r_base::log;
use l7r_base::session::Session;
use l7r_check_rounds::checks;
use l7r_check_rounds::checks::handle;
use l7r_hooks::protocol::{Answer, Event, Guard};

// The guard.
pub const GUARD: Guard = Guard {
    name: "checks-hooks",
    events: &["PostToolUse", "PostToolUseFailure", "SubagentStop"],
    matcher: "Agent|TaskStop|Bash|Write|Edit|MultiEdit",
    decide,
};

const AFTER_TOOLS: [&str; 4] = ["Bash", "Write", "Edit", "MultiEdit"];

// Whether the clone's plan holds keep a text (`checks::store::holds_path`), read at the call's `cwd`, or, where it names none, at
// the process's own directory. In a test build that is the tree the test names in `PWD`, or none, so no test's call reads a live clone's
// state. The file is streamed to the key, not read whole, because this runs on every Bash call.
fn state_holds_snaps(input: &Value) -> bool {
    checks::state_path(&handle::cwd_of(input))
        .is_some_and(|p| checks::scan::snaps(&checks::store::holds_path(&p)))
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    if event.name == "SubagentStop" {
        let _ = handle::handle("returned", &event.input, None);
        return Vec::new();
    }
    if AFTER_TOOLS.contains(&event.tool()) {
        if !state_holds_snaps(&event.input) {
            return Vec::new();
        }
        // PROCESS: CHECKS_DECIDE_THEN_FREEZE.held_text_restored
        let msg = handle::handle("after", &event.input, None);
        if msg.is_empty() {
            return Vec::new();
        }
        log::fire(
            "checks",
            "blocked",
            &msg,
            "held-text-restored",
            &event.input,
            session,
        );
        return vec![Answer::Refuse(handle::blocked_text(&msg))];
    }
    // a failed Agent or TaskStop call launched and stopped nothing: booked as a launch, it would set a pending hold running with no
    // agent to return it, and the text would stay frozen until the hold timed out
    if event.name == "PostToolUseFailure" {
        return Vec::new();
    }
    let _ = handle::handle("launched", &event.input, None);
    Vec::new()
}

#[cfg(test)]
mod tests;
