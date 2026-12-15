//! THE PROMOTION'S LINE (477 T198; since 486 T06, plan D3, it ticks nothing): a task's box is ticked inside the hand-in that
//! carries its work (486 T05, plan D2), so `develop` holds the tick wherever it holds the work, and the correctness tier's promotion
//! adds no commit of its own (spec US1 scenario 3, FR-003; the flow test's case 2, `flow/tests/promotion.rs`).
//!
//! At each green move of `develop` (a snapshot's, or a bisection's green prefix, `red.rs`), after the direct route ([`super::direct`]):
//! where the move's first-parent chain `from`..`to` holds a hand-in (newest a commit, less those superseded or ejected:
//! `direct::on_chain`) that `origin/main` does not already hold by the carried rule (`builder_done::held_by`) and that owns a task
//! id (a lane repair's `main r<n>` owns none), ONE `promoted` line: `id`, `develop` the tip it stands at. None: nothing is written.
//!
//! Before 486 T06 the promotion ticked each such hand-in's tasks on `develop` in a commit of its own (the GM 2026-12-08's interim
//! ruling, `TASK_TICK_BRANCH`), its line's `ticked` and `tick_why` and an `owed` line (`promotion-tick`) for a tick refused: a
//! second writer of the task's state, which feature 486 removes.
// PROCESS: TASK_TICK_BRANCH.promotion_ticks_nothing

use std::path::Path;

use l7r_gate_land::land::branches::{self, DEVELOP, MAIN};
use serde_json::json;

use super::{chain, direct, line, Tier};
use crate::log;

/// The lane log's event of a promotion.
pub const EVENT: &str = "promoted";

/// Whether `develop`'s move `from` -> `to` promoted a hand-in main does not hold that owns a task id (the module's doc).
fn promoted(t: &Tier, tree: &Path, (from, to): (&str, &str)) -> Result<bool, String> {
    let hand_ins = log::hand_ins(&log::lines_of(
        &t.common.join(l7r_shared::builder_queue::LOG),
    ));
    let on = direct::on_chain(t.common, &chain(tree, from, to), &hand_ins);
    let names: Vec<String> = on.iter().map(|h| h.commit.clone()).collect();
    let held = match branches::tip(tree, MAIN)? {
        Some(main) => l7r_gate_task::builder_done::held_by(tree, &main, &names),
        None => std::collections::BTreeSet::new(),
    };
    let owns = |h: &log::HandIn| {
        h.tasks
            .iter()
            .any(|t| l7r_shared::builder_queue::is_task(l7r_shared::lane_log::own(&h.feature, t).1))
    };
    Ok(on.into_iter().any(|h| !held.contains(&h.commit) && owns(h)))
}

/// The `promoted` line of `develop`'s move `from` -> `to` of snapshot `id` (the module's doc).
///
/// # Errors
///
/// A ref that cannot be read, a line that cannot be written.
pub(super) fn said(
    t: &Tier,
    tree: &Path,
    id: &str,
    (from, to): (&str, &str),
) -> Result<(), String> {
    if !promoted(t, tree, (from, to))? {
        return Ok(());
    }
    // develop where it stands now: a filing may have moved it on since the move
    let tip = branches::tip(tree, DEVELOP)?;
    let tip = tip.as_deref().unwrap_or(to).to_owned();
    line(t.common, EVENT, &json!({"id": id, "develop": tip}))
}
