// WHAT CHANGES COMMENTS AND DOCUMENTS ALONE, shared by those that ask it, two above all: `rust comments`, which lets `make
// builder-checks` compile nothing (the rustc crate's `comments.rs`, where each file kind's reason is), and the hand-in from a
// light builder's tree, which compiles nothing and so hands in nothing else
// (`rust/gate/crates/land_hand_in/src/hand_in/light.rs`).

use std::path::Path;
use std::process::Command;

use l7r_base::builder_pool;
use l7r_base::names::own;
use l7r_records::features::lookup;
use l7r_records::procedure::is_conversion_record;

use super::{opener, strip};
use crate::plan::git_line;

// Where a hand-in's scratch commit is kept while it stands, `<feature>-<task>` after it.
pub const HAND_IN_REFS: &str = "refs/l7r/hand-in/";

// The commit the work of the held pool tree at `tree` is read against, each caller taking its merge base with HEAD: HEAD itself
// while a hand-in of one of its tasks stands stopped, else the start the registry records; none where it records neither. A
// stopped hand-in leaves the work uncommitted on `staging`'s tip with the recorded start as it was, so read from that start
// every commit `staging` gained since would count as the tree's own.
#[must_use]
pub fn work_base(common: &Path, tree: &Path) -> Option<String> {
    let stands = |feature: &str, task: &str| {
        let (f, t) = own(feature, task);
        let name = format!("{HAND_IN_REFS}{f}-{t}");
        !git_line(tree, &["rev-parse", "-q", "--verify", &name]).is_empty()
    };
    let stopped = builder_pool::read(common)
        .iter()
        .filter(|held| held.tree == tree)
        .any(|held| held.tasks.iter().any(|t| stands(&held.feature, t)));
    if stopped {
        return Some(git_line(tree, &["rev-parse", "HEAD"]));
    }
    builder_pool::started(common, tree).map(|at| at.base)
}

// Is `path` a file whose comments open `#` - a shell file, a Makefile, a TOML or YAML file - by the table the close-out's scope
// reads ([`opener`])?
fn hashed(path: &str, text: &str) -> bool {
    opener(path, &|| Some(text.to_owned())) == Some("#")
}

// The lines of such a file that are not a `#` comment, in order: a `#!` line, and a `#` line after one ending `\` (a
// command it continues), kept as code.
fn uncommented(text: &str) -> Vec<&str> {
    let (mut before, mut out) = ("", Vec::new());
    for line in text.lines() {
        let t = line.trim_start();
        if !t.starts_with('#') || t.starts_with("#!") || before.trim_end().ends_with('\\') {
            out.push(line);
        }
        before = line;
    }
    out
}

// Is `path` a process decision's own `ident.json`, `refs.json` or `measurements.jsonl`, directly in its
// `docs/process/<IDENT>/`? No other .json or .jsonl. Rewriting a process decision writes these three, and that work may be
// handed in from a light tree, so they count as documents.
fn decision(path: &str) -> bool {
    path.strip_prefix("docs/process/")
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(ident, name)| {
            !ident.is_empty() && matches!(name, "ident.json" | "refs.json" | "measurements.jsonl")
        })
}

// The records the research claims' triage writes, which every builder is asked for before it hands in: its index, the pages and
// the procedure sections' words it judged at, and the triages it skipped. `claims`' own tests hold them to the files it writes.
const CLAIMS_RECORDS: [&str; 4] = [
    "docs/generated/claims-index.json",
    "docs/generated/claims-pages.json",
    "docs/records/claims-section-words.jsonl",
    "docs/records/claims-triage-skips.jsonl",
];

// Is `path` a record that the checks a builder must pass before handing in write: the research claims triage's
// ([`CLAIMS_RECORDS`]), the process claims triage's two, or a feature's own, such as `plan-review.json`, the last two by the
// list a conversion's scope reads? Read as code, they would turn back a light tree that changed documents and comments alone.
fn recorded(path: &str) -> bool {
    let feature = lookup::read(path).map_or("", |r| r.unit.name());
    CLAIMS_RECORDS.contains(&path) || is_conversion_record(feature, path)
}

// Is `path` a saved measurement's data or a script it ran, by its extension, under a process decision's own `measurements/` or
// `docs/records/measurements/`? No crate builds on a script there and no test runs one; a Rust source or a manifest there is
// read as it is anywhere.
fn measured(path: &str) -> bool {
    let held = path.starts_with("docs/records/measurements/")
        || path
            .strip_prefix("docs/process/")
            .and_then(|rest| rest.split_once('/'))
            .is_some_and(|(ident, rest)| !ident.is_empty() && rest.starts_with("measurements/"));
    let ext = Path::new(path).extension().and_then(|e| e.to_str());
    held && matches!(
        ext,
        Some("txt" | "tsv" | "csv" | "json" | "log" | "py" | "sh")
    )
}

// The citation baseline (`check process-idents`' own, which `make builder-checks` runs whatever this says).
const BASELINE: &str = "docs/settings/process-citation-baseline.jsonl";

// Does `new` hold only lines of `old`, in its order - rows taken out and nothing else? A file gone or emptied is no prune.
fn pruned(old: &str, new: &str) -> bool {
    let mut was = old.lines();
    !new.is_empty() && new.lines().all(|row| was.any(|o| o == row))
}

// Is the change of `path` from `old` to `new` comments alone (either side empty where the file is new or gone)?
#[must_use]
pub fn comments_only(path: &str, old: &str, new: &str) -> bool {
    let ext = Path::new(path).extension().and_then(|e| e.to_str());
    match ext {
        Some("md") => true,
        _ if measured(path) => true,
        _ if path == BASELINE => pruned(old, new),
        Some("json" | "jsonl") => decision(path) || recorded(path),
        Some("rs") => matches!((strip(old), strip(new)), (Some(a), Some(b)) if a == b),
        _ => (hashed(path, old) || hashed(path, new)) && uncommented(old) == uncommented(new),
    }
}

// The paths of `files` whose change in the tree at `root` since commit `from` is more than comments or documents, in their order; a
// file that is no text is one.
pub fn more_than<'a>(
    root: &Path,
    from: &str,
    files: impl IntoIterator<Item = &'a str>,
) -> Vec<String> {
    let plain = |path: &str| {
        let old = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["show", &format!("{from}:{path}")])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| o.stdout)
            .unwrap_or_default();
        let new = std::fs::read(root.join(path)).unwrap_or_default();
        match (String::from_utf8(old), String::from_utf8(new)) {
            (Ok(old), Ok(new)) => comments_only(path, &old, &new),
            _ => false,
        }
    };
    files
        .into_iter()
        .filter(|p| !plain(p))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests;
