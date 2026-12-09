//! `l7r-gate check process-coverage [ROOT]` (feature 479 T03; spec FR-003, FR-004; plan D3 to D6): the process reviewer notes and
//! their coverage ledger kept whole.
//!
//! WHY: the GM's notes for the process reviewer are to be translated "literally everything that is captured in them" (479's
//! request.md), so each item of them - each quoted GM passage, and each headed section holding none - carries a written id and one
//! row of `docs/process/coverage.jsonl` with its status, and an item loses its coverage only with a reason on record. A note added
//! without an id, or an item without a status, is refused here; so is coverage lost with no reason (the ratchet, `ratchet.rs`).
//!
//! What is read: the notes (`notes.rs`: blocks closed, ids placed, each item's words), the ledger (`ledger.rs`: the rows, their
//! fields and their splits), the rulings of `make coverage-checked` (`docs/process/coverage-rulings.jsonl`, absent read as none), and
//! the ledger at the base - `L7R_DELTA_BASE` at a hand-in, else the merge base of HEAD with `origin/main`; none there, no ratchet.
//! In `make quick`, the push's table and `make file-staged` where a filing changes the notes or the ledger (the `land` crate's
//! `file_staged/coverage.rs`, which hands [`judge`] the filed commit's files and `staging`'s ledger as the base). A run is recorded
//! by `usage_log` under `USAGE_LOG_TOOL`.

use std::path::{Path, PathBuf};

use super::{git_text, Outcome};

pub(super) mod ledger;
mod notes;
mod ratchet;

pub(super) const USAGE_LOG_TOOL: &str = "check-process-coverage";
/// The notes, the one place a new note for the process reviewer is written (plan D5): this head and its [`PARTS`] (484 T34).
pub const NOTES: &str = "docs/process/reviewer-notes.md";
/// The notes' parts (484 T34): `<PARTS>/part-1.md`, `part-2.md` and on, read after the head to the first number absent - the
/// head keeps the notes' path, so a row's `source` names it whichever part holds its id.
pub const PARTS: &str = "docs/process/reviewer-notes";
/// The ledger, one JSON line an item (plan D4).
pub const LEDGER: &str = "docs/process/coverage.jsonl";
/// The coverage check's rulings (plan D7), which a split's `split_ruling` names.
pub const RULINGS: &str = "docs/process/coverage-rulings.jsonl";

/// The notes as read in `tree`: the head, where it exists, then each part in order, each `(path, text)`.
pub fn notes_files(read: &dyn Fn(&str) -> Option<String>) -> Vec<(String, String)> {
    let head = read(NOTES).map(|t| (NOTES.to_owned(), t));
    let parts = (1..).map_while(|n| {
        let path = format!("{PARTS}/part-{n}.md");
        read(&path).map(|t| (path, t))
    });
    head.into_iter().chain(parts).collect()
}

/// A tree as the check reads it: a file's text, and whether a path exists.
pub struct Tree<'a> {
    /// A file's text by its path from the root, none where it is absent.
    pub read: &'a dyn Fn(&str) -> Option<String>,
    /// Whether a path from the root exists.
    pub exists: &'a dyn Fn(&str) -> bool,
}

/// What the check found: each problem a line with its fix, and the counts' line.
pub struct Verdict {
    /// Each refusal, its place and its fix.
    pub problems: Vec<String>,
    /// The item, UNCOVERED and return counts.
    pub summary: String,
}

/// An id of the series: `RN-` and three digits or more.
fn well_formed(id: &str) -> bool {
    id.strip_prefix("RN-")
        .is_some_and(|n| n.len() >= 3 && n.chars().all(|c| c.is_ascii_digit()))
}

fn number(id: &str) -> u64 {
    id.trim_start_matches("RN-").parse().unwrap_or(0)
}

fn summary(rows: &[ledger::Row]) -> String {
    let leaves: Vec<&ledger::Row> = rows
        .iter()
        .filter(|r| !r.v.contains_key("split_into"))
        .collect();
    let count = |s: &str| leaves.iter().filter(|r| r.status() == s).count();
    let in_notes = leaves.iter().filter(|r| r.text("source") == NOTES).count();
    let returns: usize = rows.iter().map(ledger::Row::returns).sum();
    let children = leaves
        .iter()
        .filter(|r| r.v.contains_key("split_from") && r.status() == "UNCOVERED")
        .count();
    format!(
        "{} items ({in_notes} in the notes, {} kept elsewhere), {} UNCOVERED, {} COVERED, {} DECLINED; {returns} returns; {children} UNCOVERED split children",
        leaves.len(),
        leaves.len() - in_notes,
        count("UNCOVERED"),
        count("COVERED"),
        count("DECLINED"),
    )
}

/// The check over `tree`, the ratchet against `base`, the ledger's text at the base (none: no ratchet).
///
/// Neither file and no base is nothing to check; with a base, the ratchet still runs, so deleting both files reports each base row
/// gone (479 T21, plan D6's "a row removed fails").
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
    let rulings = ledger::rulings((tree.read)(RULINGS).as_deref());
    ledger::judge(&rows, &notes, tree, &rulings, &mut problems);
    if let Some(base) = base {
        let mut ignored = Vec::new();
        let base_rows = ledger::rows(base, &mut ignored);
        ratchet::judge(&rows, &base_rows, &rulings, &mut problems);
    }
    Verdict {
        problems,
        summary: summary(&rows),
    }
}

/// The ledger at the base: the hand-in's named base, else the merge base of HEAD with `origin/main`; none where there is none.
fn base_ledger(root: &Path) -> Option<String> {
    let base = l7r_gate_core::delta_base::named(root)
        .unwrap_or_else(|| git_text(root, &["merge-base", "HEAD", "origin/main"]));
    let spec = format!("{}:{LEDGER}", base.trim());
    if base.trim().is_empty() || git_text(root, &["cat-file", "-t", &spec]).trim() != "blob" {
        return None;
    }
    Some(git_text(root, &["show", &spec]))
}

/// `check process-coverage [ROOT]`.
pub(super) fn cli(args: &[String]) -> Outcome {
    if args.len() > 1 || args.first().is_some_and(|a| a.starts_with("--")) {
        return Outcome::usage("usage: l7r-gate check process-coverage [ROOT]\n");
    }
    let root = PathBuf::from(args.first().map_or(".", String::as_str));
    let read = |p: &str| std::fs::read_to_string(root.join(p)).ok();
    let exists = |p: &str| root.join(p).exists();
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
