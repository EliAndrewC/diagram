// `checks-hooks` (feature 375 FR-003(b)(c); feature 449 T048, T86): each check's launch and return, recorded in the state the freeze and the round rule read, and a held plan section written back. It never refuses but the
// write-back: `after` on a `PostToolUse` or `PostToolUseFailure` of a Bash, Write or Edit call (451 T78: a command that exits non-zero
// fires the second alone), `launched` on a `PostToolUse` of an Agent or a `TaskStop`, `returned` on a `SubagentStop`. A foreground call
// moved to the background at its timeout or a subagent's 180 s cap has its one `PostToolUse` at the move and none at its end (measured
// 2026-11-21, 451 T78), so the write-back sees what it changed by the move alone.

use serde_json::Value;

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

// Whether the clone's plan holds keep a text (`checks::store::HOLDS`): read at the call's `cwd`, or where it names none at `handle`'s (451 T123: a test
// build's no tree, so no test's call reads a live clone's state). Streamed to the key, not read whole: this runs on every Bash call
// (451 T508, `checks::scan`).
fn state_holds_snaps(input: &Value) -> bool {
    checks::state_path(&handle::cwd_of(input))
        .is_some_and(|p| checks::scan::snaps(&checks::store::holds_path(&p)))
}

fn decide(event: &Event, _session: &Session) -> Vec<Answer> {
    if event.name == "SubagentStop" {
        let _ = handle::handle("returned", &event.input, None);
        return Vec::new();
    }
    if AFTER_TOOLS.contains(&event.tool()) {
        if !state_holds_snaps(&event.input) {
            return Vec::new();
        }
        let msg = handle::handle("after", &event.input, None);
        return if msg.is_empty() {
            Vec::new()
        } else {
            vec![Answer::Refuse(handle::blocked_text(&msg))]
        };
    }
    // a failed Agent or TaskStop call launched and stopped nothing: booked as a launch, it set a pending hold running with no agent
    // to return it, held for half an hour (451 T78, measured red on the suite's fixture)
    if event.name == "PostToolUseFailure" {
        return Vec::new();
    }
    let _ = handle::handle("launched", &event.input, None);
    Vec::new()
}

#[cfg(test)]
mod tests;
