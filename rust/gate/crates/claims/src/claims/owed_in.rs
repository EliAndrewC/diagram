// THE CLAIMS A CHANGE STILL OWES, READ BEFORE THE GATE (497 T59): the claims gate's own owed reading (`index::owed` over the rows now,
// the index and the page store a landing reads, as `carry::classified` asks it) narrowed to the claims a change's files bear on - its
// unit's file (the reading the lane's attribution gives a gate's `owed (<why>): <key>` row), or a question page the claim's check reads
// (`bundle::read_pages`: its cited pages and those their pointers reach), so a claim owed because a change edited its page is that
// change's too. The hand-in says them on the lane's owed line (`land_hand_in`'s `hand_in/claims_owed.rs`) and a snapshot batch holds
// their change out before its gate (`lane_batch`'s `run/snapshot/claims_owed.rs`), less the claims a check in flight is judging
// ([`in_flight_keys`]). WHY: 496 T12 (3663bb8b34) was handed in owing impl-drift on 2 claims, told only in its report; lane-621's
// first attempt met them at claims-gate.sh after 14.3 minutes, 11 changes in it (2026-12-20T05:54Z).

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

use crate::record::repo::Fail;

use super::index::{current, owed, QUESTIONS};

// A claim owed a check, the gate's key and why, and the files of those asked about that it is owed through.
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

// Whether `f` lies under a path the claims read: the engine and procedures the gate's base read takes (`report::BASE_PATHS`) or the
// question pages.
fn read_by_claims(f: &str) -> bool {
    super::report::BASE_PATHS
        .iter()
        .chain(std::iter::once(&QUESTIONS))
        .any(|b| f == *b || f.starts_with(&format!("{b}/")))
}

// Each claim owed a check at `root` that one of `files` bears on, in the gate's order; none where `root` holds no engine
// (claims-gate.sh is silent there) or no file of `files` lies under a path the claims read, so a hand-in of specs alone reads nothing.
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

// The claims the checks in flight at `root` judge (`flight::live`): each live bundle's `units.json` keys (impl-drift's) or
// `triage.json`'s `units` (claims-triage's). A bundle whose keys cannot be read covers no claim, so an owed claim no readable bundle
// names still holds its change: the gate would wait out every check in flight and refuse it all the same.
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
