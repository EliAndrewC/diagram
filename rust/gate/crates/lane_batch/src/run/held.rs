// A HOLD'S WAIT IN AN `origin` BATCH (feature 461 T123): the changes a first-pass hold left waiting (T109) are put off by the batch
// step - formed into no batch - while their hold is fresh, and the runner goes on. Until T123 the batch's end stopped the runner,
// so a hand-in arriving after it waited for a `make lane-start`, and every start formed the held change again, to be refused again
// until the task holding it landed (observed 2026-11-28 by reading `batch::form` against T109's wait).
//
// THE RULE: the batch's `landed` line carries the `hold` (`rows`, `held`, `commands`, `attempt`, `main` - `origin/main` as the batch
// ended - `at`, the runner's clock, and `again`, whether an earlier `landed` line held the same changes on the same rows); a waiting
// change the LAST such line holds is put off while `origin/main` stands at its `main` and its recheck is not due
// ([`HOLD_RECHECK_S`], the staged setting's knob, 464 T01: the first pass alone reads whether a row still refuses, and it runs before
// the gate). A landing moves main - the holding task's, by the lane or by hand - so the held change is asked again after it; a hold
// that ends without main moving (the coordinator tree's mark moved) is asked at the recheck. Later hand-ins land past a put-off change: it
// cannot land while its hold stands, and cutting the batch at it stood every later hand-in behind it (the incident of 2026-11-28,
// T123's line). The hold's coordinator line is written once a hold (`again` false): a recheck held again says nothing new and its
// batch's own line is not written where it landed and ejected nothing. Labels: the recheck a GUESS knob (shared); putting the held
// change off rather than cutting at it the algorithmically easier route the record leaves open.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use super::snapshot::HOLD_RECHECK_S;
use super::{git, named, Lane};
use crate::log::HandIn;

// `origin/main` read from the coordinator's tree, as the step and a batch's end read it (no fetch: the lane's pushes and the coordinator's
// own move it).
fn main_of(l: &Lane) -> String {
    git(&l.coordinator_tree(), &["rev-parse", "origin/main"])
        .1
        .trim()
        .to_owned()
}

// The hold's rows, the `make land` commands they name and the attempt's file.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Words {
    pub(super) rows: Vec<String>,
    pub(super) commands: Vec<String>,
    pub(super) attempt: String,
}

// The shas the step puts off (the module's doc): those the last `landed` line holding them holds at today's `origin/main`, its recheck
// not due.
pub(super) fn put_off(l: &Lane, lane: &[Value]) -> BTreeSet<String> {
    off(lane, &main_of(l), (l.now)())
}

// [`put_off`], `origin/main` at `main` and the clock at `now`.
fn off(lane: &[Value], main: &str, now: f64) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut out = BTreeSet::new();
    let holds = lane
        .iter()
        .rev()
        .filter(|x| x["event"] == "landed")
        .filter_map(|x| x.get("hold").filter(|h| h.get("main").is_some()));
    for h in holds {
        let fresh =
            h["main"] == main && h["at"].as_f64().is_some_and(|at| now - at < HOLD_RECHECK_S);
        for sha in h["held"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if seen.insert(sha.to_owned()) && fresh {
                out.insert(sha.to_owned());
            }
        }
    }
    out
}

// The `hold` a batch's `landed` line carries, where a hold left changes waiting; none where none did.
pub(super) fn record(
    l: &Lane,
    lane: &[Value],
    (waited, words): (&[&HandIn], &Words),
) -> Option<Value> {
    if waited.is_empty() {
        return None;
    }
    let Words {
        rows,
        commands,
        attempt,
    } = words;
    let held: Vec<&str> = waited.iter().map(|h| h.commit.as_str()).collect();
    let again = lane
        .iter()
        .filter(|x| x["event"] == "landed")
        .filter_map(|x| x.get("hold"))
        .any(|h| h["rows"] == json!(rows) && h["held"] == json!(held));
    Some(
        json!({"rows": rows, "held": held, "commands": commands, "attempt": attempt, "main": main_of(l), "at": (l.now)(), "again": again}),
    )
}

// The hold's coordinator line, once a hold (the module's doc).
pub(super) fn say(
    l: &Lane,
    id: &str,
    (waited, words): (&[&HandIn], &Words),
    hold: &Value,
) -> Result<(), String> {
    if hold["again"] == true {
        return Ok(());
    }
    let Words {
        rows,
        commands,
        attempt: at,
    } = words;
    let land = if commands.is_empty() {
        String::new()
    } else {
        format!(" ({})", commands.join("; "))
    };
    let minutes = (HOLD_RECHECK_S / 60.0).round();
    // a filing's wait (462 T636) names the filing, not a task's landing: its commands are no `make land`
    let ends = if commands.iter().any(|c| !c.starts_with("make land ")) {
        "the hold ends once the filing it names reaches main - run"
    } else {
        "the hold ends when the task holding it lands, beside them"
    };
    let line = format!("lane: batch {id}: {} left waiting on a hold, not ejected ({}) - {ends}{land}; the runner goes on, forming them again once origin/main moves or after {minutes} minutes: {at}", named(waited), rows.join("; "));
    l.append("owed", &json!({"batch": id, "line": line}))
}

#[cfg(test)]
mod tests;
