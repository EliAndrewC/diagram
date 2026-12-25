// THE STEPS OF A BUILDER'S REPORT THAT THE RUNNER TAKES ITSELF. A builder may end with one thing left that it may not do and that asks
// no judgment: a tick, a held tree freed, a task for a light tree that needs a Rust builder. Each such item of its FOR THE SESSION
// field opens with [`RUNNER`] and is the step's own words and nothing else ([`of`]). The runner takes it at the builder's end ([`take`]),
// and only one that it could not take is put to the session, with why.
//
// A command is made again from its own arguments, each of a form that means nothing to a shell or to make, so that no other words of
// a report are ever run. An escape (`RELEASE_OK=`, `PLAN_REVIEW_OK=`) is no part of a step: what a command refuses is the session's.
//
// A light task whose hand-in was turned back needs no item: the hand-in has made it a Rust builder's already ([`turned_back`]).

use std::path::Path;

use l7r_queue::builder_queue::light::BACK;
use serde_json::{json, Value};

use super::{asks, launch, started_at};
use crate::dispatch::builder::FIELD;

// How an item opens that names a step of the runner's.
// PROCESS: `COORDINATOR_KEPT_AWAKE.runner_takes_step`
pub const RUNNER: &str = "RUNNER:";
// The step that gives a light tree's task to a Rust builder.
pub const RUST: &str = "a Rust builder takes it";

// One step.
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    // A `make` command, as it is run.
    Make(String),
    // [`RUST`].
    Rust,
}

// The step that `words`, what follows [`RUNNER`], name; none where they name no such step or say anything beside it.
#[must_use]
pub fn of(words: &str) -> Option<Step> {
    let words = words.trim().trim_matches('`').trim();
    if words == RUST {
        return Some(Step::Rust);
    }
    let (head, note) = match words.split_once(" NOTE=\"") {
        Some((h, n)) => (h, Some(n.strip_suffix('"')?)),
        None => (words, None),
    };
    let mut named = head.strip_prefix("make ")?.split_whitespace();
    let target = named.next()?;
    let (mut feature, mut task) = (None, None);
    for arg in named {
        let (key, value) = arg.split_once('=')?;
        let slot = match key {
            "F" => &mut feature,
            "T" => &mut task,
            _ => return None,
        };
        let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | ',' | '.');
        if value.is_empty() || !value.chars().all(plain) || slot.replace(value).is_some() {
            return None;
        }
    }
    let (f, t) = (feature?, task?);
    match (target, note) {
        ("builder-tree-release", None) => Some(Step::Make(format!("make {target} T={t} F={f}"))),
        ("tick", Some(n)) if !n.trim().is_empty() && !n.contains(['"', '$', '`', '\\', '\n']) => {
            Some(Step::Make(format!(
                "make {target} F={f} T={t} NOTE=\"{n}\""
            )))
        }
        _ => None,
    }
}

// What the ended builder of dispatch line `d` still owes the session by its report `text` once the runner has taken the steps it names,
// and whether its task is a Rust builder's now, turned back by its hand-in or by a step.
pub(super) fn taken(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    d: &Value,
    text: Option<&str>,
) -> (Option<String>, bool) {
    let mut step = |s: &str| Some(take(common, env, now, d, s));
    let owed = asks::owed(text, turned_back(common, d), &mut step);
    (owed, turned_back(common, d))
}

// Takes the step that `words` name for the ended builder of dispatch line `d`.
//
// # Errors
//
// Why it was not taken: no step of the runner's, or the command's own refusal.
pub fn take(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    d: &Value,
    words: &str,
) -> Result<(), String> {
    match of(words) {
        None => Err("no step the runner takes".to_owned()),
        Some(Step::Make(hand)) => launch::release(common, env, &hand),
        Some(Step::Rust) => rust(common, now, d),
    }
}

// The task of dispatch line `d` made a Rust builder's, by the line of the pool's log that a turned-back hand-in writes, with no work kept.
fn rust(common: &Path, now: &str, d: &Value) -> Result<(), String> {
    let name = d["task"].as_str().unwrap_or_default();
    let tree = d[FIELD].as_str().unwrap_or_default();
    if !l7r_base::builder_pool::is_light(Path::new(tree)) {
        return Err(format!("{tree} is no light tree"));
    }
    let (feature, tasks) = name.split_once(' ').ok_or("its task is not named")?;
    let tasks: Vec<&str> = tasks.split(',').collect();
    let line = json!({"utc": now, "event": BACK, "tree": tree, "detail": name, "feature": feature, "tasks": tasks});
    l7r_gate_task_tree::builder_tree::log_in(common, &line);
    Ok(())
}

// Whether the hand-in of dispatch line `d`'s builder was turned back since it started: a [`BACK`] line of the pool's log for its tree.
#[must_use]
pub fn turned_back(common: &Path, d: &Value) -> bool {
    let log = common.join(l7r_base::names::POOL_LOG);
    let since = started_at(d);
    l7r_lane::lane_log::lines_with(&log, &["\"light-back\""])
        .iter()
        .any(|l| {
            l["event"] == BACK
                && l["tree"] == d[FIELD]
                && l["utc"]
                    .as_str()
                    .and_then(l7r_base::iso::parse)
                    .is_some_and(|t| t >= since)
        })
}

#[cfg(test)]
mod tests;
