//! THE TICKS OF A HAND-IN MAIN REACHED BY ANOTHER ROUTE (feature 461 T235): `log::landed_on` reads a hand-in landed where main holds
//! its commit, ticked or not - a hand push, the coordinator's direct route, a batch's push before its runner was killed - and every
//! reader then drops it with no landing: the step deletes its done ref, the snapshot's `of_snapshot` leaves it out, and a batch's
//! ALREADY ON MAIN path (`snapshot.rs`, 464 T77; `run_batch`'s step 1) lands it with no run. So its tasks stood open on main for
//! good; T233 ticked only what `snapshot/direct.rs` itself pushed. Here, each such hand-in whose commit the lane's tree (brought to
//! `origin/main`) holds and whose tasks main leaves open is ticked there by the landing's tick, no gate - main already holds the
//! work, its checks the route's - in ONE commit pushed to main (`direct::tick_held`, T233's ticks, the model). A push that loses a
//! race is made again on the new main (`direct::tick_held_by`, 468 T69, bounded); a tick, or a push that still does not go, is ONE
//! `owed` line naming the `make tick` to run (the caller drops the hand-in either way, as before: main holds its work). A hand-in a later one of its task superseded is never ticked here: the newer is the task's. Only
//! the tasks its commit's message completes are ticked (461 T247: 22a0b96ac6's done line ticked 461 T198 and T202, which its
//! `Leaves open:` line kept open, 336b688000).
//!
//! SAID ONCE (465 T18): a hand-in a batch's line names stays the lane's after its done ref goes (`lane_log::on_lane`), so each step
//! asked its tick again and wrote the same `owed` line again - 465 T14's "has no report.md" on every poll of 2026-12-01 06:55Z to
//! 07:03Z, each waking `make lane-wait` for nothing to act on. A refusal an earlier `owed` line of this kind gave FOR THE SAME BATCH
//! (every batch of the hand-ins whose ticks GAVE it, never another hand-in's of the step: lane-56's tier review, f92) is not said
//! again (the tick is still asked: one that now goes is made); and under the staged setting a task `staging` already
//! ticks is neither ticked on main nor said - the snapshot carries `staging`'s tick to main with the filings after it. WHY THE BATCH
//! AND NOT THE WHOLE LOG (lane-54's tier review, f91): a refusal keyed by feature alone (`direct::tick_held`'s "no single
//! specs/<f>* directory", and, before 486 T16, `settle`'s and `after_ticks`' `"<f>: <e>"`) said once for good would silence a later batch's hand-in of
//! another task of that feature, its tick never made on main. Not by `at` either: the step's lines name no batch, so each line
//! stores, for each refusal, the keys of the hand-ins that gave it (`keyed`; `batches` their union), and the step's repeats of one
//! batch's refusal stay one line. Keyed on the step's whole set instead (f92), a hand-in that ticked cleanly with a new key brought an
//! earlier refusal back, and its line then recorded that key as told, silencing a later hand-in of it for good. A hand-in no batch
//! names (a hand push, the direct route) keys by its OWN COMMIT, never by `at`: at the step `at` is always "the step", so every such
//! hand-in shared one key and a second one's feature-keyed refusal was dropped, its tick owed in silence for good (lane-54's
//! fix-up review, f91 (1)). And a refusal is dropped only when EVERY key the hand-ins rode has an earlier line giving it, not any
//! one: a lane-1 hand-in still on the lane beside a lane-2 one otherwise silenced the lane-2 one's refusal (f91 (2)).

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::json;

use l7r_gate_land::land::branches::{self, STAGING};

use super::{all_hand_ins, held_by, Lane};
use crate::log::{self, HandIn};
use crate::snapshot::direct;

/// The `why` of the `owed` line a tick not made writes.
pub const OWED: &str = "other-route-tick";

/// `staging`'s tip as `dir` reads it, under the staged setting alone: there `staging`'s ticks reach main with the snapshot (465 T18).
pub(super) fn staging_tip(l: &Lane, dir: &Path) -> Option<String> {
    // a record that cannot be read has already ended the step (`run::step`); here it reads as not staged
    (super::snapshot::staged(l.common) == Ok(true))
        .then(|| branches::tip(dir, STAGING).ok().flatten())
        .flatten()
}

/// Those of `hand_ins` read `landed` that `dir`'s `rev` holds by commit, not superseded among `all`, each narrowed to the tasks its
/// message completes ([`direct::completed`], 461 T247) and `staging` (its tip, under the staged setting) leaves open (465 T18), with
/// such a task `rev` leaves open.
fn open_on(
    dir: &Path,
    (rev, staging): (&str, Option<&str>),
    (hand_ins, all): (&[HandIn], &[HandIn]),
    (landed, repaired): (&BTreeSet<String>, &BTreeSet<String>),
) -> Vec<HandIn> {
    let on: Vec<&HandIn> = hand_ins
        .iter()
        .filter(|h| landed.contains(&h.commit) && !log::superseded(h, all))
        .collect();
    let commits: Vec<String> = on.iter().map(|h| h.commit.clone()).collect();
    let held = held_by(dir, rev, &commits);
    on.into_iter()
        // a repaired one (468 T127) is held by its repair's commit, which [`repaired`] asked: its own may be off main (reverted)
        .filter(|h| held.contains(&h.commit) || repaired.contains(&h.commit))
        // only what its message completes (461 T247): a measurement's left-open task asks no tree and no tick at each step
        .map(|h| direct::completed(dir, h))
        // a task `staging` ticks is the snapshot's to carry to main (465 T18)
        .map(|mut h| {
            if let Some(s) = staging {
                let text = l7r_shared::speckit::tasks::all_text_at(dir, s, &h.feature);
                h.tasks
                    .retain(|t| !l7r_shared::speckit::tasks::archived(&text, t));
            }
            h
        })
        .filter(|h| {
            let text = l7r_shared::speckit::tasks::all_text_at(dir, rev, &h.feature);
            h.tasks
                .iter()
                .any(|t| !l7r_shared::speckit::tasks::archived(&text, t))
        })
        .collect()
}

/// The ticks (the module's doc) of those of `hand_ins` read `landed`, made in the lane's `tree` at `origin/main`; `at` names the
/// batch, or the step, in the note and the `owed` line.
///
/// # Errors
///
/// An `owed` line that could not be written.
pub(super) fn tick(
    l: &Lane,
    tree: &Path,
    at: &str,
    hand_ins: &[HandIn],
    landed: &BTreeSet<String>,
) -> Result<(), String> {
    let all = all_hand_ins(l.common);
    let staging = staging_tip(l, tree);
    let lane = log::read(l.common);
    let fixed = repaired(landed, &lane);
    let open = open_on(
        tree,
        ("HEAD", staging.as_deref()),
        (hand_ins, &all),
        (landed, &fixed),
    );
    if open.is_empty() {
        return Ok(());
    }
    let on: Vec<&HandIn> = open.iter().collect();
    let by_repair = if open.iter().any(|h| fixed.contains(&h.commit)) {
        ", or its lane repair's commit"
    } else {
        ""
    };
    let note = format!("landed on main by another route (a hand push or the direct route{by_repair}) - ticked by the lane ({at}), no gate");
    let how = format!("the lane, on main by another route: {at}");
    let (_, gave, _) = direct::tick_held_by(tree, &on, &note, &how, &direct::push);
    // each refusal said once a key of the hand-ins that gave it (465 T18, f91; f92): those an earlier line gave for them dropped
    let keys = keys(&lane, &on);
    let mut said: Vec<(String, BTreeSet<String>, BTreeSet<String>)> = Vec::new();
    for (w, from) in gave {
        let i = said
            .iter()
            .position(|(x, _, _)| *x == w)
            .unwrap_or_else(|| {
                said.push((w, BTreeSet::new(), BTreeSet::new()));
                said.len() - 1
            });
        for c in from {
            said[i].1.extend(keys.get(&c).cloned());
            said[i].2.insert(c);
        }
    }
    said.retain(|(w, rode, _)| !said_before(&lane, rode, w));
    if said.is_empty() {
        return Ok(());
    }
    let gave_by: BTreeSet<&String> = said.iter().flat_map(|(_, _, c)| c).collect();
    let by: Vec<&HandIn> = on
        .iter()
        .copied()
        .filter(|h| gave_by.contains(&h.commit))
        .collect();
    let why: Vec<&String> = said.iter().map(|(w, _, _)| w).collect();
    let rode: BTreeSet<&String> = said.iter().flat_map(|(_, r, _)| r).collect();
    let keyed: serde_json::Map<String, serde_json::Value> =
        said.iter().map(|(w, r, _)| (w.clone(), json!(r))).collect();
    let told = format!(
        "lane: {} reached main by another route, but not every tick ({at}): {} - tick each by `make tick F= T= NOTE=`",
        super::named(&by),
        why.iter().map(|w| w.as_str()).collect::<Vec<_>>().join("; ")
    );
    l.append(
        "owed",
        &json!({"why": OWED, "at": at, "line": told, "refusals": why, "batches": rode, "keyed": keyed}),
    )
}

/// The key each of `on` rode, by its commit: its latest batch whose `changes` name its commit, or, for one no batch names, its own
/// commit (f91).
fn keys(lane: &[serde_json::Value], on: &[&HandIn]) -> std::collections::BTreeMap<String, String> {
    let batches = log::batches(lane);
    on.iter()
        .map(|h| {
            let key = batches
                .iter()
                .rev()
                .find(|b| b.changes.iter().any(|c| log::names(&h.commit, c)))
                .map_or_else(|| h.commit.clone(), |b| b.id.clone());
            (h.commit.clone(), key)
        })
        .collect()
}

/// Whether refusal `w` was said before for every key of `rode` - the keys of the hand-ins that gave it (f92) - (f91 (2): every, not
/// any): each key has an `owed` line [`OWED`] of `lane` that gave `w` for it - by its `keyed` entry for `w` (f92); a line from
/// before `keyed`, by its `refusals` (465 T18) or, from before them, its text, and naming the key in its `batches` or, from before
/// them, its `at`. An empty `rode` was said for nothing.
pub(super) fn said_before(lane: &[serde_json::Value], rode: &BTreeSet<String>, w: &str) -> bool {
    let gave: Vec<&serde_json::Value> = lane
        .iter()
        .filter(|x| x["event"] == "owed" && x["why"] == OWED)
        .filter(|x| {
            x["refusals"].as_array().map_or_else(
                || x["line"].as_str().is_some_and(|t| t.contains(w)),
                |r| r.iter().any(|y| y == w),
            )
        })
        .collect();
    let keyed = |x: &serde_json::Value, k: &str| match x["keyed"].as_object() {
        Some(by) => by
            .get(w)
            .and_then(serde_json::Value::as_array)
            .is_some_and(|b| b.iter().any(|y| y == k)),
        None => x["batches"]
            .as_array()
            .map_or_else(|| x["at"].as_str() == Some(k), |b| b.iter().any(|y| y == k)),
    };
    !rode.is_empty() && rode.iter().all(|k| gave.iter().any(|x| keyed(x, k)))
}

/// THE STEP'S TICKS (`super::step`, before it deletes the landed hand-ins' done refs): asked of the coordinator's tree's `origin/main` first, so a
/// step with nothing to tick brings no tree; else the lane's tree brought to `origin/main` and [`tick`] there.
///
/// # Errors
///
/// The tree could not be brought, or an `owed` line could not be written.
pub(super) fn at_step(
    l: &Lane,
    hand_ins: &[HandIn],
    landed: &BTreeSet<String>,
) -> Result<(), String> {
    let all = all_hand_ins(l.common);
    let coordinator = l.coordinator_tree();
    // AN EJECTED HAND-IN ITS REPAIR LANDED (468 T127, `log::repaired_on`): read landed here, by its repair's id, and ticked
    let pool = log::lines_of(&l.common.join(l7r_shared::builder_queue::LOG));
    let lane = log::read(l.common);
    let mut landed = landed.clone();
    landed
        .extend(log::repaired_on(&coordinator, "origin/main", hand_ins, &lane, &pool).into_keys());
    let fixed = repaired(&landed, &lane);
    let staging = staging_tip(l, &coordinator);
    let at_main = ("origin/main", staging.as_deref());
    if open_on(&coordinator, at_main, (hand_ins, &all), (&landed, &fixed)).is_empty() {
        return Ok(());
    }
    let tree = super::bring::reset(l, "the step")?;
    tick(l, &tree, "the step", hand_ins, &landed)
}

/// Those of `landed` the lane's log reads ejected: put there only by [`at_step`] for their repair's landing (468 T127), every
/// other reader's set leaving the ejected out (`log::landed_on`, 461 T136).
fn repaired(landed: &BTreeSet<String>, lane: &[serde_json::Value]) -> BTreeSet<String> {
    landed
        .iter()
        .filter(|c| l7r_shared::lane_log::ejected(c, lane))
        .cloned()
        .collect()
}
