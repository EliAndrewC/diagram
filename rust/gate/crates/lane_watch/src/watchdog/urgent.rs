// PROCESS: `GM_REVIEW_AFTER_LANDING.said_until_answered`
//
// An urgent question of the GM's that no message has put to him for an hour while he is about (`karo_records::gm_questions`): something is
// being lost while it waits, so the watch wakes the session to say it again. Each question is said by one wake an hour at most.

use std::path::Path;

use karo_records::gm_questions::{self as list, Question, Turn};
use serde_json::{json, Value};

use super::Finding;
use crate::locks;

pub const KIND: &str = "gm-urgent";

// The finding at `now`: the urgent questions of the list under `common` unsaid too long, less those that a wake of the watchdog's `log`,
// its lines from a time on, named within that same time. None where the prompt hook has recorded no message of the GM's.
#[must_use]
pub fn found(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    log: &dyn Fn(f64) -> Vec<Value>,
    now: f64,
) -> Option<Finding> {
    let knob = |name, default| locks::knob(env, name, default).unwrap_or(default);
    let turn = Turn {
        his: false,
        back: false,
        since: list::gm_wrote(common)?,
        now,
        back_s: knob("KARO_GM_BACK_S", list::BACK_S),
        urgent_s: knob("KARO_GM_URGENT_S", list::URGENT_S),
    };
    let log = log(now - turn.urgent_s);
    let told: Vec<&Value> = log
        .iter()
        .filter(|l| {
            l["event"] == "wake" && l["t"].as_f64().is_some_and(|t| now - t < turn.urgent_s)
        })
        .filter_map(|l| l["found"].as_array())
        .flatten()
        .filter_map(|f| f["evidence"]["questions"].as_array())
        .flatten()
        .collect();
    let due: Vec<Question> = list::read(common)
        .into_iter()
        .filter(|q| q.status != list::Status::Closed && list::unsaid_too_long(q, &turn))
        .filter(|q| !told.iter().any(|id| **id == q.id))
        .collect();
    if due.is_empty() {
        return None;
    }
    let lines: Vec<String> = due.iter().map(Question::line).collect();
    Some(Finding {
        kind: KIND,
        line: format!(
            "watchdog: urgent for the GM and not said to him for {:.0} minutes or more - put each to him by its id, with the question:\n{}",
            turn.urgent_s / 60.0,
            lines.join("\n")
        ),
        evidence: json!({"questions": due.iter().map(|q| &q.id).collect::<Vec<_>>()}),
    })
}

#[cfg(test)]
mod tests;
