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

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::Path;

use serde_json::Value;

// A tree's holder from a time on: the event's place in the log, when, and who held the tree from then (None: free).
struct Event {
    place: usize,
    at: f64,
    hold: Option<(String, Vec<String>)>,
}

// The pool's log, read once a run: each tree's events, in the log's order. By tree, since every owed pass asks (hundreds a hand-in) and
// the trees are a few dozen where the events are tens of thousands.
pub(super) struct Holds(BTreeMap<String, Vec<Event>>);

// The events that change who holds a tree.
const TAKES: [&str; 4] = ["take", "make", "adopt", "rehold"];
const FREES: [&str; 3] = ["release", "landed", "drop"];

// Whether `line` is one of those events, told by the word after its first `"event"` key and without reading the rest: a `done` line
// runs to tens of kilobytes, and they are most of the log.
fn holds(line: &str) -> bool {
    let word = line.split_once("\"event\"").map_or("", |(_, rest)| {
        rest.trim_start_matches([' ', ':']).trim_start_matches('"')
    });
    let word = word.split('"').next().unwrap_or_default();
    TAKES.contains(&word) || FREES.contains(&word)
}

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
        let mut trees: BTreeMap<String, Vec<Event>> = BTreeMap::new();
        for (place, line) in text.lines().enumerate().filter(|(_, l)| holds(l)) {
            let Ok(e) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let Some(at) = karo_os::iso::parse(&field(&e, "utc")) else {
                continue;
            };
            let hold = TAKES
                .contains(&field(&e, "event").as_str())
                .then(|| hold(&field(&e, "detail")))
                .flatten();
            let event = Event { place, at, hold };
            trees.entry(field(&e, "tree")).or_default().push(event);
        }
        Self(trees)
    }

    // The feature and tasks holding, at `at`, the pool tree `text` names: the last event by then of a tree named there.
    pub(super) fn holder(&self, text: &str, at: f64) -> Option<(String, Vec<String>)> {
        self.0
            .iter()
            .filter(|(tree, _)| names(text, tree))
            .filter_map(|(_, events)| events.iter().rfind(|e| e.at <= at))
            .max_by_key(|e| e.place)?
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
        record["timestamp"].as_str().and_then(karo_os::iso::parse),
        prompt.lines().next().unwrap_or_default().to_owned(),
    )
}

#[cfg(test)]
mod tests;
