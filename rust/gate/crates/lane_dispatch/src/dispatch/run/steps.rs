// THE STEPS OF A BUILDER'S REPORT THAT THE RUNNER TAKES ITSELF. A builder may end with one thing left that it may not do and that asks
// no judgment: a tick, a held tree freed, a task for a light tree that needs a Rust builder. Each such item of its FOR THE SESSION
// field opens with [`RUNNER`] and is the step's own words and nothing else ([`of`]). The runner takes it at the builder's end ([`take`]),
// and only one that it could not take is put to the session, with why.
//
// A command is made again from its own arguments, each of a form that means nothing to a shell or to make, so that no other words of
// a report are ever run. An escape (`RELEASE_OK=`, `PLAN_REVIEW_OK=`) is no part of a step: what a command refuses is the session's.
//
// A light task whose hand-in was turned back needs no item: the hand-in has made it a Rust builder's already ([`turned_back`]).
//
// THE STEP [`RUST`] IS TAKEN WHATEVER THE REPORT'S STATE SAYS, and at each end of a light builder: a run-list task's, a run-list repair's
// ([`taken`]), a tier's repair's and a batch's fix-up's ([`given_back`]). All it can do is give away its own builder's light tree and
// tasks. The others may undo a task that is to be briefed again, so they are taken only of a builder that is done (`asks::owed`).

use std::path::Path;

use karo_lane::lane_log::kept;
use karo_queue::builder_queue::{light::BACK, repairs};
use karo_queue::handout::idle::stopped::report_name;
use serde_json::{json, Value};

use super::{asks, launch, not_before, report, started_at};
use crate::dispatch::builder::FIELD;
use crate::dispatch::reap::written;
use crate::log;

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
// and whether its task is a Rust builder's now, turned back by its hand-in or by a step. Of a repair `open` still, with nothing handed
// in, the step [`RUST`] alone is taken.
pub(super) fn taken(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    d: &Value,
    (text, open): (Option<&str>, bool),
) -> (Option<String>, bool) {
    let mut step =
        |s: &str| (!open || of(s) == Some(Step::Rust)).then(|| take(common, env, now, d, s));
    let pool = || kept::pool_lines(common, &["\"done\"", "\"withdrawn\""]);
    let closed = !open && text.is_some_and(|t| report::closed(&pool(), d, t));
    let owed = asks::owed(text, closed || turned_back(common, d), &mut step);
    (owed, turned_back(common, d))
}

// Whether the repair of the lane's `owed` line `l`, whose builder ended with nothing handed in, is a Rust builder's now: that builder's
// tree is a light one, and its hand-in was turned back or its report names the step [`RUST`], taken here. What else its report
// asks is written to the session as an `owed` line of its own.
#[must_use]
pub fn given_back(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    l: &Value,
) -> bool {
    let tree = l[FIELD].as_str().unwrap_or_default();
    if !karo_text::builder_pool::is_light(Path::new(tree)) {
        return false;
    }
    let open = repairs::open(common);
    let Some(r) = open.iter().find(|r| l["repair"] == r.id.as_str()) else {
        return false;
    };
    let first = r.tasks.first().map_or("", String::as_str);
    let report = common
        .join("karo-reports")
        .join(format!("{}.md", report_name(&r.key, first, &r.id)));
    // a report written before this builder started is another's of the same name
    let own = written(&report.to_string_lossy()).is_some_and(|t| not_before(t, started_at(l)));
    let text = own.then(|| std::fs::read_to_string(&report).ok()).flatten();
    let name = format!("{} {}", r.key, r.tasks.join(","));
    let d = json!({"task": name, FIELD: tree, "utc": l["utc"]});
    let (owed, turned) = taken(common, env, now, &d, (text.as_deref(), true));
    if let (true, true, Some(o)) = (turned, text.is_some(), owed) {
        let line = format!(
            "lane: the light builder of repair {} gave it to a Rust builder, which the runner starts, and its report asks - {o} (its report {})",
            r.id,
            report.display()
        );
        let _ = log::append(
            common,
            now,
            "owed",
            &json!({"why": "light-back", "repair": r.id, "line": line}),
        );
    }
    turned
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

// The tasks of dispatch line `d` made a Rust builder's and its light tree freed, what work it holds kept (`back::given`).
fn rust(common: &Path, now: &str, d: &Value) -> Result<(), String> {
    let name = d["task"].as_str().unwrap_or_default();
    let tree = Path::new(d[FIELD].as_str().unwrap_or_default());
    if !karo_text::builder_pool::is_light(tree) {
        return Err(format!("{} is no light tree", tree.display()));
    }
    // a repair is named with its id after its tasks
    let name = name.split(" (").next().unwrap_or_default();
    let (feature, tasks) = name.split_once(' ').ok_or("its task is not named")?;
    let tasks: Vec<String> = tasks.split(',').map(str::to_owned).collect();
    karo_gate_task_tree::builder_tree::given(common, tree, (feature, &tasks), now)
}

// Whether the hand-in of dispatch line `d`'s builder was turned back since it started: a [`BACK`] line of the pool's log for its tree.
#[must_use]
pub fn turned_back(common: &Path, d: &Value) -> bool {
    let since = started_at(d);
    kept::pool_lines(common, &["\"light-back\""])
        .iter()
        .any(|l| {
            l["event"] == BACK
                && l["tree"] == d[FIELD]
                && l["utc"]
                    .as_str()
                    .and_then(karo_os::iso::parse)
                    .is_some_and(|t| t >= since)
        })
}

#[cfg(test)]
mod tests;
