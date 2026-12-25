// The re-file's BY THE POOL'S HOLD rule: a pool tree's `Phase` line moved to the log of the feature its tree was held for when the phase
// began. The holds are read from the pool's log (`builder-pool.log`, written by `make builder-tree`) by the reader `make task-time` books
// such a line with (`shared::held`).
//
// WHY. `held::retask` gives a pool tree's line its holder's task when the log is read, but only within the line's own log or
// `_unassigned`. A line filed under a feature the tree was not held for would keep the wrong task there, and the re-file's other rules
// read briefs and task starts, never the pool.
//
// THE RULE. A `Phase` line whose `clone` is a tree the pool's log names, and which began (its `t0`) while a holder held it, belongs to
// the holder's feature, the single `specs/open/features/<n>-*` its number names; a holder whose feature has no spec directory here places nothing. The
// line keeps its task where that is one of the holder's, and else takes the holder's first, as `held` does. A writer's `fallback` mark is
// dropped, the line now placed by a record. A line already in its holder's feature's log stays, and no later rule moves it. The rule is
// not asked about a line that carries its own `T=` of its log's feature.

use serde_json::{Map, Value};

use super::{text_m, Facts};
use crate::measure::events::ts;
use crate::measure::shared::held::{self, Hold};

// What the rule says of a line: nothing (`None`: it is no held pool tree's `Phase` line, or its holder's feature has no spec directory),
// that it stays (`Home`), or that it moves to a feature with a task (`To`).
pub(super) enum Placed {
    None,
    Home,
    To(String, String),
}

// The hold over the tree of `Phase` line `e` at its start.
fn hold<'a>(holds: &'a [Hold], e: &Map<String, Value>) -> Option<&'a Hold> {
    if text_m(e, "ev") != "Phase" {
        return None;
    }
    let clone = text_m(e, "clone");
    let tree = clone.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    let t0 = ts(&text_m(e, "t0")).ok()?;
    holds
        .iter()
        .rfind(|h| h.tree == tree && h.from <= t0 && t0 < h.until)
}

// Where the pool's hold places line `e` of `feature`'s log.
pub(super) fn place(facts: &Facts, feature: &str, e: &Map<String, Value>) -> Placed {
    let Some(h) = hold(&facts.holds, e) else {
        return Placed::None;
    };
    let Some(to) = facts.named(&h.feature) else {
        return Placed::None;
    };
    if to == feature {
        return Placed::Home;
    }
    // the holder's tasks as plain ids of its own number (`held::plain`)
    let tasks: Vec<&str> = h.tasks.iter().map(|t| held::plain(t, &h.feature)).collect();
    let own = text_m(e, "task");
    let own = held::plain(&own, &h.feature);
    let task = if tasks.contains(&own) { own } else { tasks[0] }.to_owned();
    Placed::To(to, task)
}
