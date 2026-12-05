//! A SUPERSEDED BATCH'S FIX-UP FOLDED INTO THE NEXT ONE (feature 468 T58; lane-72 to lane-83, 2026-12-01/02). The lane ends a batch
//! awaiting its fix-up as superseded once `origin/main` holds its changes (the lane's `runner/run/fixup/stuck.rs`), and that fix-up's
//! work was then kept under the tasks' done refs for a carry by hand (468 T39). Its reds were still red on `develop`, so the next
//! batch's gate met them again and the lane asked a second fix-up for them: two builders wrote one fix, and each hand carry
//! (467 T44, 468 T57, 463 T125, 474 T34) stopped on 1 to 10 conflicts against the other's. Measured from `lane.jsonl`: r126 kept at
//! 04:40:12Z, r127 asked for the same lint and coverage units 13 s later; r124's, r126's, r127's and r128's units overlap.
//!
//! So the NEXT fix-up the lane asks takes the superseded one's reds (the lane's `runner/run/fixup/fold.rs`, one [`EVENT`] line a
//! fix-up folded, `repair` and `batch` the superseded one's, `into` the new repair, `into_batch` its batch), and a commit the folded
//! fix-up made is PARKED ([`park`]): moved off the done refs, which a carry spends, to [`KEPT`] under its batch - kept, never
//! carried, named to the new fix-up's builder as its head start. A folded fix-up handed in after the fold is parked the same way
//! (`hand_in/fixup/ended.rs`). Its one writer is the lane; this crate holds the names, so the hand-in (which cannot build on the
//! lane) reads the same ones.

use std::path::Path;

use l7r_shared::lane_wake;
use serde_json::Value;

use super::unfinished::{git, lines};

/// The lane log's event of a fix-up folded into the next one.
pub const EVENT: &str = "folded";
/// Where a superseded batch's fix-up commit is kept, its batch after it - the name the lane's `end/carry.rs` keeps an ended batch's
/// fix-up under, so one listing finds both.
pub const KEPT: &str = "refs/l7r/fixup-ended/";
/// The tasks' done refs, which a carry spends.
const DONE: &str = "refs/l7r/done/";

/// The repair `id` was folded into and that repair's batch: the last [`EVENT`] line of the lane's log under the git common
/// directory `common` naming it with an `into`; none where it was not folded.
#[must_use]
pub fn into(common: &Path, id: &str) -> Option<(String, String)> {
    let file = lane_wake::dir(common).join(lane_wake::FILE);
    let text = std::fs::read_to_string(file).unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|l| l["event"] == EVENT && l["repair"] == id)
        .filter_map(|l| {
            let r = l["into"].as_str()?.to_owned();
            let b = l["into_batch"].as_str().unwrap_or_default().to_owned();
            Some((r, b))
        })
        .next_back()
}

/// The commit `sha` of batch `batch`'s folded fix-up PARKED from `dir` (any tree of the clone): each done ref at it deleted and the
/// commit kept at [`KEPT`]`<batch>` - the done refs moved, none where no done ref stood at it (a carry already spent them, or
/// none was written). A ref git will not move is left standing and not named.
#[must_use]
pub fn park(dir: &Path, sha: &str, batch: &str) -> Vec<String> {
    let listed = git(
        dir,
        &[
            "for-each-ref",
            "--format=%(refname)",
            "--points-at",
            sha,
            DONE,
        ],
    );
    let refs = listed.map(|(_, out)| lines(&out)).unwrap_or_default();
    if refs.is_empty() {
        return refs;
    }
    let kept = format!("{KEPT}{batch}");
    if !matches!(git(dir, &["update-ref", &kept, sha]), Ok((0, _))) {
        return Vec::new();
    }
    refs.into_iter()
        .filter(|r| matches!(git(dir, &["update-ref", "-d", r, sha]), Ok((0, _))))
        .collect()
}

#[cfg(test)]
mod tests;
