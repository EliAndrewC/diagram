// The builds that had started and had no further compiler place to take, beneath the table: the `Lack` lines that each call writes at its
// end in the build slots' directory (the rustc crate's `slot/mark.rs`). The table's slot waits are the waits for a first place alone.

use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader};
use std::path::Path;

use karo_os::iso::epoch;
use karo_text::builder_pool::Tree;
use serde_json::Value;

// The file moved aside, then the one written now.
const FILES: [&str; 2] = ["holds.1.jsonl", "holds.jsonl"];

// The line for the calls that ended between the two times of `span`; none where no call wrote one, as before 529 T10.
#[must_use]
pub fn line(slots: &Path, (from, to): (f64, f64)) -> String {
    // the tree each process last took a first token for
    let mut trees: BTreeMap<u64, Tree> = BTreeMap::new();
    let (mut calls, mut all, mut builders) = (0_u32, 0.0, 0.0);
    let files = FILES
        .iter()
        .filter_map(|f| std::fs::File::open(slots.join(f)).ok());
    for text in files.flat_map(|f| BufReader::new(f).lines().map_while(Result::ok)) {
        let Ok(v) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let (pid, at) = (
            v["pid"].as_u64().unwrap_or(0),
            epoch(&whole(v["t0"].as_str().unwrap_or(""))),
        );
        match v["ev"].as_str() {
            Some("Token") => {
                let tree = Tree {
                    tree: v["clone"].as_str().unwrap_or("").into(),
                    feature: String::new(),
                    tasks: Vec::new(),
                    since: String::new(),
                };
                trees.insert(pid, tree);
            }
            Some("Lack") if (from..=to).contains(&at) => {
                let min = v["s"].as_f64().unwrap_or(0.0) / 60.0;
                calls += 1;
                all += min;
                if trees.get(&pid).is_some_and(|t| !t.role()) {
                    builders += min;
                }
            }
            _ => {}
        }
    }
    if calls == 0 {
        return String::new();
    }
    format!("  builds that had started and had no further compiler place to take (529 T10; at most what they waited, and in no slot-wait figure): {all:.1} min over {calls} builds, {builders:.1} of them in builders' trees\n")
}

// A time with its fraction of a second taken off, the form `epoch` reads.
fn whole(t: &str) -> String {
    t.split_once('.')
        .map_or_else(|| t.to_owned(), |(s, _)| format!("{s}Z"))
}

#[cfg(test)]
mod tests;
