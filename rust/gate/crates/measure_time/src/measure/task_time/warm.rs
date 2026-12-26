// A WARM BUILDER's calls split among its briefs. A builder's lines all carry the task of its launch's brief (`flight::Agent::task`, its
// meta file), so where the session sends the next task's brief to a builder that has reported (the `builder-reuse` knob at `warm`), every
// call of every later task would be booked to the first.
//
// THE BRIEFS OF A BUILDER are read from the pool's log (`builder-pool.log`, its `brief` and `done` lines) and its own calls' times. Its
// FIRST is the last brief at or before its first call whose holder names its feature number and its task. Each later brief logged `reuse:
// warm` goes, in time order, to the builder whose current brief has handed in at or before it (a builder that has reported) and whose
// first call after it comes soonest. No line of the pool's or the event log names the agent a brief went to, but the brief's
// `SendMessage` wakes that builder, while a builder still idle makes no call. A builder's waking call past a later warm brief is that
// brief's, not this one's. A warm brief no reported builder wakes for is a fresh dispatch's in all but its word, and is left to its own
// agent.
//
// This is a GUESS rule, checked against no real window of warm briefs: two warm briefs a few seconds apart whose builders both wake after
// the second can be paired wrongly.
//
// EACH CALL is booked to the brief whose time is the last at or before it, and a call before the first warm brief to the first brief's
// task: so a builder's report written after its hand-in stays its task's, and its next brief's calls begin at that brief. A brief is
// booked under its feature's key and its FIRST task, as a fresh builder of a bundle is (`Agent::task`, its dispatch's first task); a
// landed task of the brief's tasks is preferred, so a bundle's sum (`beside::bundles`) takes it either way.

use std::collections::HashMap;

use serde_json::Value;

use super::super::events::{ts, Word};
use super::super::where_time::columns::spent::Tok;
use super::super::where_time::columns::Agent;
use super::book::{review_cat, Key};
use super::held::holder;

// Each split builder's segments, by agent id: (from when, the key its calls from then are booked to), in time order. A builder
// with no warm brief is not in it.
pub type Segments = HashMap<String, Vec<(f64, Key)>>;

// Each agent's model calls in time order: (when, tokens, model).
pub type Timed = HashMap<String, Vec<(f64, Tok, Word)>>;

// What the split reads.
pub struct Warm<'a> {
    // The pool logs' text, every clone's.
    pub pools: &'a [String],
    // Each agent's calls, timed.
    pub timed: &'a Timed,
    // The landed tasks' keys.
    pub landed: &'a [Key],
}

// A brief: (when, tree, detail, its feature number, its tasks, warm).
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

// The pool logs' briefs, and each handed-in `done` line's time by its (tree, detail), both in the logs' order. A line is let go as soon as
// it is read: the logs hold every day's, tens of megabytes as objects.
fn read(pools: &[String]) -> (Vec<Brief>, HashMap<(String, String), Vec<f64>>) {
    let (mut briefs, mut dones) = (Vec::new(), HashMap::new());
    for v in pools
        .iter()
        .flat_map(|t| t.lines())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let at = ts(&field(&v, "utc")).unwrap_or(0.0);
        let (tree, detail) = (field(&v, "tree"), field(&v, "detail"));
        if v["event"] == "brief" {
            let (number, tasks) = holder(&detail);
            briefs.push(Brief {
                at,
                tree,
                detail,
                number,
                tasks,
                warm: v["reuse"] == "warm",
            });
        } else if v["event"] == "done" && v["handed_in"] == true {
            let own: &mut Vec<f64> = dones.entry((tree, detail)).or_default();
            own.push(at);
        }
    }
    (briefs, dones)
}

// Whether a brief of the pool logs is warm: with none, no builder's calls are split ([`segments`]).
pub fn any(pools: &[String]) -> bool {
    let (briefs, _) = read(pools);
    briefs.iter().any(|b| b.warm)
}

// The builders' segments: `feature` is each agent's feature (its lines'), `agents` every agent (a review agent never split).
#[must_use]
#[expect(clippy::implicit_hasher, reason = "the report's own maps, one hasher")]
#[expect(
    clippy::too_many_lines,
    reason = "the segments' one walk, its cases in order (lane-74's fix-up r118)"
)]
pub fn segments(w: &Warm, agents: &[Agent], feature: &HashMap<String, String>) -> Segments {
    let (mut briefs, dones) = read(w.pools);
    briefs.sort_by(|a, b| a.at.total_cmp(&b.at));
    if !briefs.iter().any(|b| b.warm) {
        return Segments::new();
    }
    let hand_in = |b: &Brief| {
        let own = dones.get(&(b.tree.clone(), b.detail.clone()));
        own.and_then(|d| d.iter().copied().find(|t| *t >= b.at))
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

// The key `at` is booked to under `segs`, `base` before the first.
#[must_use]
pub fn key_at(segs: &[(f64, Key)], at: f64, base: &Key) -> Key {
    segs.iter()
        .rfind(|(from, _)| *from <= at)
        .map_or_else(|| base.clone(), |(_, k)| k.clone())
}

#[cfg(test)]
#[path = "warm_tests.rs"]
mod tests;
