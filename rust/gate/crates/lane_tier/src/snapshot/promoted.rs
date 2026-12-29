// The line a promotion writes. It ticks no task: a task's box is ticked inside the hand-in that carries its work, so `develop`
// holds the tick wherever it holds the work, and the promotion adds no commit of its own.
//
// At each green move of `develop`, a snapshot's or a bisection's green prefix (`red.rs`), after the direct route
// ([`super::direct`]), one `promoted` line is written where the move's first-parent chain `from`..`to` holds a hand-in that owns
// a task id and that `origin/main` does not already hold (`held::held_by`). It holds `id` and `develop`, the tip it stands at. A
// superseded or ejected hand-in does not count (`direct::on_chain`), and a lane repair's (`main r<n>`) owns no task id.
//
// Before it, each owed mend of a red promotion that the move holds is closed ([`crate::mend::passed`]).
// PROCESS: TASK_TICK_BRANCH.promotion_ticks_nothing

use std::path::Path;

use karo_gate_land_base::branches::{self, DEVELOP, MAIN};
use serde_json::json;

use super::{chain, direct, Tier};
use crate::log;
use crate::tier::line;

// The lane log's event of a promotion.
pub const EVENT: &str = "promoted";

// Whether `develop`'s move `from` -> `to` promoted a hand-in main does not hold that owns a task id (the module's doc).
fn promoted(t: &Tier, tree: &Path, (from, to): (&str, &str)) -> Result<bool, String> {
    let hand_ins = log::hand_ins(&log::pool(t.common));
    let on = direct::on_chain(t.common, &chain(tree, from, to), &hand_ins);
    let names: Vec<String> = on.iter().map(|h| h.commit.clone()).collect();
    let held = match branches::tip(tree, MAIN)? {
        Some(main) => karo_gate_task_base::held::held_by(tree, &main, &names),
        None => std::collections::BTreeSet::new(),
    };
    let owns = |h: &log::HandIn| {
        h.tasks
            .iter()
            .any(|t| karo_text::py_text::is_task(karo_text::names::own(&h.feature, t).1))
    };
    Ok(on.into_iter().any(|h| !held.contains(&h.commit) && owns(h)))
}

// The `promoted` line of `develop`'s move `from` -> `to` of snapshot `id` (the module's doc).
//
// # Errors
//
// A ref that cannot be read, a line that cannot be written.
pub(super) fn said(
    t: &Tier,
    tree: &Path,
    id: &str,
    (from, to): (&str, &str),
) -> Result<(), String> {
    crate::mend::passed(
        t.common,
        tree,
        id,
        to,
        karo_lane::owed_due::news::secs((t.now)()),
    )?;
    if !promoted(t, tree, (from, to))? {
        return Ok(());
    }
    // develop where it stands now: a filing may have moved it on since the move
    let tip = branches::tip(tree, DEVELOP)?;
    let tip = tip.as_deref().unwrap_or(to).to_owned();
    line(t.common, EVENT, &json!({"id": id, "develop": tip}))
}
