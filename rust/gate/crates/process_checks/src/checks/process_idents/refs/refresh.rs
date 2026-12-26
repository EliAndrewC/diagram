// The references written again where a change moved them. `refs.json` is stored, and is regenerated only for the idents a change
// touches, so that a change touching none costs no scan of the tree. The hand-in and the filings onto `staging`
// (`rust/gate/crates/land_filing/src/process_refs.rs`) give [`since`] the paths their change holds. It finds the new-layout idents
// those paths touch without reading the whole tree, and writes their `refs.json` from one [`Scan`], as `make process-refs` writes one. The lists
// are written from the tree as it stands, so it must hold nothing its commit will not.
// An old-layout ident has none.
//
// An ident is touched by a changed path that is
// - under its own directory (its `names`; a new ident's first files);
// - a file its stored `refs.json` lists - a citer, a namer or a rule reference's file: one that stopped naming it, or is gone;
// - a file outside `specs/` that names it now, as a whole word: one that began to; a file under `specs/` is never collected, so a
//   filing that changes `specs/` alone writes no `refs.json` but by the next way; or
// - a path, or a directory holding one, that its own files name: a named path added or deleted moves `names`, the compared list. A
//   directory a changed file stands in counts whether or not the change made or emptied it, so an ident naming a broad directory
//   is considered more often than it moves, never less; the write is skipped where the bytes are the same.
//
// To find them, each changed file is read once, and each new-layout ident's `refs.json` and own files, but none of the tree's other
// files; where nothing is touched there is no `git grep`.
//
// The writing goes on until no list moves ([`settle`]). A `refs.json` is itself a file naming idents, so writing one moves the lists of
// the idents it begins or stops naming. Those are written again, each from the scan brought up to the files just written, still with one
// grep; written once only, a list could lack its line for a `refs.json` written after it. It ends, because an ident just written agrees
// with every other list as it stands: of two lists only one that lacks the other's line is written again, and then both hold it or
// neither does.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

use super::super::{cite, place, DIR};
use super::{
    assemble, each, held as words, named_paths, new_layout, paths_of, text, Scan, FILE, SPECS,
};

// The tree's new-layout idents, by name.
fn idents(root: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(root.join(DIR))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| standing(root, n))
        .collect();
    found.sort();
    found
}

// Whether `name` is an ident of the new layout whose directory stands.
fn standing(root: &Path, name: &str) -> bool {
    let dir = root.join(DIR).join(name);
    crate::checks::process_coverage::ledger::ident_form(name) && dir.is_dir() && new_layout(&dir)
}

// Every file under `dir` but `refs.json`, at any depth.
fn own_files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(own_files(&path));
        } else if entry.file_name() != FILE {
            out.push(path);
        }
    }
    out
}

// The files a stored `refs.json` lists outside its ident's directory: `named_by`'s, and each citation's and rule reference's file.
fn listed(stored: &Value) -> BTreeSet<String> {
    let mut files: BTreeSet<String> = stored
        .get("named_by")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    for list in ["citations", "rules"] {
        let entries = stored.get(list).and_then(Value::as_array);
        files.extend(
            entries
                .into_iter()
                .flatten()
                .filter_map(|e| e.get("file").and_then(Value::as_str))
                .map(str::to_owned),
        );
    }
    files
}

// `change` and every file that a stored `refs.json` of `names` lists; none where one of those is missing or does not parse, a decision new
// to the layout or a half-merged list, since a file that no list holds may then name it.
pub(super) fn listed_in(
    root: &Path,
    names: &[&str],
    change: &[String],
) -> Option<BTreeSet<String>> {
    let mut files: BTreeSet<String> = change.iter().cloned().collect();
    for name in names {
        let text = std::fs::read_to_string(root.join(place(name)).join(FILE)).ok()?;
        files.extend(listed(&serde_json::from_str(&text).ok()?));
    }
    Some(files)
}

// Those of `unwritten`, idents whose `refs.json` is not as it would be written, that `changed` touches: the rest stood so without it.
pub(in super::super) fn moved(
    root: &Path,
    unwritten: &[String],
    changed: &[String],
) -> Vec<String> {
    if unwritten.is_empty() {
        return Vec::new();
    }
    let mut touched = touched(root, changed, changed);
    touched.retain(|n| unwritten.contains(n));
    touched
}

// Whether some new-layout ident is touched both by `work` and by `moved`, another's change laid under it since the lists were written.
// Where none is, each list the work wrote stands as it was written, and no grep is needed to know it. `placed` is what of `moved` was
// added or deleted: only those paths can move `names` by the fourth way, never a file that was only modified.
pub(in super::super) fn shared(
    root: &Path,
    work: &[String],
    moved: &[String],
    placed: &[String],
) -> bool {
    let theirs = touched(root, moved, placed);
    !theirs.is_empty() && touched(root, work, work).iter().any(|n| theirs.contains(n))
}

// PROCESS: DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone
// PROCESS: DECISION_FILES_HELD_TO_FORMAT.specs_left_out
// The new-layout idents `changed` touches (the module's four ways), by name; `placed`, those of its paths whose standing it may move,
// is what the fourth way reads.
fn touched(root: &Path, changed: &[String], placed: &[String]) -> Vec<String> {
    // each such path and each directory it stands in, as `names` tells a path
    let paths = paths_of(placed);
    // each changed file that stands, read once - none under `SPECS`, whose naming no list holds
    let texts: Vec<Vec<u8>> = changed
        .iter()
        .filter(|f| !f.starts_with(SPECS))
        .filter_map(|f| std::fs::read(root.join(f)).ok())
        .collect();
    let all = idents(root);
    let known: BTreeSet<&str> = all.iter().map(String::as_str).collect();
    let named: BTreeSet<&str> = texts.iter().flat_map(|t| words(t, &known)).collect();
    // side by side: some 2,400 small files, most of the time spent waiting on the disk where they are not in memory
    let reached = each(&all, |name| {
        let own = place(name);
        let stored = std::fs::read_to_string(root.join(&own).join(FILE))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .unwrap_or(Value::Null);
        let listed = listed(&stored);
        changed
            .iter()
            .any(|f| f.starts_with(&own) || listed.contains(f))
            || named.contains(name.as_str())
            || names_one(root, name, &paths)
    });
    all.iter()
        .zip(reached)
        .filter_map(|(name, hit)| hit.then(|| name.clone()))
        .collect()
}

// Whether some new-layout ident's own files name one of `placed`, paths added or deleted, or a directory one stands in: the fourth way
// alone, for a change that no other way reaches.
pub(in super::super) fn placed_named(root: &Path, placed: &[String]) -> bool {
    let paths = paths_of(placed);
    !placed.is_empty() && idents(root).iter().any(|n| names_one(root, n, &paths))
}

// Whether `name`'s own files name one of `paths`.
fn names_one(root: &Path, name: &str, paths: &BTreeSet<String>) -> bool {
    let own = place(name);
    own_files(&root.join(&own)).iter().any(|f| {
        let text = std::fs::read_to_string(f).unwrap_or_default();
        let mut found = named_paths(&text, paths, &own);
        found.next().is_some()
    })
}

// The `refs.json` of each new-layout ident `changed` touches, and of each those move in turn ([`settle`]), written where it differs, from
// the whole tree. The files written.
pub(in super::super) fn refresh(root: &Path, changed: &[String]) -> Result<Vec<String>, String> {
    settle(root, touched(root, changed, changed))
}

// Whether `changed` touches any new-layout ident, `placed` those of its paths added or deleted.
pub(in super::super) fn reached(root: &Path, changed: &[String], placed: &[String]) -> bool {
    !touched(root, changed, placed).is_empty()
}

// The `refs.json` of each ident of `start` written where it differs, and of each ident a written one moves, until none moves; nothing
// is read where `start` is empty. The scan is of every new-layout ident, any of which may move.
pub(in super::super) fn settle(root: &Path, start: Vec<String>) -> Result<Vec<String>, String> {
    if start.is_empty() {
        return Ok(Vec::new());
    }
    let all = idents(root);
    let cited = cite::read(root);
    let each: Vec<&str> = all.iter().map(String::as_str).collect();
    settled(root, start, &all, Scan::read(root, &cited, &each, None))
}

// [`refresh`] at a hand-in or a filing, `changed` every path the tree holds otherwise than `base` and `placed` those added or deleted: each list told
// from the base's and the changed files (`kept.rs`), the tree read whole only where a list is missing at the base. The files written.
pub(in super::super) fn since(
    root: &Path,
    base: &str,
    changed: &[String],
    placed: &[String],
) -> Result<Vec<String>, String> {
    let start = touched(root, changed, placed);
    if start.is_empty() {
        return Ok(Vec::new());
    }
    let all = idents(root);
    let each: Vec<&str> = all.iter().map(String::as_str).collect();
    match super::kept::scan(root, base, &each, changed) {
        Some(scan) => settled(root, start, &all, scan),
        None => settle(root, start),
    }
}

// [`settle`]'s writing, from `scan`: `all` the tree's new-layout idents.
fn settled(
    root: &Path,
    start: Vec<String>,
    all: &[String],
    mut scan: Scan<'_>,
) -> Result<Vec<String>, String> {
    let mut owed: BTreeSet<String> = start.into_iter().collect();
    let mut written = BTreeSet::new();
    while let Some(name) = owed.pop_first() {
        let Some((rel, body)) = write(root, &name, &scan)? else {
            continue;
        };
        let (new, moved) = scan.wrote(&rel, &body);
        owed.extend(moved);
        if new {
            let paths = BTreeSet::from([rel.clone()]);
            owed.extend(all.iter().filter(|n| names_one(root, n, &paths)).cloned());
        }
        written.insert(rel);
    }
    Ok(written.into_iter().collect())
}

// Whether the file at `rel` holds `body`.
fn current(root: &Path, rel: &str, body: &str) -> bool {
    std::fs::read_to_string(root.join(rel)).is_ok_and(|t| t == body)
}

// Whether `name` is a new-layout ident whose `refs.json` is what one scan of the tree would write; nothing is written.
pub(in super::super) fn stands(root: &Path, name: &str) -> bool {
    standing(root, name) && {
        let cited = cite::read(root);
        let body = text(&assemble(
            root,
            name,
            &Scan::read(root, &cited, &[name], None),
        ));
        current(root, &format!("{}{FILE}", place(name)), &body)
    }
}

// `name`'s `refs.json` as `scan` tells it, written where it differs: its path and text, none where it stood so.
fn write(root: &Path, name: &str, scan: &Scan<'_>) -> Result<Option<(String, String)>, String> {
    let rel = format!("{}{FILE}", place(name));
    let body = text(&assemble(root, name, scan));
    if current(root, &rel, &body) {
        return Ok(None);
    }
    std::fs::write(root.join(&rel), &body)
        .map_err(|e| format!("{rel} could not be written: {e}"))?;
    Ok(Some((rel, body)))
}

// The `refs.json` of each of `names` that is a new-layout ident, written where it differs, from one scan of the tree for them all;
// another name passed over, and no list those move written ([`settle`] writes them). Each file written, from the tree's top.
pub(in super::super) fn regenerate(root: &Path, names: &[&str]) -> Result<Vec<String>, String> {
    let names: Vec<&str> = names
        .iter()
        .copied()
        .filter(|n| standing(root, n))
        .collect();
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let cited = cite::read(root);
    let scan = Scan::read(root, &cited, &names, None);
    let mut written = Vec::new();
    for name in names {
        written.extend(write(root, name, &scan)?.map(|(rel, _)| rel));
    }
    Ok(written)
}
