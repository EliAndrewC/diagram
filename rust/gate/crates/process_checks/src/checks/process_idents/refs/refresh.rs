// The references written again where a change moved them. `refs.json` is stored, and is regenerated only for the idents a change
// touches, so that a change touching none costs no scan of the tree. The hand-in and the filings onto `staging`
// (`rust/gate/crates/land_filing/src/process_refs.rs`) give [`refresh`] the paths their change holds. It finds the new-layout idents
// those paths touch without reading the whole tree, and writes their `refs.json` from one [`Scan`], as `make process-refs` writes one.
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
// Where the caller commits on HEAD alone (`hold`), an ident is held if an uncommitted or untracked change would move its `names`, since
// the lists are written from the working tree. It is left as it stands and returned, and the caller writes it from a clean checkout of
// HEAD. A hand-in commits the whole tree and holds none.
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
    assemble, held as words, named_paths, names, new_layout, paths_of, text, Scan, FILE, SPECS,
};
use crate::checks::git_z;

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
    all.iter()
        .filter(|name| {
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
        })
        .cloned()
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

// What [`refresh`] did: each `refs.json` written, and each touched ident held - left as it stands, because its references cannot be told
// from the working tree.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Refreshed {
    // Each `refs.json` written, from the tree's top.
    pub written: Vec<String>,
    // Each touched ident whose `names` the tree's uncommitted or untracked change would move, by name.
    pub held: Vec<String>,
}

// The `refs.json` of each new-layout ident `changed` touches, and of each those move in turn ([`settle`]), written where it differs.
// Where `hold`, an ident is held if the tree's uncommitted or untracked change would enter what its HEAD commits ([`held`]).
pub(in super::super) fn refresh(
    root: &Path,
    changed: &[String],
    hold: bool,
) -> Result<Refreshed, String> {
    settle(root, touched(root, changed, changed), hold)
}

// The `refs.json` of each ident of `start` written where it differs, and of each ident a written one moves, until none moves; nothing
// is read where `start` is empty. The scan is of every new-layout ident, any of which may move.
pub(in super::super) fn settle(
    root: &Path,
    start: Vec<String>,
    hold: bool,
) -> Result<Refreshed, String> {
    if start.is_empty() {
        return Ok(Refreshed::default());
    }
    let all = idents(root);
    let barred = if hold {
        held(root, all.clone()).1
    } else {
        Vec::new()
    };
    let cited = cite::read(root);
    let each: Vec<&str> = all.iter().map(String::as_str).collect();
    settled(
        root,
        start,
        (&all, &barred),
        Scan::read(root, &cited, &each, None),
    )
}

// [`refresh`] at a hand-in, `changed` every path the tree holds otherwise than `base` and `placed` those added or deleted: each list told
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
    let done = match super::kept::scan(root, base, &each, changed) {
        Some(scan) => settled(root, start, (&all, &[]), scan),
        None => settle(root, start, false),
    };
    Ok(done?.written)
}

// [`settle`]'s writing, from `scan`: `all` the tree's new-layout idents, `barred` those held.
fn settled(
    root: &Path,
    start: Vec<String>,
    (all, barred): (&[String], &[String]),
    mut scan: Scan<'_>,
) -> Result<Refreshed, String> {
    let mut owed: BTreeSet<String> = start.into_iter().collect();
    let (mut written, mut left) = (BTreeSet::new(), BTreeSet::new());
    while let Some(name) = owed.pop_first() {
        if barred.contains(&name) {
            left.insert(name);
            continue;
        }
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
    Ok(Refreshed {
        written: written.into_iter().collect(),
        held: left.into_iter().collect(),
    })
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

// The `touched` idents parted into those to write and those held. An ident is held where a change that is uncommitted or in an
// untracked file (an ignored one never) stands in its directory, its `refs.json` aside; or where its own files name a path that the
// working tree holds and HEAD does not, or the other way round, each word told against both trees' paths as `names` tells it.
//
// The lists are written from the working tree and committed on HEAD alone, so without this another agent's draft in the same tree, or an
// untracked file that an ident names, would enter the committed `names`, and the check would refuse that ident as stale once the
// commit stood without them. Where git shows no such change there is no `ls-tree`.
fn held(root: &Path, touched: Vec<String>) -> (Vec<String>, Vec<String>) {
    l7r_base::untracked::held(|| parted(root, touched))
}

fn parted(root: &Path, touched: Vec<String>) -> (Vec<String>, Vec<String>) {
    let status = [
        "status",
        "--porcelain=v1",
        "-z",
        "--untracked-files=no",
        "--no-renames",
    ];
    let mut dirty: Vec<String> = git_z(root, &status)
        .unwrap_or_default()
        .iter()
        .filter_map(|e| e.get(3..).map(str::to_owned))
        .collect();
    dirty.extend(l7r_base::untracked::under(root, &[]));
    if dirty.is_empty() {
        return (touched, Vec::new());
    }
    let working = paths_of(&l7r_base::untracked::with_tracked(root, &[]).unwrap_or_default());
    let head = ["ls-tree", "-r", "-z", "--name-only", "HEAD"];
    let committed = paths_of(&git_z(root, &head).unwrap_or_default());
    touched.into_iter().partition(|name| {
        let own = place(name);
        let refs = format!("{own}{FILE}");
        !dirty.iter().any(|d| d.starts_with(&own) && *d != refs)
            && own_files(&root.join(&own)).iter().all(|f| {
                let text = std::fs::read_to_string(f).unwrap_or_default();
                names(&text, &working, &own) == names(&text, &committed, &own)
            })
    })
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
