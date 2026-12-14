//! Feature 413's `backfill.md` rolled over into parts (487 T08), as a feature's open tasks roll over ([`super::tasks_parts`], 477
//! T330): where it runs past [`MD_BOUND`](super::MD_BOUND), the md-size bar, its oldest passed-over lines (each a column-0 `- ` line,
//! `- <stem> | <amount> | <reason>`) move, whole and in order, to `backfill/<nn>-<first>-to-<last>.md` beside it, and `backfill.md`
//! keeps its head, a list of the parts where the lines stood, and its newer lines after the list's end mark, where a money write
//! session appends as before. WHY: every money write session appends its passed-over amounts there by hand, and nothing rolled it
//! over, so it reached 108,952 bytes and md-size refused each session's filing (487's queue run-ead0cd69, 2026-12-14).
//!
//! WHO READS IT: `make money-candidates` (the gate's `record/money.rs`) reads [`full`], byte for byte the file as it stood unsplit;
//! an amount is named wherever its line stands. WHO ROLLS IT OVER: `make file-staged`, the file it commits and the one a commit of
//! the clone carried, as it rolls a tasks.md ([`write`]).
// GUARD_EDIT_OK: 487 T08 a new operation - the money backfill's roll-over into parts, beside the tasks', adding no refusal

use std::path::Path;

use super::series::Series;

/// The one feature whose `backfill.md` this rolls (another feature's `backfill.md`, 311's, is a record of its own kind).
pub const FEATURE: &str = "413-money-tooltip-on-the-record";
/// The file, feature-relative.
pub const FILE: &str = "backfill.md";
/// The parts' directory, feature-relative.
pub const DIR: &str = "backfill";
/// The line the list of parts opens with, where the moved lines stood.
pub const MARK: &str = "<!-- backfill split into backfill/ (487 T08): its oldest passed-over lines are in the parts listed below, in order - add a new line at this file's end -->";
/// The line the list ends at: the newer lines follow it.
pub const END: &str =
    "<!-- the backfill's parts end here: a line below it was added since the last split -->";

/// The backfill's series: its passed-over lines the units.
pub const SERIES: Series = Series {
    file: FILE,
    dir: DIR,
    mark: MARK,
    end: END,
    holds: "its oldest passed-over lines",
    task: "487 T08",
    cuts,
    left: |_| false,
    prefix: "",
    name,
    head: None,
};

/// The start of each passed-over line in `text` from byte `from`: a column-0 `- ` line, outside a code fence.
fn cuts(text: &str, from: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let (mut at, mut fenced) = (0, false);
    for line in text.split_inclusive('\n') {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if !fenced && at >= from && line.starts_with("- ") {
            out.push(at);
        }
        at += line.len();
    }
    out
}

/// The name a line gives a part's file name: its question's number (`- 0250-what-did... | ...` gives `0250`), else `line`.
fn name(unit: &str) -> String {
    let digits: String = unit
        .trim_start_matches("- ")
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    if digits.is_empty() {
        "line".to_owned()
    } else {
        digits
    }
}

/// The whole backfill of feature directory `d` as it stood unsplit ([`Series::full`]).
#[must_use]
pub fn full(d: &Path) -> String {
    SERIES.full(d)
}

/// Split feature directory `d`'s backfill.md where it runs past the bar ([`Series::write_room`], nothing added): the parts written,
/// feature-relative; none for another feature's directory.
///
/// # Errors
/// A backfill.md that cannot be read, or a file that cannot be written.
pub fn write(d: &Path) -> Result<Vec<String>, String> {
    if d.file_name().is_none_or(|n| n != FEATURE) {
        return Ok(Vec::new());
    }
    SERIES.write_room(d, 0)
}

#[cfg(test)]
mod tests;
