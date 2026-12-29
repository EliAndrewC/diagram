// A superseded batch's fix-up, folded into the next one. The lane ends a batch that awaits its fix-up as superseded once
// `origin/main` holds its changes (`rust/gate/crates/lane_batch/src/run/fixup/stuck.rs`). Its reds are still red on `develop`, so the
// next batch's gate meets them again. Were each fix-up left to stand alone, two builders would write one fix, and carrying the first
// by hand would conflict with the second.
//
// So the next fix-up that the lane asks takes over the superseded one's reds (`fold.rs` beside that file), and the lane writes one
// [`EVENT`] line for each fix-up folded: `repair` and `batch` name the superseded one, `into` and `into_batch` the new one. A commit
// the folded fix-up had made is parked ([`park`]): moved off the done refs, which a carry spends, to [`KEPT`] under its batch. There
// it is never carried, and the new fix-up's builder is told of it as a head start. A folded fix-up handed in after the fold is parked
// the same way (`rust/gate/crates/land_hand_in/src/hand_in/fixup/ended.rs`).
//
// Only the lane writes the event. The names stand in this crate because the hand-in, which cannot build on the lane, reads them too.

use std::path::Path;

use serde_json::Value;

use super::unfinished::git;

// The lane log's event for a fix-up folded into the next one.
pub const EVENT: &str = "folded";
// Where a superseded batch's fix-up commit is kept, followed by the batch's name. The lane keeps the fix-up of an ended batch under the
// same prefix (`rust/gate/crates/lane_batch/src/fixup_carry.rs`), so one listing finds both.
pub const KEPT: &str = "refs/karo/fixup-ended/";

// The repair that `id` was folded into, and that repair's batch: from the last [`EVENT`] line for `id` that names an `into`, in the
// lane's log under the git common directory `common`. None where it was not folded.
#[must_use]
pub fn into(common: &Path, id: &str) -> Option<(String, String)> {
    let file = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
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

// Parks the commit `sha` of batch `batch`'s folded fix-up, from `dir` (any tree of the clone): keeps it at [`KEPT`]`<batch>` and
// deletes each done ref and task branch that stood at it ([`super::carry::kept_at`]). Returns the refs deleted, which are none where
// no ref stood at it: a carry spent them already, or none was written. A ref that is not deleted is left standing and not named.
#[must_use]
pub fn park(dir: &Path, sha: &str, batch: &str) -> Vec<String> {
    let mut refs: Vec<String> = super::carry::kept_at(dir, sha)
        .map(|kept| kept.into_iter().map(|r| r.refname).collect())
        .unwrap_or_default();
    refs.dedup();
    if refs.is_empty() {
        return refs;
    }
    let kept = format!("{KEPT}{batch}");
    if !matches!(git(dir, &["update-ref", &kept, sha]), Ok((0, _))) {
        return Vec::new();
    }
    refs.into_iter()
        // `delete` spares a branch that a tree stands on, or whose tasks a tree holds
        .filter(|r| karo_lane::task_refs::delete(dir, r, sha) == Ok(true))
        .collect()
}

#[cfg(test)]
mod tests;
