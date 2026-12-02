//! A SUPERSEDED BATCH'S FIX-UP HANDED IN (feature 468 T39; lane-72, repair r112, 2026-12-01): the lane's runner ends a batch awaiting
//! its fix-up as superseded once `origin/main` holds every change of it (the lane's `runner/run/fixup/stuck.rs`, 464 T158) - its
//! ref deleted, its entry closed - and its fix-up's builder may still be at work in the tree (held for it since 468 T38). The
//! entry's step 1 then refused the hand-in ("that entry is no longer open") and left the work uncommitted in a pool tree, where no
//! hand commit is allowed, so the carry the batch's end names had no commit to carry. Here instead:
//!
//! 1. the batch the entry asked for is read ENDED AS SUPERSEDED - a `landed` line of the lane's log for it whose `ended` `why` is
//!    [`SUPERSEDED`] - else this is no case of it, and the entry's own refusal stands;
//! 2. the tree's own refusals (`Found::unfit`), each said after what happened to the batch;
//! 3. the work staged whole and committed as ONE commit on the tree's HEAD (the batch as carried) - NO first pass: the commit goes
//!    onto no ref the lane reads, and the carry that brings it anywhere asks that landing's own;
//! 4. kept (`Found::kept_for_carry`): the tasks' done refs at it, its `done` line naming the closed entry, the tree released - but a
//!    fix-up the lane FOLDED into a later batch's (468 T58, `crate::land::folded`) is then parked off those done refs at
//!    `refs/l7r/fixup-ended/<batch>` and named as that fix-up's head start: that builder owes the same reds, so a carry of this
//!    commit would meet its fix of them in conflict (467 T44, 468 T57, 463 T125, 474 T34).

use std::path::Path;
use std::time::SystemTime;

use l7r_gate_core::Reply;
use l7r_gate_task::builder_done::Found;
use l7r_shared::builder_queue::repairs;
use l7r_shared::lane_wake;
use serde_json::Value;

use crate::land::folded;

use super::super::super::unfinished::git;
use super::super::{lined, must, said, stepped, Hand};
use super::settle;

/// The `why` of the `ended` object of a batch the lane ended as superseded (a copy of the lane's `stuck::SUPERSEDED`: this crate
/// cannot build on the lane's).
pub(super) const SUPERSEDED: &str = "superseded";

/// A JSON-lines file's objects: none for a missing file, a torn line skipped.
fn lines(file: &Path) -> Vec<Value> {
    std::fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect()
}

/// The batch the fix-up entry `id` was filed for under the git common directory `common`, where the lane ended it as superseded
/// (the module's doc, 1).
pub(super) fn superseded(common: &Path, id: &str) -> Option<String> {
    let dir = common.join(lane_wake::DIR);
    let entry = lines(&dir.join(repairs::FILE))
        .into_iter()
        .find(|e| e["kind"] == repairs::FIXUP && e["repair"] == id)?;
    let batch = entry["batch"].as_str()?.to_owned();
    lines(&dir.join(lane_wake::FILE))
        .iter()
        .any(|l| {
            l["event"] == "landed"
                && l["batch"] == batch.as_str()
                && l["ended"]["why"] == SUPERSEDED
        })
        .then_some(batch)
}

/// The fix-up of the superseded `batch` handed in (the module's doc, 2-4), `id` its entry.
pub(super) fn handed(f: &Found, id: &str, batch: &str) -> Result<Reply, String> {
    let tree = f.tree();
    let what = format!("hand-in: batch {batch} was ended by the lane as superseded (its changes all on origin/main by another route), so fix-up {id}'s work goes onto no batch");
    let ready = lined(f, "ready", || {
        Ok(f.unfit()
            .map_or(Ok(()), |why| Err(said(format!("{what}; {why}"), 2))))
    })?;
    if let Err(refusal) = ready {
        return Ok(refusal);
    }
    let began = SystemTime::now();
    let settled = settle(f);
    stepped(f, "settle", began, i32::from(settled.is_err()));
    let message = settled?;
    let made = lined(f, "commit", || {
        let (rc, out) = git(tree, &["commit", "-q", "-F", &message.to_string_lossy()])?;
        if rc != 0 {
            must(tree, &["reset", "-q"])?;
            return Ok(Err(said(format!("{what}; git commit failed in {} - nothing committed, nothing left staged, the tree still held:\n{}\n", tree.display(), out.trim()), 1)));
        }
        must(tree, &["rev-parse", "HEAD"]).map(Ok)
    })?;
    let sha = match made {
        Ok(sha) => sha,
        Err(refusal) => return Ok(refusal),
    };
    let base = must(tree, &["rev-parse", "HEAD^"])?;
    let began = SystemTime::now();
    let mut kept = f.kept_for_carry(&sha);
    // 468 T58: folded into a later fix-up, which owes its reds now - parked off the done refs, never left to a carry
    let parked = folded::into(f.common(), id).map(|(r, b)| {
        let moved = folded::park(f.common(), &sha, batch);
        format!(
            "; folded into fix-up {r} (batch {b}), which owes its reds now: parked at {}{batch}, off the done refs a carry spends ({}) - no carry; {r}'s builder takes it as a head start: git cherry-pick -n {sha}",
            folded::KEPT,
            moved.join(", ")
        )
    });
    stepped(f, "keep", began, kept.code);
    kept.stdout = format!(
        "{what}: committed as {} on the batch as carried, {}, and kept for a carry{}\n{}",
        Hand::short(&sha),
        Hand::short(&base),
        parked.unwrap_or_default(),
        kept.stdout
    );
    Ok(kept)
}
