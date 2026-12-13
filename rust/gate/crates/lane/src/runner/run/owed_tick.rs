//! EVERY TASK OWED ITS TICK, TICKED AT THE STEP (feature 477 T24): the one place the lane ticks what `make builder-next` lists "owed
//! its tick, passed over" - read by that list's own reader (`l7r_shared::builder_queue::policy::on_main::read`, 464 T37), so the two
//! never disagree on what is owed. A task is owed where its last hand-in (its own `done` line, or another's whose message says
//! `Built here: T<n>`) is on `origin/main`, not ejected (a moot answers its repair's eject, 470 T56), and its box open there.
//!
//! WHY: in the 476 shakedown (2026-12-06) the session ticked three such tasks by hand - 476 T99, built inside T12's repair hand-in
//! 8188bea022, which the batch that landed T12 never ticked (it ticks a hand-in's own tasks); 476 T56, its repair r295 answered moot,
//! its change 2575b63175 carried to main while every lane reader still read it ejected (`log::landed_on`); and 476 T92, which the
//! direct route put on main while its box stood on `staging` alone (owed line #178), whose done ref the step deleted, so no later step
//! would have read it once its box reached main (the lane's batch named it, and ticked it at 20:37Z). 461 T235's tick
//! ([`super::other_route`]) asks only the step's hand-ins main holds by commit, by their own tasks; this asks the rest.
//!
//! THE RULE, at each step after [`super::other_route::at_step`]: each owed task ([`on_main::At::Main`]) whose box `origin/main`
//! holds open (a box main lacks waits, nothing said: the batch carrying it lands it, and the next step ticks it - never a tick on
//! `develop`, whose carry under `staging` is what refused 476 T92's at check-1458), that its hand-in's message completes (461
//! T247 - the list's own reading since 477 T27, `policy::completes`, so no filter of its own here), that `staging` does not already tick under the staged setting (465 T18: the snapshot carries
//! that tick), and that 461 T235's tick did not just ask (a step's hand-in main holds, by its own task: said there already). Each is
//! ticked in the lane's tree at `origin/main` by the landing's tick, no gate, ONE commit a task pushed to main
//! ([`direct::tick_held_by`], a lost race made again), its NOTE the reason `make builder-next` prints ([`on_main::Owed::why`]). A
//! tick that does not go is ONE `owed` line ([`OWED`]) naming the task, why and its `make tick`, said once a task, hand-in and
//! refusal. Nothing owed brings no tree.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;

use serde_json::json;

use l7r_shared::builder_queue::policy::on_main::{self, At, Owed};
use l7r_shared::speckit::tasks::{self, TextsAt};

use super::Lane;
use crate::log::{self, HandIn};
use crate::snapshot::direct;

/// The `why` of the `owed` line a tick not made writes.
pub const OWED: &str = "owed-tick";

/// The open task ids of `text`, a feature's tasks as [`tasks::all_text_at`] reads them (its archive too), less each id the text also
/// holds ticked (477 T450): an open box beside its archived tick is settled, owed no tick. WHY: on 2026-12-12 a merge (e95bfb4d15)
/// put 477 T402's open box back beside its archived tick, already ticked twice, and every step asked a third tick the tick refused
/// ("no `### T402 Approach` block in plan.md"; its section in the archive).
pub(super) fn open_ids(text: &str) -> Vec<String> {
    let ticked = tasks::ticked_ids(text);
    text.lines()
        .filter(|l| l.starts_with("- [ ] "))
        .filter_map(tasks::line_id)
        .filter(|id| !ticked.contains(*id))
        .map(str::to_owned)
        .collect()
}

/// `o` as a hand-in of its one task.
fn hand_in(o: &Owed) -> HandIn {
    HandIn {
        feature: o.key.clone(),
        tasks: vec![o.task.clone()],
        commit: o.commit.clone(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    }
}

/// THE TASKS THE STEP TICKS (the module's rule), read in the coordinator's tree `dir`: `asked` the (commit, feature, task) of each task 461 T235's
/// tick asked, `staging` `staging`'s tip under the staged setting.
fn due(
    l: &Lane,
    dir: &Path,
    asked: &BTreeSet<(String, String, String)>,
    staging: Option<&str>,
) -> Vec<Owed> {
    let main = RefCell::new(TextsAt::new(dir, "origin/main"));
    let open_of = |k: &str| open_ids(main.borrow_mut().get(k));
    on_main::read(dir, l.common, &open_of)
        .into_iter()
        .filter(|o| o.at == At::Main)
        .filter(|o| !asked.contains(&(o.commit.clone(), o.key.clone(), o.task.clone())))
        .filter(|o| {
            staging.is_none_or(|s| !tasks::archived(&tasks::all_text_at(dir, s, &o.key), &o.task))
        })
        .collect()
}

/// Whether `w` was said for task `name`'s hand-in `commit` by an earlier `owed` line [`OWED`] of `lane`.
fn said_before(lane: &[serde_json::Value], name: &str, commit: &str, w: &str) -> bool {
    lane.iter().any(|x| {
        x["event"] == "owed"
            && x["why"] == OWED
            && x["task"] == name
            && x["commit"] == commit
            && x["refusal"] == w
    })
}

/// THE STEP'S OWED TICKS (the module's doc), after 461 T235's: `hand_ins` the step's and `landed` those of them main holds.
///
/// # Errors
///
/// The lane's tree could not be brought, or an `owed` line could not be written.
pub(super) fn at_step(
    l: &Lane,
    hand_ins: &[HandIn],
    landed: &BTreeSet<String>,
) -> Result<(), String> {
    let dir = l.coordinator_tree();
    let asked: BTreeSet<(String, String, String)> = hand_ins
        .iter()
        .filter(|h| landed.contains(&h.commit))
        .flat_map(|h| h.owned().into_iter().map(|(f, t)| (h.commit.clone(), f, t)))
        .collect();
    let staging = super::other_route::staging_tip(l, &dir);
    let owed = due(l, &dir, &asked, staging.as_deref());
    if owed.is_empty() {
        return Ok(());
    }
    let tree = super::bring::reset(l, "the step")?;
    let lane = log::read(l.common);
    for o in &owed {
        let why = o.why();
        let note = format!("owed its tick: {why} - ticked by the lane (the step), no gate");
        let how = format!("the lane, owed its tick: {why}");
        let h = hand_in(o);
        let (_, gave, _) = direct::tick_held_by(&tree, &[&h], &note, &how, &direct::push);
        for (w, _) in gave {
            let name = o.name();
            if said_before(&lane, &name, &o.commit, &w) {
                continue;
            }
            let said = format!(
                "lane: {name} is owed its tick ({why}), but the lane could not make it: {w} - tick it by `make tick F={} T={} NOTE=\"{note}\"`",
                o.key, o.task
            );
            l.append(
                "owed",
                &json!({"why": OWED, "task": name, "commit": o.commit, "refusal": w, "line": said}),
            )?;
        }
    }
    Ok(())
}
