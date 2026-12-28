// A superseded batch's fix-up handed in. The lane's runner ends a batch awaiting its fix-up as superseded once `origin/main` holds
// every change of it (`rust/gate/crates/lane_batch/src/run/fixup/stuck.rs`), its ref deleted and its entry closed, while its
// fix-up's builder may still be at work in the tree. Refused as an entry no longer open, the work would stay uncommitted in a pool
// tree, where no hand commit is allowed. Here instead:
//
// 1. The batch the entry asked for is read as ended superseded: a `landed` line of the lane's log for it whose `ended` `why` is
//    [`SUPERSEDED`]. Else this is no case of it, and the entry's own refusal stands.
// 2. The tree's own refusals are asked (`Found::unfit`), each said after what happened to the batch.
// 3. The work is staged whole and committed as one commit on the tree's HEAD, the batch as carried. No first pass is asked: the
//    commit goes onto no ref the lane reads, and the carry that brings it anywhere asks that landing's own.
// 4. It is kept (`Found::kept_for_carry`): the tasks' done refs at it, its `done` line naming the closed entry, the tree released.
//    But a fix-up the lane folded into a later batch's (`crate::folded`) is then parked off those done refs at
//    `refs/l7r/fixup-ended/<batch>` and named as that fix-up's head start: that builder owes the same reds, so a carry of this
//    commit would conflict with its fix of them.

use std::path::Path;
use std::time::SystemTime;

use l7r_gate_core::Reply;
use l7r_gate_task_brief::builder_done::Found;
use l7r_queue::builder_queue::repairs;
use serde_json::Value;

use crate::folded;

use super::super::super::unfinished::git;
use super::super::{lined, must, said, stepped, Hand};
use super::settle;

// The `why` of the `ended` object of a batch the lane ended as superseded (a copy of the lane's `stuck::SUPERSEDED`: this crate
// cannot build on the lane's).
pub const SUPERSEDED: &str = "superseded";

// A JSON-lines file's objects: none for a missing file, a torn line skipped.
fn lines(file: &Path) -> Vec<Value> {
    std::fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect()
}

// The batch the fix-up entry `id` was filed for under the git common directory `common`, where the lane ended it as superseded
// (the module's doc, 1).
pub fn superseded(common: &Path, id: &str) -> Option<String> {
    let dir = common.join(l7r_text::names::LANE_DIR);
    let entry = lines(&dir.join(repairs::FILE))
        .into_iter()
        .find(|e| e["kind"] == repairs::FIXUP && e["repair"] == id)?;
    let batch = entry["batch"].as_str()?.to_owned();
    lines(&dir.join(l7r_text::names::LANE_LOG))
        .iter()
        .any(|l| {
            l["event"] == "landed"
                && l["batch"] == batch.as_str()
                && l["ended"]["why"] == SUPERSEDED
        })
        .then_some(batch)
}

// The fix-up of the superseded `batch` handed in (the module's doc, 2-4), `id` its entry.
pub fn handed(f: &Found, id: &str, batch: &str) -> Result<Reply, String> {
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
    let mut kept = match f.kept_for_carry(&sha) {
        Ok(kept) => kept,
        Err(refusal) => return Ok(refusal),
    };
    // folded into a later fix-up, which owes its reds now: parked off the done refs, never left to a carry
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
