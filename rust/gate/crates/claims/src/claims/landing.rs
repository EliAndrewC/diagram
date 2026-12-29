// The claims index as a landing reads it.
//
// A builder's karo-gate can hold other builders' uncommitted code, and the answer of a triage run by such a build is no answer for a
// landing whose code differs. That triage has already overwritten the row's fingerprints with those of the tree it judged, so the row
// alone no longer shows what the claim was compared with, and every such claim would owe a full impl-drift. The earlier state is still
// in git: the index's history holds the row as the last clean build left it, and the store's history holds its pages' snapshots. So a
// landing, and nothing else, reads each such row at the fingerprints of its last clean answer, and the claim is owed whatever the
// landing's own build finds between that answer and the tree: nothing, a triage, or impl-drift. A row with no clean answer within the
// history read stays as it is and owes impl-drift ([`super::index::owed`]).

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Map, Value};

use super::index::{load_map, Index, Landing, Store, INDEX, STORE};
use crate::record::repo::{git, Fail};

// How many commits of the index's history are searched for a row's last clean answer, as many as [`super::triage::checked_at`] reads.
const WALK: &str = "-n60";
// The fields that a triage's clear writes of a row ([`super::triage::record_triage`], `record_cleared`, `clear_page_moves`), so the ones
// to put back when its answer is withdrawn. A triage does not write the others (the verdict, its note and date, the claim as said, the
// blocks it rests on), and they stay.
const ANSWER: [&str; 10] = [
    "research", "pages", "section", "code", "core", "reads", "triaged", "cleared", "triage",
    "build",
];

// The index and the page snapshots as this run reads them, and each claim whose answer was withdrawn, with the uncommitted files that
// the build which gave it held.
pub struct Read {
    pub index: Index,
    pub store: Store,
    pub mixed: BTreeMap<String, Vec<String>>,
}

// Puts the triage answer of `row` back to that of `base`.
fn withdraw(row: &mut Map<String, Value>, base: &Value) {
    for f in ANSWER {
        match base.get(f) {
            Some(v) => row.insert(f.to_owned(), v.clone()),
            None => row.shift_remove(f),
        };
    }
}

// The tracked file `path` as the commit `sha` holds it; empty where the commit has none or it does not parse.
fn at(root: &Path, sha: &str, path: &str) -> Index {
    serde_json::from_str(&git(root, &["show", &format!("{sha}:{path}")])).unwrap_or_default()
}

// The index and store of `root`. In a landing, each row answered by a build with others' uncommitted code is read at its last clean
// answer in the index's history, and that commit's snapshots are added to today's.
pub fn read(root: &Path) -> Result<Read, Fail> {
    let mut read = Read {
        index: load_map(&root.join(INDEX))?,
        store: load_map(&root.join(STORE))?,
        mixed: BTreeMap::new(),
    };
    let Some(mut landing) = Landing::at(root) else {
        return Ok(read);
    };
    let mut left: BTreeMap<String, Vec<String>> = read
        .index
        .iter()
        .map(|(k, row)| (k.clone(), landing.paths(row)))
        .filter(|(_, paths)| !paths.is_empty())
        .collect();
    if left.is_empty() {
        return Ok(read);
    }
    for sha in git(root, &["log", WALK, "--format=%H", "--", INDEX]).split_whitespace() {
        let then = at(root, sha, INDEX);
        let before = read.mixed.len();
        left.retain(|key, paths| {
            // this commit has no row of the claim, so the claim has no earlier answer, and its row stays as it is
            let Some(base) = then.get(key) else {
                return false;
            };
            if !landing.paths(base).is_empty() {
                return true;
            }
            if let Some(row) = read.index.get_mut(key).and_then(Value::as_object_mut) {
                withdraw(row, base);
            }
            read.mixed.insert(key.clone(), std::mem::take(paths));
            false
        });
        if read.mixed.len() > before {
            for (digest, blocks) in at(root, sha, STORE) {
                read.store.entry(digest).or_insert(blocks);
            }
        }
        if left.is_empty() {
            break;
        }
    }
    Ok(read)
}

// The page snapshots alone, for a caller that already has its index: today's, or in a landing those of [`read`].
pub fn store(root: &Path) -> Result<Store, Fail> {
    if karo_gate_core::build::landing() {
        return Ok(read(root)?.store);
    }
    load_map(&root.join(STORE))
}
