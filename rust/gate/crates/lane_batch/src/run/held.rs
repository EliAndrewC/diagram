// A hold's wait in a batch of the `origin` mode. The changes that a first-pass hold left waiting are put off by the batch step,
// which forms no batch of them while their hold is fresh, and the runner goes on with the later hand-ins. Without that the runner
// would form the held change again at once and be refused again until the task holding it landed.
//
// A batch that a hold touched writes its `landed` line with a `hold`: its `rows`, the changes `held`, the `commands` it names, the
// `attempt`, `main` (`origin/main` as the batch ended), `at` (the runner's clock) and `again` (whether an earlier `landed` line
// held the same changes on the same rows). A waiting change is put off by the last such line that holds it, while `origin/main`
// stands at its `main` and less than [`HOLD_RECHECK_S`] has passed. A landing moves main, so the held change is asked again after
// it. A hold can also end with main unmoved, and only the first pass can tell, so the change is asked again at the recheck too;
// the first pass runs before the gate, so asking is cheap.
//
// Later hand-ins land past a change that is put off: it cannot land while its hold stands, and a batch cut at it would leave every
// later hand-in standing behind it. The hold's line to the coordinator is written once a hold, where `again` is false: a recheck
// that is held again says nothing new.
//
// Putting the held change off, and not cutting the batch at it, is the algorithmically easier of the two routes.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use super::snapshot_base::HOLD_RECHECK_S;
use super::{git, named, Lane};
use crate::log::HandIn;

// `origin/main` as the coordinator's tree has it. Nothing is fetched: the lane's own pushes and the coordinator's move it.
fn main_of(l: &Lane) -> String {
    git(&l.coordinator_tree(), &["rev-parse", "origin/main"])
        .1
        .trim()
        .to_owned()
}

// A hold's rows, the commands they name and the attempt's file.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Words {
    pub rows: Vec<String>,
    pub commands: Vec<String>,
    pub attempt: String,
}

// The shas the step puts off (the file's opening comment): those that the last `landed` line holding them holds at today's
// `origin/main`, its recheck not yet due.
#[must_use]
pub fn put_off(l: &Lane, lane: &[Value]) -> BTreeSet<String> {
    off(lane, &main_of(l), (l.now)())
}

// [`put_off`], with `origin/main` at `main` and the clock at `now`.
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

// The `hold` that a batch's `landed` line carries; none where no change was left waiting.
#[must_use]
pub fn record(l: &Lane, lane: &[Value], (waited, words): (&[&HandIn], &Words)) -> Option<Value> {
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

// The hold's line to the coordinator, written once a hold.
pub fn say(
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
    // a hold that waits on a filing names other commands than `make land`, and ends with the filing and not with a task's landing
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
