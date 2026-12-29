// WHAT CAME OF WHAT: the tasks each filing came of, a line a filing, kept whether or not work is designated. The designated work's own
// record of it ([`super::designated::Designated::parents`]) ends with the designation, and a feature's price is held to for longer.
// PROCESS: WORK_PRICED_BEFORE_START.spend_beside_share

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::Path;

use serde_json::{json, Value};

// The record, in the git common directory.
pub const FILE: &str = "karo-came-of.jsonl";

// The task `name` written down as come of `parents`; nothing where it came of none.
//
// # Errors
// The record's path and the write's error.
pub fn record(common: &Path, name: &str, parents: &[String]) -> Result<(), String> {
    if parents.is_empty() {
        return Ok(());
    }
    let p = common.join(FILE);
    let line = json!({"name": name, "of": parents}).to_string() + "\n";
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&p);
    file.and_then(|mut f| f.write_all(line.as_bytes()))
        .map_err(|e| format!("{}: {e}", p.display()))
}

// The tasks each task came of, by this record and the standing designation's.
#[must_use]
pub fn read(common: &Path) -> BTreeMap<String, Vec<String>> {
    let designated = super::designated::read(common);
    let mut all = designated.map(|d| d.parents).unwrap_or_default();
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    for l in text.lines() {
        let row: Value = serde_json::from_str(l).unwrap_or_default();
        let name = row["name"].as_str().unwrap_or_default().to_owned();
        all.entry(name)
            .or_default()
            .extend(super::words_of(&row["of"]));
    }
    all
}

// Every task that came of the features `keys`, itself or through others, their own tasks not among them.
#[must_use]
pub fn of_features(
    of: &BTreeMap<String, Vec<String>>,
    keys: &BTreeSet<String>,
) -> BTreeSet<String> {
    let own = |n: &str| n.split_once(' ').is_some_and(|(k, _)| keys.contains(k));
    let mut in_it: BTreeSet<String> = BTreeSet::new();
    loop {
        let more: Vec<String> = of
            .iter()
            .filter(|(n, _)| !own(n) && !in_it.contains(*n))
            .filter(|(_, ps)| ps.iter().any(|p| own(p) || in_it.contains(p)))
            .map(|(n, _)| n.clone())
            .collect();
        if more.is_empty() {
            return in_it;
        }
        in_it.extend(more);
    }
}

#[cfg(test)]
mod tests;
