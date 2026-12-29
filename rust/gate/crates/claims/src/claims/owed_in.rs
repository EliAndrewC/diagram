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

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

use karo_gate_core::split_doc::head_of;
use serde_json::Value;

use crate::record::repo::Fail;

use super::bundle::follow_names;
use super::grammar::POINTER;
use super::index::{owed, page_name, rows_of, Cur, Index, QUESTIONS};
use super::own_units::units_in;
use super::units::{procedure_text, sources, walked, PROCEDURES};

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

// The unit file that a change to `f` changes: the head of a procedure document for one of its parts, which the claims read as one
// document; else `f` itself.
fn unit_file(f: &str) -> String {
    head_of(f)
        .filter(|head| PROCEDURES.iter().any(|(doc, _)| doc == head))
        .unwrap_or_else(|| f.to_owned())
}

// Whether claims can sit in `f`: a Rust source the walk reads, or a procedure document.
fn holds_units(f: &str) -> bool {
    f.strip_prefix("rust/")
        .is_some_and(|inner| inner.ends_with(".rs") && walked(inner))
        || PROCEDURES.iter().any(|(doc, _)| *doc == f)
}

// The question pages among `files`, by name.
fn pages_of(files: &[String]) -> BTreeSet<String> {
    files
        .iter()
        .filter_map(|f| f.strip_prefix(QUESTIONS)?.strip_prefix('/'))
        .map(str::to_owned)
        .collect()
}

// The files with claims that name a page whose check reads one of `pages`, found by the pages' names in the files' texts, with no
// item parsed: a claim gives its page by its path (`grammar::POINTER`), so a file with no such path has no such claim.
fn files_naming(
    root: &Path,
    qdir: &Path,
    pages: &BTreeSet<String>,
) -> Result<BTreeSet<String>, Fail> {
    if pages.is_empty() {
        return Ok(BTreeSet::new());
    }
    let mut texts: Vec<(String, String)> = sources(root, &|_| true)?
        .into_iter()
        .map(|s| (s.path, s.text))
        .collect();
    for &(doc, _) in PROCEDURES {
        texts.extend(procedure_text(root, doc)?.map(|t| (doc.to_owned(), t)));
    }
    // each page named, followed once however many files name it
    let mut reads: HashMap<String, bool> = HashMap::new();
    let mut out = BTreeSet::new();
    for (path, text) in texts {
        let named = POINTER.find_iter(&text).map_while(Result::ok);
        for page in named.map(|m| page_name(m.as_str()).to_owned()) {
            let hit = *reads.entry(page).or_insert_with_key(|page| {
                follow_names(std::slice::from_ref(page), qdir)
                    .iter()
                    .any(|p| pages.contains(p))
            });
            if hit {
                out.insert(path);
                break;
            }
        }
    }
    Ok(out)
}

// The other files that `index` has a claim in under the name of a claim of `cur` it has no row of: such a claim is read as moved from
// there (`index::moved`) only where that file holds it no more.
fn moved_from(cur: &Cur, index: &Index, read: &BTreeSet<String>) -> BTreeSet<String> {
    let new: HashSet<&str> = cur
        .iter()
        .filter(|row| !index.contains_key(&row.key))
        .filter_map(|row| row.key.split_once("::"))
        .map(|(_, tail)| tail)
        .collect();
    index
        .keys()
        .filter_map(|k| k.split_once("::"))
        .filter(|(file, tail)| new.contains(tail) && !read.contains(*file))
        .map(|(file, _)| file.to_owned())
        .collect()
}

// Each claim owed a check at `root` that one of `files` bears on, in the gate's order. None where `root` holds no engine, since
// `claims-gate.sh` asks nothing there.
//
// Only the units of the files that can hold such a claim are read, so a change of the tooling's code or of specs alone reads
// nothing. The answer is the one the gate's whole reading gives for these files.
//
// # Errors
//
// Where the rows, the index or the store cannot be read.
pub fn owed_in(root: &Path, files: &[String]) -> Result<Vec<Owed>, Fail> {
    if !root.join("rust/phases").is_dir() {
        return Ok(Vec::new());
    }
    let qdir = root.join(QUESTIONS);
    let mut bearing: BTreeSet<String> = files.iter().map(|f| unit_file(f)).collect();
    bearing.retain(|f| holds_units(f));
    bearing.extend(files_naming(root, &qdir, &pages_of(files))?);
    if bearing.is_empty() {
        return Ok(Vec::new());
    }
    let mut pairs = units_in(root, &bearing)?;
    let super::landing::Read { index, store, .. } = super::landing::read(root)?;
    let mut cur = rows_of(pairs.clone(), &qdir)?;
    let before = moved_from(&cur, &index, &bearing);
    if !before.is_empty() {
        pairs.extend(units_in(root, &before)?);
        cur = rows_of(pairs, &qdir)?;
    }
    let mut out = Vec::new();
    for (key, why) in owed(&cur, &index, Some(&qdir), Some(&store))? {
        let pages: Vec<String> = cur.get(&key).map_or_else(Vec::new, |row| {
            super::bundle::read_pages(&row.claim, &qdir)
                .into_iter()
                .map(|p| format!("{QUESTIONS}/{p}"))
                .collect()
        });
        let by: Vec<String> = files
            .iter()
            .filter(|f| unit_file(f) == unit_of(&key) || pages.contains(f))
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
