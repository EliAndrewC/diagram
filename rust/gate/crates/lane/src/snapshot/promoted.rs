//! A TASK'S BOX TICKS WHEN IT REACHES `develop` (477 T198; the GM, 2026-12-08, `specs/477-lane-builder-followups/request.md`: "we
//! do indeed tick off tasks as they reach develop, rather than when they reach main"; an interim ruling, pending the process review
//! he names).
//!
//! At each green move of `develop` (a snapshot's, or a bisection's green prefix, `red.rs`), after the direct route ([`super::direct`]):
//!
//! 1. THE PROMOTED HAND-INS: each hand-in of the move's first-parent chain `from`..`to` (newest a commit, less those superseded or
//!    ejected: `direct::on_chain`), less those `origin/main` already holds by the carried rule (`builder_done::held_by`) - the direct
//!    route's, ticked on main by it (461 T233), and any main reached by another route (461 T235, the lane's) - each with the tasks its
//!    message builds inside it (`Built here: T<n>`, `make builder-done ALSO=`, 468 T161) beside its own, and only task ids (a lane
//!    repair's `main r<n>` owns none). None: nothing is done and nothing written.
//! 2. THE TICKS, made in the tier's tree at `develop`'s tip by the tick `make land` ticked with (`l7r_gate_task::tick::tick`,
//!    `--landing`: the landed check left out, as main does not hold the work yet), so every check that tick runs runs here - the plan
//!    review, the closing check and its feature report, a round arbiter's fix pending on the task settled, `Completes:` and `Leaves
//!    open:` - ONE commit carried onto `develop` under `staging` as a spec-only filing goes (`direct::ticked_on_develop`, a swap lost
//!    to a filing made again). The done refs are KEPT: the develop-to-main batch still carries the work, and lands it ticked.
//! 3. ONE `promoted` line (`id`, `develop` the tip ticked on, `ticked` `<feature> <task>` in chain order, `tick_why` where any did not
//!    go) and, where any did not, ONE `owed` line (`why` [`TICK_OWED`]) naming the `make tick` to run.
//!
//! The lane's landing ticks nothing since (`land`'s `ticks.rs`), and a `waits=` on a task is met once its box is ticked, which the
//! queue reads at `staging` (`builder_queue::facts`), which holds `develop`.
// PROCESS: TASK_TICK_BRANCH

use std::path::Path;

use l7r_gate_land::land::branches::{self, short, DEVELOP, MAIN};
use serde_json::{json, Value};

use super::{chain, direct, line, Tier};
use crate::log;

/// The lane log's event of a promotion's ticks.
pub const EVENT: &str = "promoted";
/// The `why` of the `owed` line a tick the promotion could not make writes.
pub const TICK_OWED: &str = "promotion-tick";

/// `h` with the tasks its message builds inside it added (`Built here:`), each as a token of `h`'s (`T<n>`, or `<feature>:T<n>`
/// for another feature's), and only task ids kept.
fn with_inside(tree: &Path, h: &log::HandIn) -> log::HandIn {
    let (_, message) = direct::git(tree, &["show", "-s", "--format=%B", &h.commit]);
    let mut tasks = h.tasks.clone();
    for (f, t, _) in l7r_shared::builder_queue::policy::on_main::inside(&h.feature, &message) {
        let token = if f == h.feature {
            t
        } else {
            format!("{f}:{t}")
        };
        if !tasks.contains(&token) {
            tasks.push(token);
        }
    }
    tasks
        .retain(|t| l7r_shared::builder_queue::is_task(l7r_shared::lane_log::own(&h.feature, t).1));
    log::HandIn { tasks, ..h.clone() }
}

/// Step 1: the promoted hand-ins of `develop`'s move `from` -> `to` that main does not hold, as their ticks read them.
fn promoted(t: &Tier, tree: &Path, (from, to): (&str, &str)) -> Result<Vec<log::HandIn>, String> {
    let hand_ins = log::hand_ins(&log::lines_of(
        &t.common.join(l7r_shared::builder_queue::LOG),
    ));
    let on = direct::on_chain(t.common, &chain(tree, from, to), &hand_ins);
    let names: Vec<String> = on.iter().map(|h| h.commit.clone()).collect();
    let held = match branches::tip(tree, MAIN)? {
        Some(main) => l7r_gate_task::builder_done::held_by(tree, &main, &names),
        None => std::collections::BTreeSet::new(),
    };
    Ok(on
        .into_iter()
        .filter(|h| !held.contains(&h.commit))
        .map(|h| with_inside(tree, h))
        .filter(|h| !h.tasks.is_empty())
        .collect())
}

/// The ticks of `develop`'s move `from` -> `to` of snapshot `id` (the module's doc).
///
/// # Errors
///
/// A ref that cannot be read, a line that cannot be written.
pub(super) fn ticks(
    t: &Tier,
    tree: &Path,
    id: &str,
    (from, to): (&str, &str),
) -> Result<(), String> {
    let on = promoted(t, tree, (from, to))?;
    if on.is_empty() {
        return Ok(());
    }
    // develop where it stands now: the direct route may have carried a tick of its own there (468 T278)
    let tip = branches::tip(tree, DEVELOP)?;
    let tip = tip.as_deref().unwrap_or(to).to_owned();
    let note = format!(
        "reached develop {} by the correctness tier's promotion ({id}), its checks green - ticked there (477 T198, the GM 2026-12-08)",
        short(to)
    );
    let how = format!("promoted onto develop, {id}");
    let on: Vec<&log::HandIn> = on.iter().collect();
    let (done, why, _) = direct::ticked_on_develop(tree, &tip, &on, (&note, &how));
    let mut fields = json!({"id": id, "develop": tip, "ticked": done});
    if !why.is_empty() {
        fields["tick_why"] = Value::from(why.clone());
        let said = format!(
            "lane: the correctness tier's promotion ({id}) moved develop to {}, but not every hand-in's tick went: {} - tick each by `make tick F= T= NOTE=` (it lands on develop as a filing)",
            short(to),
            why.join("; ")
        );
        line(
            t.common,
            "owed",
            &json!({"id": id, "why": TICK_OWED, "line": said}),
        )?;
    }
    line(t.common, EVENT, &fields)
}
