// A FIX-UP WHOSE BATCH THE LANE ENDED, CLOSED (feature 468 T62; lane-78's r124, 2026-12-02). The lane ended lane-78 as superseded
// at 04:17:07Z while its fix-up r124 was still being built; the builder handed it in at 04:27:08Z (02c17b77dc, kept under the done
// refs `refs/l7r/done/463-T115` and `468-T55` for a carry, `hand_in/fixup/ended.rs`), and 463 T125's builder carried it onto
// `staging` from its pool tree as d843609b5f, which landed and was ticked (18013cc957). The done refs stayed: a carry run outside
// the clone keeps a done ref for the clone's own carry (`carry.rs`'s `spent`, 451 T404), which never comes for a fix-up whose batch
// is gone - so the tasks read as waiting on a carry for good, and `make repair-moot` refused the entry as "a batch's fix-up" though
// its batch had ended.
//
// So a fix-up's commit is CLOSED where its batch has ended - a `landed` or `stop` line for it in the lane's log
// (`lane_log::state_of`, the one mapping): its done refs PARKED by T58's [`super::folded::park`] at `refs/l7r/fixup-ended/<batch>` - off
// the refs a carry spends, the commit still kept. Two callers: the carry of such a commit from any tree (`carry.rs`), and
// `make repair-moot` of such an entry (the lane's `moot.rs`, which cannot be read from here: the lane builds on this crate).

use std::path::Path;

use l7r_shared::builder_queue::repairs;
use l7r_shared::lane_log::{state_of, BatchState};
use l7r_shared::names::POOL_LOG;
use serde_json::Value;

// A JSON-lines file's objects: none for a missing file, a torn line skipped.
fn lines(file: &Path) -> Vec<Value> {
    std::fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect()
}

// The batch the fix-up entry `id` was filed for under the git common directory `common`, where the lane's log has ENDED it (landed,
// however, or stopped); none for another kind of entry, or a batch still running or awaiting its fix-up.
#[must_use]
pub fn batch_ended(common: &Path, id: &str) -> Option<String> {
    let dir = l7r_shared::names::lane_dir(common);
    let entry = lines(&dir.join(repairs::FILE))
        .into_iter()
        .find(|e| e["kind"] == repairs::FIXUP && e["repair"] == id)?;
    let batch = entry["batch"].as_str()?.to_owned();
    let own: Vec<Value> = lines(&dir.join(l7r_shared::names::LANE_LOG))
        .into_iter()
        .filter(|l| l["batch"] == batch.as_str())
        .collect();
    matches!(state_of(&own), BatchState::Landed | BatchState::Stopped).then_some(batch)
}

// The fix-up `sha` was handed in for, where its batch has ended: the entry's id and its batch - a `done` line of the pool's log
// naming the commit with a `repair_of` whose batch [`batch_ended`].
#[must_use]
pub fn of_commit(common: &Path, sha: &str) -> Option<(String, String)> {
    lines(&common.join(POOL_LOG))
        .iter()
        .filter(|l| l["event"] == "done" && l["commit"] == sha)
        .find_map(|l| {
            let id = l["repair_of"].as_str()?;
            batch_ended(common, id).map(|b| (id.to_owned(), b))
        })
}

// The commits handed in for the fix-up `id` (its `done` lines' `commit`s, once each in order) under `common`.
#[must_use]
pub fn commits(common: &Path, id: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for l in lines(&common.join(POOL_LOG)) {
        let answers = l["event"] == "done" && l["repair_of"] == id;
        if let Some(c) = l["commit"]
            .as_str()
            .filter(|c| answers && !out.iter().any(|o| o == c))
        {
            out.push(c.to_owned());
        }
    }
    out
}

#[cfg(test)]
mod tests;
