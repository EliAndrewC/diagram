// What a step should take, which its row states beside what it takes: `should`, processor seconds of one run for a change of a few files,
// `should_sum`, the sum it comes from, its parts by name each with its seconds, and `takes`, those it takes today. One that stands far above its sum names, in `task`, the open task that
// goes on with it. The four-hourly look (the `pace` crate's `walk.rs`) sets a finished task's steps against them.
// PROCESS: BUILDER_STEP_WEIGHED.should_stated

use std::path::Path;

use serde_json::Value;

use super::list::{name, out};

// How far the parts may miss their sum, a share of it: each is told to two figures.
// PROCESS: GUESS
const OFF: f64 = 0.05;

// How many times above its sum a step names the task that goes on.
// PROCESS: BUILDER_STEP_WEIGHED.should_stated
const TIMES: f64 = 10.0;

const ASKED: [&str; 3] = ["should", "should_sum", "takes"];

// Whether `r` now allows its step more than `before` did, which wants a reader as more minutes do.
pub(super) fn raised(r: &Value, before: &Value) -> bool {
    let was = before["should"].as_f64();
    was.is_some_and(|was| r["should"].as_f64().is_none_or(|now| now > was))
}

// Whether a task of the id `id` is open in the tree at `root`.
fn open(root: &Path, id: &str) -> bool {
    let word = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '.');
    let file = format!(":(glob)specs/open/**/{id}.md");
    let listed = |f: &str| {
        let said = karo_gate_core::record::repo::git_out(root, &["ls-files", "--", f]);
        said.lines().any(|l| !l.contains("/closed/"))
    };
    word && listed(&file)
}

// What is wrong with the answers of `r`, `before` its row on `develop`. Only a row that is new, brought back, or whose answers here moved is
// asked: a task closed later is the look's to find, and turns nobody's promotion red. A page that builders read takes the model's time and no
// processor's, so its row is asked nothing.
pub(super) fn problem(root: &Path, r: &Value, before: Option<&Value>) -> Option<String> {
    let new = before.is_none_or(out);
    let moved = before.is_some_and(|b| {
        // a row with no sum yet may name the task that is to give it one
        let held = !r["should"].is_null() && r["task"] != b["task"];
        held || ASKED.iter().any(|f| r[f] != b[f])
    });
    let page = name(r) == "brief" || name(r).starts_with("read: ");
    if out(r) || page || !(new || moved) {
        return None;
    }
    let seconds = |f: &str| r[f].as_f64().filter(|s| *s > 0.0);
    let parts = r["should_sum"].as_object().into_iter().flatten();
    // a part with no number in its words has no size
    let sized = |part: &str| part.contains(|c: char| c.is_ascii_digit());
    let parts: Option<Vec<f64>> = parts
        .map(|(p, s)| s.as_f64().filter(|_| sized(p)))
        .collect();
    let sum: f64 = parts.unwrap_or_default().iter().sum();
    let (Some(should), Some(takes), true) = (seconds("should"), seconds("takes"), sum > 0.0) else {
        return Some(format!("{:?} does not say what it should take: give its row \"should\", the processor seconds of one run for a change of a few files, \"should_sum\", the parts they come from ({{\"<each thing read, started, computed or written, with its size and rate>\": <its seconds>}}), and \"takes\", those it takes now (question 10 of docs/process/builder-step-checklist.md)", name(r)));
    };
    if (sum - should).abs() > should * OFF {
        return Some(format!("{:?} says it should take {should} processor seconds, and the parts of its \"should_sum\" come to {sum:.3}: put the sum right", name(r)));
    }
    let task = r["task"].as_str().unwrap_or_default();
    let far = takes >= should * TIMES && !open(root, task);
    far.then(|| format!("{:?} takes {takes} processor seconds, {:.0} times the {should} it should, and its \"task\" names no open task ({task:?}): make it cheap, or file the task that will and name it there", name(r), takes / should))
}
