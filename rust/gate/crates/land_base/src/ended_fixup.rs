// A fix-up whose batch the lane ended, closed. The lane can end a batch while its fix-up is still being built, and the fix-up is then
// handed in for a batch that is gone. A carry run outside the clone keeps a done ref for the clone's own carry (`spent` in
// `rust/gate/crates/land_carry/src/carry.rs`), which never comes for such a fix-up: its tasks would read as waiting on a carry for
// good, and `make repair-moot` would refuse the entry as a batch's fix-up.
//
// So a fix-up's commit is closed where its batch has ended, by a `landed` or `stop` line for it in the lane's log
// (`lane_log::state_of`, the one mapping): its done refs are parked at `refs/karo/fixup-ended/<batch>` (`park` in
// `rust/gate/crates/land_carry/src/folded.rs`), off the refs a carry spends, the commit still kept. Two callers ask it: the carry of
// such a commit, from any tree, and `make repair-moot` of such an entry (`rust/gate/crates/lane_dispatch/src/moot.rs`, a crate that
// builds on this one).

use std::path::Path;

use karo_lane::lane_log::{state_of, BatchState};
use karo_lane::repair_type;
use karo_text::names::POOL_LOG;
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
    let dir = karo_text::names::lane_dir(common);
    let entry = lines(&dir.join(repair_type::FILE))
        .into_iter()
        .find(|e| e["kind"] == repair_type::FIXUP && e["repair"] == id)?;
    let batch = entry["batch"].as_str()?.to_owned();
    let own: Vec<Value> = lines(&dir.join(karo_text::names::LANE_LOG))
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
