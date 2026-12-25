// The claims that a change still owes a check, read before the gate runs, because the gate itself meets them only after many minutes and
// then refuses every other change beside this one.
//
// This is the claims gate's own reading (`index::owed`, over the index and page store that a landing reads), narrowed to the claims that
// the change's files bear on: a claim whose unit is in one of the files, or whose check reads one of them as a question page
// (`bundle::read_pages`: the pages it cites and those their pointers reach). A claim owed because a change edited its page is thus that
// change's too.
//
// A hand-in names these claims on the lane's owed line (`land_hand_in`'s `hand_in/claims_owed.rs`). A snapshot batch holds their change
// out before its gate (`lane_snapshot`'s `run/snapshot/claims_owed.rs`), except for claims that a check in flight is judging
// ([`in_flight_keys`]).

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

use crate::record::repo::Fail;

use super::index::{current, owed, QUESTIONS};

// A claim owed a check: the gate's key, the reason, and which of the files asked about it is owed through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owed {
    pub key: String,
    pub why: String,
    pub by: Vec<String>,
}

// The unit file a claim's key names: what stands before its `::`.
fn unit_of(key: &str) -> &str {
    key.split_once("::").map_or(key, |(u, _)| u)
}

// Does `f` lie under a path that the claims read: the engine and procedures (`report::BASE_PATHS`), or the question pages?
fn read_by_claims(f: &str) -> bool {
    super::report::BASE_PATHS
        .iter()
        .chain(std::iter::once(&QUESTIONS))
        .any(|b| f == *b || f.starts_with(&format!("{b}/")))
}

// Each claim owed a check at `root` that one of `files` bears on, in the gate's order. None where `root` holds no engine, since
// `claims-gate.sh` asks nothing there, or where none of `files` lies under a path the claims read, so that a hand-in of specs alone
// costs no reading.
//
// # Errors
//
// Where the rows, the index or the store cannot be read.
pub fn owed_in(root: &Path, files: &[String]) -> Result<Vec<Owed>, Fail> {
    if !root.join("rust/phases").is_dir() || !files.iter().any(|f| read_by_claims(f)) {
        return Ok(Vec::new());
    }
    let qdir = root.join(QUESTIONS);
    let cur = current(root, &qdir)?;
    let index = super::landing::read(root)?.index;
    let store = super::landing::store(root)?;
    let due = owed(&cur, &index, Some(&qdir), Some(&store))?;
    let mut out = Vec::new();
    for (key, why) in due {
        let pages: Vec<String> = cur.get(&key).map_or_else(Vec::new, |row| {
            super::bundle::read_pages(&row.claim, &qdir)
                .into_iter()
                .map(|p| format!("{QUESTIONS}/{p}"))
                .collect()
        });
        let by: Vec<String> = files
            .iter()
            .filter(|f| *f == unit_of(&key) || pages.contains(f))
            .cloned()
            .collect();
        if !by.is_empty() {
            out.push(Owed { key, why, by });
        }
    }
    Ok(out)
}

// The claims that the checks in flight at `root` are judging (`flight::live`): the keys of each live bundle's `units.json` (impl-drift's)
// or of `units` in its `triage.json` (claims-triage's). A bundle whose keys cannot be read covers no claim, so a change that owes one
// is still held; let through, it would wait out every check in flight at the gate and be refused all the same.
// PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out
#[must_use]
pub fn in_flight_keys(root: &Path) -> BTreeSet<String> {
    let live = super::flight::live(root, super::flight::now()).unwrap_or_default();
    live.iter()
        .flat_map(|b| bundle_keys(Path::new(b)))
        .collect()
}

// The claim keys a bundle directory names; none where it holds neither file in a form that reads.
fn bundle_keys(dir: &Path) -> Vec<String> {
    let read = |name: &str| {
        std::fs::read_to_string(dir.join(name))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    };
    let units = read("units.json").or_else(|| read("triage.json").map(|t| t["units"].clone()));
    units
        .and_then(|u| u.as_object().map(|m| m.keys().cloned().collect()))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
