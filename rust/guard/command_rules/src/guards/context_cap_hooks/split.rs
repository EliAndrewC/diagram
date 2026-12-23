// The builder split: a code builder stops at its stop point and does not run the claims round, the agents that check
// the research claims a change touched, which the coordinating session dispatches itself. That round's agents, replies
// and re-bundles are what fill a builder's context to the cap. The brief says the same
// (`scripts/container/builder/common.md`); this is its backstop.
//
// A code builder is a builder whose brief, the prompt it was dispatched with, holds a line opening `STOP POINT` and
// does not itself open `Run the claims round`: that is the claims round's own dispatch, which may quote a brief. Any
// read that fails passes: a guard that cannot see the brief does not guess it.
//
// What is refused: its `Agent` call of `claims-triage` or `impl-drift`, or a `Workflow` naming either as an
// `agentType`, whose agents no Agent hook sees. Its `Agent` call of any type that is no defined check of its tree is
// refused too ([`spawn`]), a fork, `general-purpose` or a built-in: a builder that splits its work waits for the parts
// in one long turn, and can end with nothing handed in. A defined check passes, since the plan review and a
// `message-check` are its stop point's own steps. The escape is `SPLIT_OK="<reason>"` in the prompt, or in the
// Workflow's input, recorded.

use std::path::Path;

use serde_json::Value;

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::state::field;

// PROCESS: BUILDER_CONTEXT_CAP.stop_point_split
pub(super) const TOKEN: &str = "SPLIT_OK";

// The claims round's agents, which a code builder does not dispatch.
const CLAIMS: [&str; 2] = ["claims-triage", "impl-drift"];

// What the split says of one call of a code builder.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Split {
    // A claims agent dispatched: refused, naming it.
    Refused(String),
    // Escaped by `SPLIT_OK` and its reason.
    Escaped(String),
    // `SPLIT_OK` with no reason: the escape's own refusal.
    NoReason(String),
    // A fork or other sub-agent dispatched: refused, naming its type.
    Spawned(String),
}

// The type of sub-agent an `Agent` (or `Task`) call would start that is no defined check of `tree` (`general-purpose`
// where none is named), and its prompt, which the escape is read from. None for any other call, or a defined check's.
// PROCESS: BUILDER_CONTEXT_CAP.no_sub_agent
pub(super) fn spawn(input: &Value, tree: &Path) -> Option<(String, String)> {
    if !matches!(field(input, "tool_name"), "Agent" | "Task") {
        return None;
    }
    let ti = input.get("tool_input")?;
    let kind = match field(ti, "subagent_type") {
        "" => "general-purpose",
        k => k,
    };
    let defined = super::plain(kind) && l7r_lane::builder_brief::defined_check(tree, kind);
    (!defined).then(|| (kind.to_owned(), field(ti, "prompt").to_owned()))
}

// The claims agent a call dispatches, and the text its escape is read from: an `Agent` call's `subagent_type` and prompt, a
// `Workflow`'s first such `agentType` and its whole input. None for any other call, before anything is read.
pub(super) fn dispatch(input: &Value) -> Option<(String, String)> {
    let ti = input.get("tool_input")?;
    match field(input, "tool_name") {
        "Agent" | "Task" => {
            let kind = field(ti, "subagent_type");
            CLAIMS
                .contains(&kind)
                .then(|| (kind.to_owned(), field(ti, "prompt").to_owned()))
        }
        "Workflow" => typed(ti).map(|k| (k, ti.to_string())),
        _ => None,
    }
}

// The first claims agent a Workflow's input names as an `agentType`: a key of its args (a check-wave's, or a unit's `then` step) or
// a literal in its script (`agentType: "impl-drift"`).
fn typed(v: &Value) -> Option<String> {
    match v {
        Value::Object(o) => o.iter().find_map(|(k, x)| match x {
            Value::String(s) if k == "agentType" && CLAIMS.contains(&s.as_str()) => Some(s.clone()),
            _ => typed(x),
        }),
        Value::Array(a) => a.iter().find_map(typed),
        Value::String(s) => s.split("agentType").skip(1).find_map(|rest| {
            let word = rest
                .trim_start_matches(|c: char| {
                    c.is_whitespace() || matches!(c, ':' | '"' | '\'' | '`' | '\\')
                })
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                .next()
                .unwrap_or_default();
            CLAIMS.contains(&word).then(|| word.to_owned())
        }),
        _ => None,
    }
}

// Whether the builder whose own transcript is `own` is a code builder: its brief holds a line opening `STOP POINT`, and is no
// claims round's. False where the transcript or its first row will not read.
pub(super) fn code_builder(own: &Path) -> bool {
    is_code(&brief(own))
}

// The brief of the builder whose own transcript is `own`.
pub(super) fn brief(own: &Path) -> String {
    l7r_lane::context::brief(own)
}

// Whether `brief` is a code builder's: a line opening `STOP POINT`, and no claims round's.
// PROCESS: BUILDER_CONTEXT_CAP.stop_point_split
pub(super) fn is_code(brief: &str) -> bool {
    !brief.trim_start().starts_with("Run the claims round")
        && l7r_lane::builder_brief::stop_point(brief)
}

// The verdict on a code builder's dispatch of `kind`, its escape read from `text`.
pub(super) fn judge(kind: String, text: &str) -> Split {
    match escape_or_refuse(text, TOKEN) {
        Escape::Escaped(why) => Split::Escaped(why),
        Escape::Refused(_) => Split::NoReason(no_reason()),
        Escape::None => Split::Refused(kind),
    }
}

// `SPLIT_OK` with no reason has its own text: the shared escape's tells the reader to put the reason in a command, and
// this one goes in a prompt.
fn no_reason() -> String {
    format!(
        "\n\u{1b}[1mBLOCKED: {TOKEN} with no reason.\u{1b}[0m Put one in the prompt: {TOKEN}=\"<why this case is legitimate>\"\n\
(two words, eight characters, e.g. \"CI is down\").\n"
    )
}

pub(super) fn refusal(kind: &str) -> String {
    format!(
        "\n\u{1b}[1mBLOCKED: a code builder does not dispatch {kind}; the claims round is the coordinating session's.\u{1b}[0m\n\n\
Your brief's STOP POINT: run `make claims-triage` (mechanical) and stop there. Report what you built and measured, the claim\n\
keys you touched, what `make claims-owed` lists and the exact paths to commit.\n\n\
Escape: {TOKEN}=\"<reason, two words or more>\" in the prompt, recorded in the guard log.\n"
    )
}

pub(super) fn spawn_refusal(kind: &str) -> String {
    format!(
        "\n\u{1b}[1mBLOCKED: a builder does not fork or spawn a sub-agent ({kind}).\u{1b}[0m\n\n\
Run the work here: one `make builder-checks CRATE=\"<crates>\"` takes every crate. A defined check (the plan review,\n\
message-check) is still yours to dispatch.\n\n\
Escape: {TOKEN}=\"<reason, two words or more>\" in the prompt, recorded in the guard log.\n"
    )
}

#[cfg(test)]
mod tests;
