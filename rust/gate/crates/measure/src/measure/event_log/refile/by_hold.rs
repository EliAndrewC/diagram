//! The re-file's BY THE POOL'S HOLD rule (feature 471 T13): a pool tree's `Phase` line moved to the log of the feature its tree's holder
//! was held for when the phase began, read from the pool's log (`builder-pool.log`, `make builder-tree`'s record) by the one reader
//! `make task-time` books such a line with (`task_time::held`, 451 T391).
//!
//! WHY. `held::retask` gives a pool tree's line its holder's task at READ time, but only within the line's own log or `_unassigned`
//! (a line filed under a feature the holder was not held for keeps its own task there), and the re-file's other rules read briefs and
//! task starts, never the pool: 648 of diagram-backlog-b1's `Phase` lines the writer filed before 451 T529 stayed in
//! `_unassigned.jsonl`, and diagram-backlog-t269's lines of 2026-11-27 19:23-19:39 sat in 451's log under its stale `T285` while the
//! tree was held for 461 T08 and T43 (observed 2026-12-02, method: those logs' `Phase` lines against the pool log's take and release
//! lines of their `clone`).
//!
//! THE RULE. A `Phase` line whose `clone` is a tree the pool's log names, begun (its `t0`, as held's) while a holder held it, belongs to the
//! holder's feature - the single `specs/<n>-*` its number names; a holder whose feature has no spec directory here places nothing. Its
//! task becomes its own where that is one of the holder's, else the holder's first (held's rule), and a writer's `fallback` mark is
//! dropped, the line now placed by a record. A line already in its holder's feature's log stays, and no later rule moves it - so the
//! rule is idempotent and `held::retask` still re-tasks it at read time. A line carrying its own `T=` of its log's feature (a `tick`,
//! `decide`, `land`, `task-start`) is left to the rules after.

use serde_json::{Map, Value};

use super::{text_m, Facts};
use crate::measure::events::ts;
use crate::measure::task_time::held::{self, Hold};

/// What the rule says of a line: nothing (not a held pool tree's `Phase` line, or its holder's feature has no spec directory), it
/// stays (`Home`), or it moves to a feature with its task.
pub(super) enum Placed {
    None,
    Home,
    To(String, String),
}

/// The hold over the tree of `Phase` line `e` at its start.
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

/// Where the pool's hold places line `e` of `feature`'s log.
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
    // the holder's tasks as plain ids of its own number (471 T22, `held::plain`)
    let tasks: Vec<&str> = h.tasks.iter().map(|t| held::plain(t, &h.feature)).collect();
    let own = text_m(e, "task");
    let own = held::plain(&own, &h.feature);
    let task = if tasks.contains(&own) { own } else { tasks[0] }.to_owned();
    Placed::To(to, task)
}
