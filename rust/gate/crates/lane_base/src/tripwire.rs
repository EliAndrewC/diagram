// The tripwire by task: the same task red again in another batch goes to the round arbiter, not to one more repair.
//
// A red counts against a task only where the lane pins it: an `eject` line of the lane's log whose `why` is in [`PINS`] and whose
// change is a hand-in of that task. A task is known by its feature and its id, since every feature has a `T01`. Nothing else
// pins: not a `conflict`, not the ruling's own ejection (`arbiter`), and not a red set of several changes, for which a halving
// (`karo_gate_lane_batch::halve`) writes no `eject` line. Nor is a rider ever pinned by a halving, a rider being a change that no
// red unit named and that only runs along with the halved set.
//
// Pins are counted by batch. A batch ejects a task at most once, and a runner killed between a repair entry and its `eject` lines
// may write a second line for the same ejection, which must not count as a second pin.
//
// At a task's second pin the runner files no repair. It writes the change's `eject` line with the trigger it waits on and no
// repair, which keeps the hand-in off every batch; a `stop` line naming the batch, the trigger and the changes held; and one owed
// line. It runs `make arbiter-ask SUBJECT=<subject> FILES="<the two attempt files>"` in the lane's tree. Once `make
// arbiter-ruled` records the ruling, the runner's next step files the one repair entry and an `eject` line naming it
// ([`awaiting`]).
//
// - The subject is `lane-<feature>-<task>`, a bundle's tasks joined by `-`. The feature is in it because one batch can ask for
//   two features' tasks of the same id, and the second ask would overwrite the first one's bundle and log. From a third pin on it
//   ends in the pin's number: a ruling binds its trigger, so a third ask under the same one would be refused.
// - The ruling is read in the coordinator's tree, where `make arbiter-ruled` writes it uncommitted. The lane's own tree is reset
//   for every batch.
// - The runner never waits for the ruling, which a session has to dispatch: a later step files the repair. A carried batch stops
//   at the trip, and its other changes read `waiting` and form the next batch. A snapshot batch holds the change out and runs the
//   rest, its `stop` line marked open, and the correctness tier takes the change off `staging` and goes on.
// - The ruling's `eject` line carries `of_batch` and not `batch`. Its batch may have ended at the `stop` line, and every reader
//   of a batch's lines would read a later one naming it as the batch opened again.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::log::{self, HandIn};

// The `why`s of an `eject` line that pin its change's tasks.
pub const PINS: [&str; 3] = ["red", "inferred", "unplaced"];

// A pin: the batch that ejected the task, and its attempt file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    pub batch: String,
    pub attempt: String,
}

// The tasks of the hand-in of `feature` whose commit `change` names, none where no hand-in does.
fn tasks_of<'a>(hand_ins: &'a [HandIn], feature: &str, change: &str) -> &'a [String] {
    hand_ins
        .iter()
        .find(|h| h.feature == feature && log::names(&h.commit, change))
        .map_or(&[], |h| h.tasks.as_slice())
}

// The pins of `task` of `feature` in `lane`, one a batch, in the order written; each attempt read from its `eject` line, else from
// the repair entry the line names (`repairs`, `karo-lane/repairs.jsonl`'s lines).
#[must_use]
pub fn pins(
    lane: &[Value],
    repairs: &[Value],
    hand_ins: &[HandIn],
    feature: &str,
    task: &str,
) -> Vec<Pin> {
    let mut out: Vec<Pin> = Vec::new();
    for l in lane {
        let (Some(batch), Some(change)) = (l["batch"].as_str(), l["change"].as_str()) else {
            continue;
        };
        let pinning = l["event"] == "eject" && PINS.iter().any(|w| l["why"] == *w);
        if !pinning
            || !tasks_of(hand_ins, feature, change)
                .iter()
                .any(|t| t == task)
            || out.iter().any(|p| p.batch == batch)
        {
            continue;
        }
        let of_entry = || {
            repairs
                .iter()
                .find(|r| r["repair"] == l["repair"])
                .and_then(|r| r["attempt"].as_str())
        };
        let attempt = l["attempt"].as_str().or_else(of_entry).unwrap_or_default();
        out.push(Pin {
            batch: batch.to_owned(),
            attempt: attempt.to_owned(),
        });
    }
    out
}

// A task at its second pin or later: the task, its pin's number (2 on), and the pin before this batch's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trip {
    pub task: String,
    pub n: usize,
    pub before: Pin,
}

// The tasks of `tasks` (of `feature`) that batch `batch` pins a second time or later: those with a pin in another batch.
#[must_use]
pub fn trips(
    lane: &[Value],
    repairs: &[Value],
    hand_ins: &[HandIn],
    feature: &str,
    tasks: &[String],
    batch: &str,
) -> Vec<Trip> {
    tasks
        .iter()
        .filter_map(|t| {
            let earlier: Vec<Pin> = pins(lane, repairs, hand_ins, feature, t)
                .into_iter()
                .filter(|p| p.batch != batch)
                .collect();
            Some(Trip {
                task: t.clone(),
                n: earlier.len() + 1,
                before: earlier.last()?.clone(),
            })
        })
        .collect()
}

// The ask's subject for `trips` of `feature`: `lane-<feature>-<task>[-<task>...]`, with `-<n>` from a third pin on.
#[must_use]
pub fn subject(feature: &str, trips: &[Trip]) -> String {
    let tasks: Vec<&str> = trips.iter().map(|t| t.task.as_str()).collect();
    let n = trips.iter().map(|t| t.n).max().unwrap_or(2);
    let pin = if n > 2 {
        format!("-{n}")
    } else {
        String::new()
    };
    format!("lane-{feature}-{}{pin}", tasks.join("-"))
}

// The ask's attempt files: each trip's earlier attempt, then this one's, each once.
#[must_use]
pub fn files(trips: &[Trip], attempt: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for f in trips
        .iter()
        .map(|t| t.before.attempt.as_str())
        .chain([attempt])
    {
        if !f.is_empty() && !out.iter().any(|o| o == f) {
            out.push(f.to_owned());
        }
    }
    out
}

// The bundle `make arbiter-ask` names in its output: the last word ending in `MANIFEST.md`, its backticks dropped.
#[must_use]
pub fn manifest(output: &str) -> Option<String> {
    output
        .split_whitespace()
        .map(|w| w.trim_matches(|c| c == '`' || c == '\'' || c == '"'))
        .rfind(|w| w.ends_with("MANIFEST.md"))
        .map(str::to_owned)
}

// A stopped batch's hold on the arbiter: its `stop` line's batch, trigger, spec directory, tasks and held changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub batch: String,
    pub trigger: String,
    pub spec: String,
    pub tasks: Vec<String>,
    pub changes: Vec<String>,
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

// The holds of `lane` whose ruling's repair is not yet filed: a `stop` line naming a batch and a trigger, with no `eject` line of
// that batch (`of_batch`, `why` `arbiter`) naming a change it holds. The change is asked as well as the batch, because a batch of
// several features stops once for each feature's held task, and the filing of one ruling must leave the other awaited. Where the
// stop line holds no change, or the `eject` line names none, the batch alone decides.
#[must_use]
pub fn awaiting(lane: &[Value]) -> Vec<Held> {
    let filed: BTreeSet<(&str, &str)> = lane
        .iter()
        .filter(|l| l["event"] == "eject" && l["why"] == "arbiter")
        .filter_map(|l| {
            Some((
                l["of_batch"].as_str()?,
                l["change"].as_str().unwrap_or_default(),
            ))
        })
        .collect();
    let done = |batch: &str, held: &[String]| {
        filed.iter().any(|(b, c)| {
            *b == batch && (held.is_empty() || c.is_empty() || held.iter().any(|h| h == c))
        })
    };
    lane.iter()
        .filter(|l| l["event"] == "stop" && l["why"] == "arbiter")
        .filter_map(|l| {
            let batch = l["batch"].as_str()?;
            (!done(batch, &strings(&l["held"]))).then(|| Held {
                batch: batch.to_owned(),
                trigger: l["trigger"].as_str().unwrap_or_default().to_owned(),
                spec: l["spec"].as_str().unwrap_or_default().to_owned(),
                tasks: strings(&l["tasks"]),
                changes: strings(&l["held"]),
            })
        })
        .collect()
}

// A ruling's units, as its repair entry carries them: `<ruling>: <what>`, or the ruling alone where it asks nothing.
#[must_use]
pub fn units(ruling: &Value) -> Vec<String> {
    let said = |k: &str| ruling[k].as_str().unwrap_or_default().trim().to_owned();
    let (r, what) = (said("ruling"), said("what"));
    vec![if what.is_empty() {
        r
    } else {
        format!("{r}: {what}")
    }]
}

#[cfg(test)]
mod tests;
