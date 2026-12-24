// PROCESS: `GATE_RUNS_WHOLE_SUITE`
// `gate-hooks`: a command running both `make quick` and `make done` is rewritten to `done` alone, which runs all that
// `quick` does. `GATE_OK` with a reason stands the guard aside.

use serde_json::Value;

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::log::fire;
use l7r_base::make::combine;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_hooks::protocol::{Answer, Event, Guard};

pub const GUARD: Guard = Guard {
    name: "gate-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// What the session is told of a combined command.
// PROCESS: GATE_RUNS_WHOLE_SUITE.quick_folded
const COMBINED: &str =
    "`make quick` was dropped from this command and `make done` runs alone: done is a superset \
(the same lint, format and typecheck, and a strict superset of the tests), so nothing you \
asked has gone unasked. Combined rather than refused because a refusal would have cost a \
model round trip to save one warm quick (4.1 s measured).";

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
        log("rewrote", &shown, "");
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
