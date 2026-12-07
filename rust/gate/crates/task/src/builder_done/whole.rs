//! A BUILD HALF'S HAND-IN NEVER WAITS SILENTLY (feature 465 T12). A build half's commit is kept off `staging` at its done ref until
//! its closing half hands in (461 T133, the land crate's `hand_in/staged.rs`); on 2026-11-30/12-01 461 T236 (1a0adc863f) and T248
//! (ef56e44934) were briefed `build-half`, reported the whole task built ("no closing half needed"), and were told `handed in to the
//! lane` - so no closing half was briefed, and neither commit reached `staging`, `develop` or main while 461 stayed open. Three rules:
//!
//! 1. [`kind`]: a build half whose message says it completes its task - a `Completes:` line, or the words "no closing half" - is a
//!    FIX's hand-in: its base `staging`'s tip, `staging` moved to it, its `done` line's base `staged`. Taken over refusing the claim
//!    (the coordinator's other road, 2026-12-01): the builder that built the whole task has the context to stand by it, and the
//!    tier review reads its Decisions list as it reads a fix's; a refusal would send a fresh closing half to re-read work already
//!    done. A measurement's `Completes:` line is its own rule (464 T69) and keeps its kind.
//! 2. [`lane_line`]: any other build half is told, where a hand-in's `handed in to the lane` stood, that its commit is NOT on
//!    `staging` and waits on its closing half, with that brief's command.
//! 3. [`off_staging`]: THE CHECK - every done ref whose commit neither `staging` nor `origin/main` holds (by the carried rule,
//!    `held_by`), each named with what it waits on: a build half's closing half; a lane fix-up or repair (its `done` line's
//!    `repair_of`, its base not `staged`) its batch, which carries it onto `staging` at its end (the lane's `fixup` `ended`); for any
//!    other, LOST WORK and the carry that puts it on `staging`. Said by every `make builder-done` and by `make builder-trees`; nothing
//!    where `staging` does not exist (the `origin` setting, where the lane lands from the done refs themselves). WHY the repair's own
//!    line (465 T16, lane-53's finding f90): r88's fix-up 05e00b3437 stood on neither branch while lane-50 ran (05:23-05:53Z
//!    2026-12-01), and LOST WORK would have ordered a carry duplicating the lane's own; a repair handed in to `staging` (`base`
//!    `staged`) that `staging` lacks is still lost work. A fix-up whose batch the lane has ENDED ([`ended`], 468 T63) waits on no
//!    batch: it is named with the `make repair-moot` that closes it (468 T62). WHY: at 468 T62's hand-in r124's 02c17b77dc
//!    (`refs/l7r/done/463-T115`, `468-T55`) was listed as waiting on lane-78, which had ended superseded at 04:17Z 2026-12-02.
//!    A fix-up the lane's end CARRIED, its copy a delta under a subject of its own, is held by that copy (`carried::copies`, 477
//!    T40: r299's 00a315b30e, carried as bdebc2702d, was named "none carries it").

use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use super::{dones, held_by, Done};

/// The branch a staged hand-in moves (the land crate's `branches::STAGING`, which this crate cannot name: land builds on it).
const STAGING: &str = "refs/heads/staging";
/// The kind a build half's brief names.
const BUILD_HALF: &str = "build-half";

/// Whether MSG's `body` says the hand-in completes its task (rule 1).
fn whole(body: &str) -> bool {
    body.lines()
        .any(|l| l.trim_start().starts_with("Completes:"))
        || body.to_lowercase().contains("no closing half")
}

/// The kind a hand-in is read as (rule 1): the brief's, but a build half claiming its whole task a fix.
pub(super) fn kind(kind: Option<String>, body: &str) -> Option<String> {
    match kind {
        Some(k) if k == BUILD_HALF && whole(body) => Some("fix".to_owned()),
        k => k,
    }
}

/// The closing half's brief for `feature`'s `tasks`.
fn closing(feature: &str, tasks: &str) -> String {
    format!("make builder-brief T={tasks} F={feature} KIND=closing-half")
}

/// The closing half's brief for the tasks the ref `refname` stands for in `all` (a task branch's each, 463 T152), the first's
/// feature the brief's and another feature's task named `<feature>:<task>` as `lane_log::own` reads it.
fn closing_of(all: &[Done], refname: &str) -> String {
    let split = |n: &str| {
        n.rsplit_once('-')
            .map_or((n.to_owned(), String::new()), |(f, t)| {
                (f.to_owned(), t.to_owned())
            })
    };
    let own: Vec<(String, String)> = all
        .iter()
        .filter(|d| d.refname == refname)
        .map(|d| split(&d.name))
        .collect();
    let lead = own.first().map_or(String::new(), |(f, _)| f.clone());
    let tasks: Vec<String> = own
        .iter()
        .map(|(f, t)| {
            if *f == lead {
                t.clone()
            } else {
                format!("{f}:{t}")
            }
        })
        .collect();
    closing(&lead, &tasks.join(","))
}

/// The line where `handed in to the lane` stands (rule 2): a build half's (`base` `start`) says it waits off `staging`; each task of
/// `also` built in full by the hand-in (468 T161) is named after it, passed over by `make builder-next` and the pool-idle Stop.
pub(super) fn lane_line(
    base: Option<&str>,
    feature: &str,
    tasks: &[String],
    also: &[String],
) -> String {
    if base == Some("start") {
        return format!("NOT on {STAGING}: a build half's commit waits on its closing half - {} - nothing reaches the lane until that hand-in; a build half that built the whole task says so in MSG (a Completes: line) and hands in again\n", closing(feature, &tasks.join(",")));
    }
    let mut line = "handed in to the lane (make lane for its place)\n".to_owned();
    for t in also {
        let _ = writeln!(line, "builder-done: {feature} {t} built in full by this hand-in (ALSO=): its own done ref and the commit's `Built here: {t}` line pass it over, its box open until its tick");
    }
    line
}

/// Each done commit's `done` lines on the pool's log under the git common directory `common`.
fn done_lines(common: Option<&Path>) -> Vec<Value> {
    common
        .map(|c| l7r_shared::lane_log::lines_of(&c.join(l7r_shared::builder_queue::LOG)))
        .unwrap_or_default()
        .into_iter()
        .filter(|l: &Value| l["event"] == "done")
        .collect()
}

/// The batch of the fix-up entry `id` under `common` where the lane's log has ENDED it (landed, however, or stopped:
/// `lane_log::state_of`, the one mapping the land crate's `ended_fixup::batch_ended` reads too, which this crate cannot name); none
/// for another kind of entry or a batch still running.
fn ended(common: Option<&Path>, id: &str) -> Option<String> {
    use l7r_shared::builder_queue::repairs;
    use l7r_shared::lane_log::{lines_of, state_of, BatchState};
    let dir = l7r_shared::lane_wake::dir(common?);
    let entry = lines_of(&dir.join(repairs::FILE))
        .into_iter()
        .find(|e| e["kind"] == repairs::FIXUP && e["repair"] == id)?;
    let batch = entry["batch"].as_str()?.to_owned();
    let own: Vec<Value> = lines_of(&dir.join(l7r_shared::lane_wake::FILE))
        .into_iter()
        .filter(|l| l["batch"] == batch.as_str())
        .collect();
    matches!(state_of(&own), BatchState::Landed | BatchState::Stopped).then_some(batch)
}

/// THE CHECK (rule 3): the done refs whose commit `staging` and `origin/main` both lack, one line each; "" where none, or where
/// `staging` does not exist.
#[must_use]
pub fn off_staging(clone: &Path) -> String {
    let at = super::git(clone, &["rev-parse", "-q", "--verify", STAGING]).1;
    if at.trim().is_empty() {
        return String::new();
    }
    off_staging_of(clone, dones(clone))
}

/// [`off_staging`] past its `staging` read, from the done refs' read (`dones`, whose failed start 462 T650 says, never as none).
pub(super) fn off_staging_of(clone: &Path, read: Result<Vec<Done>, String>) -> String {
    let all = match read {
        Ok(d) => d,
        Err(why) => return format!("builder-done: {why}\n"),
    };
    let shas: Vec<String> = all.iter().map(|d| d.sha.clone()).collect();
    let mut held = held_by(clone, STAGING, &shas);
    held.extend(held_by(clone, "origin/main", &shas));
    // 477 T40 (lane-254's r299): a fix-up the lane's end carried as a delta of its own, held by its copy's recorded carry
    let rest: Vec<String> = shas
        .iter()
        .filter(|s| !held.contains(*s))
        .cloned()
        .collect();
    for rev in [STAGING, "refs/remotes/origin/main"] {
        held.extend(super::carried::copies(clone, rev, &rest).into_keys());
    }
    // one line a ref (463 T152): a task branch stands for each of its tasks, `dones` giving one `Done` a task
    let mut off: Vec<&Done> = Vec::new();
    for d in all.iter().filter(|d| !held.contains(&d.sha)) {
        if !off.iter().any(|o| o.refname == d.refname) {
            off.push(d);
        }
    }
    if off.is_empty() {
        return String::new();
    }
    let common = l7r_shared::layout::common_dir(clone);
    let lines = done_lines(common.as_deref());
    let pool = common
        .as_deref()
        .map(l7r_shared::builder_pool::read)
        .unwrap_or_default();
    let off_count = off.len();
    let mut shown = off_count;
    let mut out = head(off_count);
    for d in off {
        let last = lines.iter().rev().find(|l| l["commit"] == d.sha.as_str());
        let field = |k: &str| last.and_then(|l| l[k].as_str());
        let base = field("base");
        let short = d.sha.get(..10).unwrap_or(&d.sha);
        let name = &d.refname;
        let _ = if base == Some("start") {
            writeln!(
                out,
                "  {name} {short} (a build half) - waits on its closing half: {}",
                closing_of(&all, name)
            )
        } else if let Some(r) = field("repair_of").filter(|_| base != Some("staged")) {
            if let Some(batch) = ended(common.as_deref(), r) {
                writeln!(
                    out,
                    "  {name} {short} (the lane's repair {r}) - its batch {batch} has ended, so none carries it: close it with make repair-moot R={r} REASON=\"<why it is moot, two words or more>\""
                )
            } else {
                writeln!(
                out,
                "  {name} {short} (the lane's repair {r}) - waits on its batch, which carries it: make lane"
            )
            }
        } else if lost(clone, &all, d, &pool) {
            writeln!(out, "  {name} {short} - NEVER REACHED STAGING (lost work): make carry COMMIT={} in a tree at staging, then make file-staged", d.sha)
        } else {
            shown -= 1;
            Ok(())
        };
    }
    if shown == 0 {
        return String::new();
    }
    out.replacen(&head(off_count), &head(shown), 1)
}

/// The check's first line, for `n` refs.
fn head(n: usize) -> String {
    format!("builder-done: {n} done commit(s) {STAGING} does not hold:\n")
}

/// Whether the ref `d` stands at is LOST WORK (468 T196): no task it stands for (`all`'s under its name) is held in `pool`, so no
/// hand-in is still to come, and its tip carries a commit, a merge's aside, that neither `staging` nor `origin/main` reaches. WHY:
/// 470 T125's hand-in named task/463-T035+T190 at 01670440b3, a take-main merge, as lost work while its builder was mid-hand-in
/// (its tree detached, so 463 T161's checked-out pass did not hold), and that hand-in's 992e0eccd2 reached staging a minute later.
/// A merge's own resolution is not read as a change: a take-main merge's content reaches staging through the hand-in. A git that
/// cannot answer reads as lost, so the notice is said, never dropped.
fn lost(clone: &Path, all: &[Done], d: &Done, pool: &[l7r_shared::builder_pool::Tree]) -> bool {
    let held = all.iter().filter(|o| o.refname == d.refname).any(|o| {
        let (f, t) = o.name.rsplit_once('-').unwrap_or_default();
        pool.iter().any(|h| {
            h.tasks
                .iter()
                .any(|x| *x == format!("{f}:{t}") || (h.feature == f && x == t))
        })
    });
    if held {
        return false;
    }
    let mut args = vec!["rev-list", "--no-merges", "-n1", d.sha.as_str(), "--not"];
    for rev in [STAGING, "refs/remotes/origin/main"] {
        if super::git(clone, &["rev-parse", "-q", "--verify", rev]).0 {
            args.push(rev);
        }
    }
    let (ok, carried, _) = super::git(clone, &args);
    !ok || !carried.trim().is_empty()
}
