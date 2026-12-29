// PROCESS: `GATE_RUNS_WHOLE_SUITE`
// `gate-hooks`: in a command running both `make quick` and `make done`, `quick` is rewritten to `make doc-checks`: `done` skips some of
// quick's text and ident checks and covers the rest. `GATE_OK` with a reason stands the guard aside.

use serde_json::Value;

use karo_base::escape::{escape_or_refuse, Escape};
use karo_base::make::combine;
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::log::fire;
use karo_os::session::Session;

pub const GUARD: Guard = Guard {
    name: "gate-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// What the session is told of a combined command.
// PROCESS: GATE_RUNS_WHOLE_SUITE.quick_folded
const COMBINED: &str =
    "`make quick` became `make doc-checks` in this command: `make done` skips some of quick's text and ident checks, and covers \
the rest of quick.";

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    if event.tool() != "Bash" {
        return Vec::new();
    }
    let ti = event
        .input
        .get("tool_input")
        .cloned()
        .unwrap_or(Value::Null);
    let cmd = field(&ti, "command");
    let log = |kind: &str, detail: &str, rule: &str| {
        fire("gate", kind, detail, rule, &event.input, session);
    };
    let shown: String = cmd.chars().take(200).collect();
    // PROCESS: GATE_RUNS_WHOLE_SUITE.reasoned_escape
    match escape_or_refuse(cmd, "GATE_OK") {
        Escape::Escaped(why) => {
            log("escaped", &why, "gate-ok");
            return Vec::new();
        }
        Escape::Refused(text) => {
            log("blocked", &shown, "GATE_OK-no-reason");
            return vec![Answer::Refuse(text)];
        }
        Escape::None => {}
    }
    // PROCESS: GATE_RUNS_WHOLE_SUITE.quick_folded
    // PROCESS: GATE_RUNS_WHOLE_SUITE.unsure_left_alone
    if let Some(combined) = combine(cmd) {
        log("rewrote", &shown, "quick-folded");
        let mut rewritten = ti.clone();
        rewritten["command"] = Value::String(combined);
        return vec![
            Answer::Rewrite(rewritten),
            Answer::Notice(COMBINED.to_owned()),
        ];
    }
    Vec::new()
}

#[cfg(test)]
mod tests;
