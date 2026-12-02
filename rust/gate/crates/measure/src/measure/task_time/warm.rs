//! A WARM BUILDER's calls split among its briefs (471 T14, from 462 T615; the `builder-reuse` knob of 462 T588). A builder's lines
//! all carry the task of its launch's brief (`flight::Agent::task`, its meta file), so under `warm`, where the session sends the
//! next task's brief to a builder that has reported, every call of every later task was booked to the first, and only
//! `reuse`'s column sum was whole.
//!
//! THE BRIEFS OF A BUILDER are read from the pool's log (`builder-pool.log`, its `brief` and `done` lines) and its own calls'
//! times: its FIRST is the last brief at or before its first call whose holder names its feature number and its task; each later
//! brief logged `reuse: warm` goes, in time order, to the builder whose current brief has handed in at or before it (a builder that
//! has reported) and whose first call after it comes soonest - the brief's `SendMessage` wakes that builder, while a builder still
//! idle makes no call, so no other field is needed (none of the pool's or event log's lines names the agent a brief went to). A
//! builder's waking call past a later warm brief is that brief's, not this one's. A warm brief no reported builder wakes for is a
//! fresh dispatch's in all but its word, and is left to its own agent. Two warm briefs a few seconds apart whose builders both
//! wake after the second can be paired wrongly: a GUESS rule (the pool log names no agent), measured on no warm window yet -
//! the pool logs held no `reuse: warm` line on 2026-12-01.
//!
//! EACH CALL is booked to the brief whose time is the last at or before it (a call before the first warm brief, the first brief's
//! task, as before): so a builder's report written after its hand-in stays its task's, and its next brief's calls begin at that
//! brief. A brief is booked under its feature's key and its FIRST task, as a fresh builder of a bundle is (`Agent::task`, its
//! dispatch's first task); a landed task of the brief's tasks is preferred, so a bundle's sum (`beside::bundles`) takes it either way.

use std::collections::HashMap;

use serde_json::Value;

use super::super::events::ts;
use super::super::where_time::columns::spent::Tok;
use super::super::where_time::columns::Agent;
use super::book::{review_cat, Key};
use super::held::holder;

/// Each split builder's segments, by agent id: (from when, the key its calls from then are booked to), in time order. A builder
/// with no warm brief is not in it.
pub type Segments = HashMap<String, Vec<(f64, Key)>>;

/// Each agent's model calls in time order: (when, tokens, model).
pub type Timed = HashMap<String, Vec<(f64, Tok, String)>>;

/// What the split reads.
pub struct Warm<'a> {
    /// The pool logs' text, every clone's.
    pub pools: &'a [String],
    /// Each agent's calls, timed.
    pub timed: &'a Timed,
    /// The landed tasks' keys.
    pub landed: &'a [Key],
}

/// A brief: (when, tree, detail, its feature number, its tasks, warm).
struct Brief {
    at: f64,
    tree: String,
    detail: String,
    number: String,
    tasks: Vec<String>,
    warm: bool,
}

fn field(v: &Value, k: &str) -> String {
    v.get(k)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// The builders' segments: `feature` is each agent's feature (its lines'), `agents` every agent (a review agent never split).
#[must_use]
#[expect(clippy::implicit_hasher, reason = "the report's own maps, one hasher")]
#[expect(
    clippy::too_many_lines,
    reason = "the segments' one walk, its cases in order (lane-74's fix-up r118)"
)]
pub fn segments(w: &Warm, agents: &[Agent], feature: &HashMap<String, String>) -> Segments {
    let lines: Vec<Value> = w
        .pools
        .iter()
        .flat_map(|t| t.lines())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect();
    let at = |v: &Value| ts(&field(v, "utc")).unwrap_or(0.0);
    let mut briefs: Vec<Brief> = lines
        .iter()
        .filter(|v| v["event"] == "brief")
        .map(|v| {
            let detail = field(v, "detail");
            let (number, tasks) = holder(&detail);
            Brief {
                at: at(v),
                tree: field(v, "tree"),
                detail,
                number,
                tasks,
                warm: field(v, "reuse") == "warm",
            }
        })
        .collect();
    briefs.sort_by(|a, b| a.at.total_cmp(&b.at));
    if !briefs.iter().any(|b| b.warm) {
        return Segments::new();
    }
    let hand_in = |b: &Brief| {
        lines
            .iter()
            .filter(|v| {
                v["event"] == "done"
                    && v["handed_in"] == true
                    && field(v, "tree") == b.tree
                    && field(v, "detail") == b.detail
            })
            .map(at)
            .find(|t| *t >= b.at)
    };
    // each builder's current brief's hand-in (none: still working), and its calls' times
    let mut current: Vec<(String, Option<f64>, Vec<f64>)> = Vec::new();
    for a in agents
        .iter()
        .filter(|a| review_cat(&a.kind).is_none() && !a.task.is_empty())
    {
        let times: Vec<f64> = w
            .timed
            .get(&a.aid)
            .map(|c| c.iter().map(|(t, _, _)| *t).collect())
            .unwrap_or_default();
        let (Some(first), Some(f)) = (times.first(), feature.get(&a.aid)) else {
            continue;
        };
        let number = f.split('-').next().unwrap_or_default();
        let Some(b) = briefs
            .iter()
            .rfind(|b| b.at <= *first && b.number == number && b.tasks.contains(&a.task))
        else {
            continue;
        };
        current.push((a.aid.clone(), hand_in(b), times));
    }
    let name_of = |number: &str| -> String {
        feature
            .values()
            .chain(w.landed.iter().map(|k| &k.0))
            .find(|f| f.split('-').next() == Some(number))
            .cloned()
            .unwrap_or_else(|| number.to_owned())
    };
    let key_of = |b: &Brief| -> Key {
        w.landed
            .iter()
            .find(|k| k.0.split('-').next() == Some(b.number.as_str()) && b.tasks.contains(&k.1))
            .map_or_else(
                || {
                    (
                        name_of(&b.number),
                        b.tasks.first().cloned().unwrap_or_else(|| "-".to_owned()),
                    )
                },
                |k| {
                    (
                        k.0.clone(),
                        b.tasks
                            .iter()
                            .find(|t| **t == k.1)
                            .cloned()
                            .unwrap_or_default(),
                    )
                },
            )
    };
    let warm: Vec<f64> = briefs.iter().filter(|b| b.warm).map(|b| b.at).collect();
    let mut out = Segments::new();
    for b in briefs.iter().filter(|b| b.warm) {
        // the reported builder that wakes first after the brief, before any later warm brief (a call past one is that one's)
        let woke = current
            .iter_mut()
            .filter(|(_, done, _)| done.is_some_and(|d| d <= b.at))
            .filter_map(|c| c.2.iter().find(|t| **t >= b.at).copied().map(|t| (t, c)))
            .filter(|(t, _)| !warm.iter().any(|w| *w > b.at && *w <= *t))
            .min_by(|x, y| x.0.total_cmp(&y.0));
        if let Some((_, (aid, done, _))) = woke {
            out.entry(aid.clone()).or_default().push((b.at, key_of(b)));
            *done = hand_in(b);
        }
    }
    out
}

/// The key `at` is booked to under `segs`, `base` before the first.
#[must_use]
pub fn key_at(segs: &[(f64, Key)], at: f64, base: &Key) -> Key {
    segs.iter()
        .rfind(|(from, _)| *from <= at)
        .map_or_else(|| base.clone(), |(_, k)| k.clone())
}

#[cfg(test)]
#[path = "warm_tests.rs"]
mod tests;
