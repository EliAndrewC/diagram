// Which owed round triggers one ruling answers together: those of the ruled trigger's own feature and page queue. Counted over every
// queue's, a finished ruling was refused for units its session may not rule, and a batch bundle ran out its time on them.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds

use std::path::Path;

use karo_text::pyjson::{falsy, py_text};
use serde_json::Value;

use super::{feature_dir_in, mine, name_of, owed, text, Env, Queues};

// Whose a trigger is: its feature's directory name and its page queue, each "" where nothing says.
struct Whose {
    feature: String,
    queue: String,
}

impl Whose {
    fn of_row(v: &Value) -> Self {
        Self {
            feature: v
                .get("feature")
                .filter(|f| !falsy(Some(f)))
                .map_or_else(String::new, py_text),
            queue: text(v, "queue").to_owned(),
        }
    }

    fn active(root: &Path, env: Env) -> Self {
        Self {
            feature: feature_dir_in(root, "", env).map_or_else(String::new, |d| name_of(&d)),
            queue: queue_of(root),
        }
    }

    // A side naming no feature, or no queue, is told apart from none by it: rows written before `queue` was recorded name none.
    fn with(&self, other: &Self) -> bool {
        let same = |a: &str, b: &str| a.is_empty() || b.is_empty() || a == b;
        same(&self.feature, &other.feature) && same(&self.queue, &other.queue)
    }
}

// The page queue that works in the tree at `root`, by its pages tree's name (`pages5`); "" for any other tree. A trigger's row records
// it as `queue`.
#[must_use]
pub fn queue_of(root: &Path) -> String {
    karo_text::builder_pool::pages_role(root).unwrap_or_default()
}

fn round_name(t: &str) -> bool {
    t.starts_with("round:") && !t.starts_with("round:spec-fidelity|")
}

fn round_row(t: &str, v: &Value) -> bool {
    text(v, "kind") == "round" && !t.starts_with("round:spec-fidelity|")
}

// The round triggers ruled together with those the caller names, named ones included: each owed one of a named trigger's feature and page
// queue, or of the active feature's where none is named or a named one is not owed yet. A spec or plan review's own is in neither. Outside the pages
// trees, a round a running page queue rules ([`Queues`]) is left to it, named or not: its sessions rule their own, and a second
// arbiter was sent over six of them (516 T67).
#[must_use]
pub fn batch_triggers(root: &Path, extra: &[String]) -> Vec<String> {
    batch_triggers_in(root, extra, &karo_text::env::opt)
}

// [`batch_triggers`] with its environment given.
#[must_use]
pub fn batch_triggers_in(root: &Path, extra: &[String], env: Env) -> Vec<String> {
    let rows = owed(root);
    let named: Vec<&String> = extra.iter().filter(|t| round_name(t)).collect();
    let mut whose: Vec<Whose> = named
        .iter()
        .filter_map(|t| rows.get(t.as_str()))
        .map(Whose::of_row)
        .collect();
    if whose.is_empty() || whose.len() < named.len() {
        whose.push(Whose::active(root, env));
    }
    // a pages tree's batch is its queue's own, so only another tree's leaves a running queue's rounds out
    let queues = queue_of(root).is_empty().then(|| Queues::of(root, env));
    let left = |v: &Value| queues.as_ref().is_some_and(|q| q.hold(v));
    let mut out: Vec<String> = rows
        .iter()
        .filter(|(t, v)| round_row(t, v) && whose.iter().any(|w| w.with(&Whose::of_row(v))))
        .map(|(t, _)| t)
        .chain(named)
        .filter(|t| !rows.get(t.as_str()).is_some_and(left))
        .cloned()
        .collect();
    out.sort();
    out.dedup();
    out
}

// How many owed round triggers `batch` leaves out that [`super::aside`] does not name: the other features' and page queues' record rounds, a
// running queue's among them.
#[must_use]
pub fn rounds_left_in(root: &Path, batch: &[String], env: Env) -> usize {
    owed(root)
        .iter()
        .filter(|(t, v)| round_row(t, v) && mine(root, v, env) && !batch.contains(t))
        .count()
}

#[cfg(test)]
mod tests;
