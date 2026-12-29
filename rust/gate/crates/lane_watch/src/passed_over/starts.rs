// The first start of each task, and which tasks stood in a builder's tree at any moment, from the pool's log (`builder-pool.log`).

use std::collections::{BTreeMap, BTreeSet};

use karo_text::names::is_key;
use serde_json::Value;

use super::past::name;

// The events that free a tree.
const FREED: [&str; 4] = ["release", "hand-release", "done", "withdrawn"];

// The tasks that a row's detail names, `502 T61,T62` or `<batch> 502:T61,503:T4`; a repair (`main r12`) as it is written.
pub fn named(detail: &str) -> Vec<String> {
    let Some((key, list)) = detail.split_once(' ') else {
        return Vec::new();
    };
    if key == "main" {
        return vec![detail.to_owned()];
    }
    list.split(',')
        .filter_map(|word| {
            let (key, id) = word.trim().split_once(':').unwrap_or((key, word.trim()));
            let task = id.starts_with(['S', 'T']) && !id.contains(' ');
            (task && is_key(key)).then(|| name(key, id))
        })
        .collect()
}

// Whether a started thing is an owed repair.
pub fn is_repair(name: &str) -> bool {
    name.starts_with("main ")
}

// A brief: when, and the tasks it started that none had before, with those in other trees at that moment.
#[derive(Debug, Default, PartialEq)]
pub struct Start {
    pub at: f64,
    pub tasks: Vec<String>,
    pub held: BTreeSet<String>,
}

// Every first start of the log, in its order, and each task's.
#[derive(Default)]
pub struct Starts {
    pub all: Vec<Start>,
    pub first: BTreeMap<String, f64>,
}

impl Starts {
    // Read from the log's `text`; `moved` gives a task's name today where it had another.
    pub fn read(text: &str, moved: &BTreeMap<String, String>) -> Self {
        let mut out = Self::default();
        let mut trees: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for line in text.lines() {
            // the few rows wanted, told before the parse: most of the log is another kind
            let freed = FREED
                .iter()
                .any(|e| line.contains(&format!("\"event\":\"{e}\"")));
            if !freed && !line.contains("\"event\":\"brief\"") {
                continue;
            }
            let Ok(row) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let word = |k: &str| row[k].as_str().unwrap_or_default();
            let tree = word("tree").to_owned();
            trees.remove(&tree);
            if freed {
                continue;
            }
            let (at, tasks) = (karo_os::iso::epoch(word("utc")), named(word("detail")));
            let held = trees.values().flatten().cloned().collect();
            let new: Vec<String> = tasks
                .iter()
                .filter(|t| !out.first.contains_key(*t))
                .cloned()
                .collect();
            for task in &tasks {
                for known in [Some(task), moved.get(task)].into_iter().flatten() {
                    out.first.entry(known.clone()).or_insert(at);
                }
            }
            trees.insert(tree, tasks);
            if !new.is_empty() {
                out.all.push(Start {
                    at,
                    tasks: new,
                    held,
                });
            }
        }
        out
    }
}

// Each task's name today by the one it had, from the text of `specs/task-map.tsv`: a move of a move followed to its end.
pub fn moves(map: &str) -> BTreeMap<String, String> {
    let word = |w: &str| {
        let (key, id) = w
            .split_once(' ')
            .unwrap_or((karo_text::names::STANDALONE, w));
        name(key, id)
    };
    let one: BTreeMap<String, String> = map
        .lines()
        .filter_map(|l| {
            let mut cells = l.split('\t');
            Some((word(cells.next()?), word(cells.next()?)))
        })
        .collect();
    let end = |from: &String| {
        let mut to = one.get(from)?;
        // a map that loops ends all the same
        for _ in 0..one.len() {
            let Some(next) = one.get(to) else { break };
            to = next;
        }
        Some((from.clone(), to.clone()))
    };
    one.keys().filter_map(end).collect()
}

#[cfg(test)]
mod tests;
