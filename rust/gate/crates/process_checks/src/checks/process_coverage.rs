// `karo-gate check process-coverage [ROOT]`: the process reviewer notes and the list of them kept whole.
//
// Everything the GM's notes for the process reviewer ask for is to be answered, so nothing in them may be lost on the way. Each item of the
// notes - each quoted GM passage, and each headed section holding none - therefore carries a written id and one row of
// `docs/process/coverage.jsonl`. A note added without an id or a row is refused here, and so is a row taken out (`ratchet.rs`). Where a
// note stands is no part of either: that is a mark, kept in the shared store of `make note-mark`, which this check does not read.
//
// What is read: the notes (`notes.rs`: blocks closed, ids placed); the ledger (`ledger.rs`: the rows and their fields); and the ledger at
// the base - `KARO_DELTA_BASE` at a hand-in, else the merge base of HEAD with `develop`; with none there, no ratchet. It runs in `make
// quick`, in the push's table and in `make file-staged` where a filing changes the notes or the ledger (the `land_filing` crate's
// `file_staged/coverage.rs`, which hands [`judge`] the filed commit's files and `staging`'s ledger as the base). A run is recorded by
// `usage_log` under `USAGE_LOG_TOOL`.

use std::path::{Path, PathBuf};

use karo_gate_core::spec_dir::found;

use super::{git_text, Outcome};

pub(super) mod ledger;
mod notes;
mod ratchet;

pub const USAGE_LOG_TOOL: &str = "check-process-coverage";
// PROCESS: REVIEWER_NOTE_NEVER_LOST.one_place_for_notes
// The notes, the one place a new note for the process reviewer is written: this head and its [`PARTS`].
pub const NOTES: &str = "docs/process/reviewer-notes.md";
// The notes' parts: `<PARTS>/part-1.md`, `part-2.md` and on, read after the head to the first number absent. A row's `source` names
// the head whichever part holds its id, so a note can move between parts and its row stays as it is.
pub const PARTS: &str = "docs/process/reviewer-notes";
// The ledger, one JSON line an item.
pub const LEDGER: &str = "docs/process/coverage.jsonl";

// The notes as read in `tree`: the head, where it exists, then each part in order, each `(path, text)`.
pub fn notes_files(read: &dyn Fn(&str) -> Option<String>) -> Vec<(String, String)> {
    let head = read(NOTES).map(|t| (NOTES.to_owned(), t));
    let parts = (1..).map_while(|n| {
        let path = format!("{PARTS}/part-{n}.md");
        read(&path).map(|t| (path, t))
    });
    head.into_iter().chain(parts).collect()
}

// A tree as the check reads it: a file's text, and whether a path exists.
pub struct Tree<'a> {
    // A file's text by its path from the root, none where it is absent.
    pub read: &'a dyn Fn(&str) -> Option<String>,
    // Whether a path from the root exists.
    pub exists: &'a dyn Fn(&str) -> bool,
}

// What the check found: each problem a line with its fix, and the counts' line.
pub struct Verdict {
    // Each refusal, its place and its fix.
    pub problems: Vec<String>,
    // The items' count.
    pub summary: String,
}

// An id of the series: `RN-` and three digits or more.
fn well_formed(id: &str) -> bool {
    id.strip_prefix("RN-")
        .is_some_and(|n| n.len() >= 3 && n.chars().all(|c| c.is_ascii_digit()))
}

fn number(id: &str) -> u64 {
    id.trim_start_matches("RN-").parse().unwrap_or(0)
}

fn summary(rows: &[ledger::Row]) -> String {
    let in_notes = rows.iter().filter(|r| r.text("source") == NOTES).count();
    format!(
        "{} items ({in_notes} in the notes, {} kept elsewhere)",
        rows.len(),
        rows.len() - in_notes
    )
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.every_item_ledgered
// The check over `tree`, the ratchet against `base`, the ledger's text at the base (none: no ratchet).
//
// Neither file and no base is nothing to check. With a base the ratchet still runs, so that deleting both files reports each base
// row gone.
#[must_use]
pub fn judge(tree: &Tree<'_>, base: Option<&str>) -> Verdict {
    let notes_files = notes_files(tree.read);
    let ledger_text = (tree.read)(LEDGER);
    if notes_files.is_empty() && ledger_text.is_none() && base.is_none() {
        return Verdict {
            problems: Vec::new(),
            summary: format!("no {NOTES} and no {LEDGER}: nothing to check"),
        };
    }
    let mut problems = Vec::new();
    let rows = ledger::rows(ledger_text.as_deref().unwrap_or_default(), &mut problems);
    let notes_pre = notes::read_all(&notes_files, "", tree.read);
    let top = rows
        .iter()
        .map(|r| number(&r.id))
        .chain(notes_pre.ids.iter().map(|(i, _)| number(i)))
        .max()
        .unwrap_or(0);
    let next = format!("RN-{:03}", top + 1);
    let notes = notes::read_all(&notes_files, &next, tree.read);
    problems.extend(notes.problems.iter().cloned());
    ledger::judge(&rows, &notes, tree, &mut problems);
    if let Some(base) = base {
        let mut ignored = Vec::new();
        let base_rows = ledger::rows(base, &mut ignored);
        ratchet::judge(&rows, &base_rows, &mut problems);
    }
    Verdict {
        problems,
        summary: summary(&rows),
    }
}

// The ledger at the base: the hand-in's named base, else the merge base of HEAD with `develop`; none where there is none.
fn base_ledger(root: &Path) -> Option<String> {
    let base = karo_gate_core::delta_base::of(root);
    let spec = format!("{}:{LEDGER}", base.trim());
    if base.trim().is_empty() || git_text(root, &["cat-file", "-t", &spec]).trim() != "blob" {
        return None;
    }
    Some(git_text(root, &["show", &spec]))
}

// `check process-coverage [ROOT]`.
#[must_use]
pub fn cli(args: &[String]) -> Outcome {
    if args.len() > 1 || args.first().is_some_and(|a| a.starts_with("--")) {
        return Outcome::usage("usage: karo-gate check process-coverage [ROOT]\n");
    }
    let root = PathBuf::from(args.first().map_or(".", String::as_str));
    let read = |p: &str| std::fs::read_to_string(root.join(found(&root, p))).ok();
    let exists = |p: &str| root.join(found(&root, p)).exists();
    let verdict = judge(
        &Tree {
            read: &read,
            exists: &exists,
        },
        base_ledger(&root).as_deref(),
    );
    if verdict.problems.is_empty() {
        return Outcome::out(format!("check-process-coverage: {}\n", verdict.summary));
    }
    let mut lines: Vec<String> = verdict
        .problems
        .iter()
        .map(|p| format!("check-process-coverage: {p}"))
        .collect();
    lines.push(format!(
        "check-process-coverage: {} problem(s); {}",
        verdict.problems.len(),
        verdict.summary
    ));
    Outcome::refuse(lines.join("\n") + "\n")
}

#[cfg(test)]
mod tests;
