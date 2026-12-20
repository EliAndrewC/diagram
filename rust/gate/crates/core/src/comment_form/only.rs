// WHAT CHANGES COMMENTS AND DOCUMENTS ALONE (485 T58's rule, moved here by 497 T09 so the two that ask it share it): `rust comments`,
// which lets `make builder-checks` compile nothing (the rustc crate's `comments.rs`, where each file kind's reason is), and the
// hand-in from a light builder's tree, which takes nothing else (the land crate's `hand_in/light.rs`).

use std::path::Path;
use std::process::Command;

use l7r_base::builder_pool;
use l7r_base::names::own;
use l7r_records::features::lookup;
use l7r_records::procedure::is_conversion_record;

use super::strip;
use crate::plan::git_line;

// Where a hand-in's scratch commit is kept while it stands, `<feature>-<task>` after it (the land crate's `hand_in.rs` writes it).
pub const HAND_IN_REFS: &str = "refs/l7r/hand-in/";

// The commit the work of the held pool tree at `tree` is read against, each caller taking its merge base with HEAD: HEAD itself while a
// hand-in of one of its tasks stands stopped, else the start the registry records; none where it records neither. WHY (497 T85): a
// stopped hand-in leaves the work uncommitted on `staging`'s tip with the recorded start as it was, so read from that start every commit
// `staging` gained since counted as the tree's own - 495 T77's light tree, comments alone, was refused a compile on 2026-12-20.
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

// Is `path` a shell file or a Makefile, read by its name or its first line?
fn shell(path: &str, text: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let first = text.lines().next().unwrap_or("");
    name == "Makefile"
        || std::path::Path::new(name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("mk") || ext.eq_ignore_ascii_case("sh"))
        || (first.starts_with("#!") && (first.contains("sh") || first.contains("bash")))
}

// The lines of a shell file or Makefile that are not a `#` comment, in order: a `#!` line, and a `#` line after one ending `\` (a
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

// Is `path` a process decision's own `ident.json` or `refs.json` (490 T67) or `measurements.jsonl` (495 T71: a light tree's conversion
// could not hand in the line `measurement_recorded` asks for), directly in its `docs/process/<IDENT>/`? No other .json or .jsonl.
fn decision(path: &str) -> bool {
    path.strip_prefix("docs/process/")
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(ident, name)| {
            !ident.is_empty() && matches!(name, "ident.json" | "refs.json" | "measurements.jsonl")
        })
}

// The records the research claims' triage writes, which every builder's stop point asks for (497 T73): its index, the pages and the
// procedure sections' words it judged at, and the triages it skipped. `claims`' own tests hold them to the files it writes.
const CLAIMS_RECORDS: [&str; 4] = [
    "docs/generated/claims-index.json",
    "docs/generated/claims-pages.json",
    "docs/records/claims-section-words.jsonl",
    "docs/records/claims-triage-skips.jsonl",
];

// Is `path` a record a builder's own stop point writes (497 T73): a claims triage's ([`CLAIMS_RECORDS`], the process claims' two), or
// a feature's, the plan review's `plan-review.json` first, by the list a conversion's scope reads? WHY: 495 T55's light tree, documents
// and comments alone, was turned back on 2026-12-20 for four of them.
fn recorded(path: &str) -> bool {
    let feature = lookup::read(path).map_or("", |r| r.unit.name());
    CLAIMS_RECORDS.contains(&path) || is_conversion_record(feature, path)
}

// Is `path` a saved measurement's data (490 T90) or a script it ran (490 T95), by its extension, under a process decision's own
// `measurements/` or `docs/records/measurements/`? No crate builds on a script there and no test runs one; a Rust source or a
// manifest there is read as it is anywhere.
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

// Does `new` hold only lines of `old`, in its order - rows taken out and nothing else (490 T95)? A file gone or emptied is no prune.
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
        _ => (shell(path, old) || shell(path, new)) && uncommented(old) == uncommented(new),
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
