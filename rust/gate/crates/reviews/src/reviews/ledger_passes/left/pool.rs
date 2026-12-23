// The pool tree a pass was dispatched from ties it to the task that held the tree. A check that a builder runs from its tree often
// names no task in its subject or description, and the builder's task may have no start on record in the landing's clone.
//
// The tree is the one the pass's own subject names, else the one its dispatching agent's brief names on its first line. Its holder
// is read as of the time of the first record in the pass's transcript, from the pool's log (`<git common dir>/builder-pool.log`,
// written by the gate's `task_tree` crate). The log is read and not the registry, because a tree is handed on: the registry says
// who holds it now, and would give an old pass to the tree's next task.
//
// A pass is tied to nothing here where it was made while the tree was free, before the log begins or under a hold naming no
// feature, or where its transcript carries no time.

use std::io::{BufRead, BufReader};
use std::path::Path;

use serde_json::Value;

// One line of the pool's log: the tree, when, and who held it from then (None: free).
struct Event {
    tree: String,
    at: f64,
    hold: Option<(String, Vec<String>)>,
}

// The pool's log, read once a run.
pub(super) struct Holds(Vec<Event>);

// A log line's holder (`451 T285,T286`) as its feature and tasks; None for `free` and for a hold naming no feature.
fn hold(detail: &str) -> Option<(String, Vec<String>)> {
    let (feature, tasks) = detail.split_once(' ')?;
    Some((
        feature.to_owned(),
        tasks.split(',').map(str::to_owned).collect(),
    ))
}

// Does `text` name the tree at `tree` - its path, not a longer name beside it (`<tree>-old`)?
fn names(text: &str, tree: &str) -> bool {
    !tree.is_empty()
        && text.match_indices(tree).any(|(i, _)| {
            !text[i + tree.len()..]
                .starts_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '-'))
        })
}

impl Holds {
    // The log under the git common directory `common`: a line that is not an event with a time is skipped, a missing file is no pool.
    pub(super) fn read(common: &Path) -> Self {
        let text = std::fs::read_to_string(common.join("builder-pool.log")).unwrap_or_default();
        let field = |e: &Value, k: &str| e[k].as_str().unwrap_or_default().to_owned();
        let events = text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter_map(|e| {
                let hold = match field(&e, "event").as_str() {
                    "take" | "make" | "adopt" => hold(&field(&e, "detail")),
                    "release" | "landed" | "drop" => None,
                    _ => return None,
                };
                Some(Event {
                    tree: field(&e, "tree"),
                    at: l7r_base::iso::parse(&field(&e, "utc"))?,
                    hold,
                })
            })
            .collect();
        Self(events)
    }

    // The feature and tasks holding, at `at`, the pool tree `text` names: the last event by then of a tree named there.
    pub(super) fn holder(&self, text: &str, at: f64) -> Option<(String, Vec<String>)> {
        self.0
            .iter()
            .rfind(|e| e.at <= at && names(text, &e.tree))?
            .hold
            .clone()
    }
}

// The first record of a transcript: its time, and the first line of its prompt - `(None, "")` where it has none.
pub(super) fn first_record(transcript: &Path) -> (Option<f64>, String) {
    // its first line alone is read (a builder's transcript runs to megabytes); one that cannot be read is no record
    let mut first = String::new();
    if let Ok(file) = std::fs::File::open(transcript) {
        let _ = BufReader::new(file).read_line(&mut first);
    }
    let record: Value = serde_json::from_str(&first).unwrap_or(Value::Null);
    let content = &record["message"]["content"];
    let prompt = content
        .as_str()
        .or_else(|| content[0]["text"].as_str())
        .unwrap_or_default();
    (
        record["timestamp"].as_str().and_then(l7r_base::iso::parse),
        prompt.lines().next().unwrap_or_default().to_owned(),
    )
}

#[cfg(test)]
mod tests;
