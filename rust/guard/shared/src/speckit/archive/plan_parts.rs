//! A feature's OPEN plan rolled over into parts (477 T238): where `plan.md` runs past [`MD_BOUND`](super::MD_BOUND), the md-size bar, its oldest
//! open task sections move, whole and in order, to `plan/<nn>-<heading>.md` beside it, and `plan.md` keeps its head, a list of the
//! parts where the sections stood, and its newer sections after the list's end mark, where a filing or a builder appends as before.
//! A later run moves the oldest sections after the end mark into the next parts. WHY: 477's plan.md stood at 40,984 bytes against
//! its 25,108-byte md-size row on 2026-12-09, every section in it an open task's (so `make plan-archive` freed nothing), and every
//! lane batch failed `make done`'s preflight md-size on it (ask:lane-370-stuck-on-rows-naming-no-change).
//!
//! THE PLAN IS NEVER CHANGED BY THE CUT: a part holds whole task sections (a `## ` or `### ` heading led by a task id, to the next
//! such heading of another task), each byte as it stood, after one comment line naming it; [`full`] reads the plan back byte for
//! byte as it stood unsplit. A section's own edits (a builder filling its stub) are made in the part that holds it.
//!
//! WHO READS IT: every reader of the whole plan or of one task's section reads [`full`] (or [`full_with`] at a revision): the plan
//! crate's reads of plan.md (`make plan-section`, `make plan-delta`, `make decide`, the verdict's record, the push at its
//! reference) and the tick's. A writer that takes a section out (the tick's archive) takes it from the file holding it
//! ([`files`]) and then runs [`tidy`], which drops an emptied part from the list.
//!
//! WHO ROLLS IT OVER (477 T328): the writers themselves - `make task-add` before its section goes in ([`write_room`]), a builder's
//! hand-in after its work is applied onto the base, and `make file-staged` before its commit ([`write`]); `make plan-split` by hand.
// GUARD_EDIT_OK: 477 T238 a new operation - the open plan's roll-over into parts, beside the request's split, adding no refusal
// (477 T330: its roll-over is `series::Series`, shared with tasks.md's)

use std::path::{Path, PathBuf};

use super::series::{after_end, body, Series};
#[cfg(test)]
use super::series::{number, FILL, KEEP};
#[cfg(test)]
use super::MD_BOUND;
use crate::plan_text::leading_tasks;

/// The plan, feature-relative.
pub const PLAN: &str = "plan.md";
/// Its parts' directory, feature-relative.
pub const DIR: &str = "plan";
/// The line the list of parts opens with, where the moved sections stood.
pub const MARK: &str = "<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->";
/// The line the list ends at: the plan's newer sections follow it.
pub const END: &str =
    "<!-- the open plan's parts end here: a section below it was added since the last split -->";

/// The plan's series: its task sections the units.
pub const SERIES: Series = Series {
    file: PLAN,
    dir: DIR,
    mark: MARK,
    end: END,
    holds: "its open task sections",
    task: "477 T238",
    cuts,
    left: |l| l.starts_with("<!-- plan-archive:"),
};

/// The start of each task's run of sections in `text` from byte `from`: a `## ` or `### ` heading led by a task id other than the
/// heading before it's, outside a code fence.
fn cuts(text: &str, from: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let (mut at, mut fenced, mut last) = (0, false, Vec::new());
    for line in text.split_inclusive('\n') {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if !fenced && at >= from && (line.starts_with("## ") || line.starts_with("### ")) {
            let title = line.trim_start_matches('#').trim();
            let led: Vec<String> = leading_tasks(title)
                .into_iter()
                .map(str::to_owned)
                .collect();
            if !led.is_empty() && led != last {
                out.push(at);
                last = led;
            }
        }
        at += line.len();
    }
    out
}

/// The parts a split plan's `text` lists, feature-relative, in order; none for a plan not split.
#[must_use]
pub fn listed(text: &str) -> Vec<String> {
    SERIES.listed(text)
}

/// The whole plan as it stood unsplit, each file read by `read` ([`Series::full_with`]).
#[must_use]
pub fn full_with(read: super::Read) -> String {
    SERIES.full_with(read)
}

/// [`full_with`] reading feature directory `d`'s working tree.
#[must_use]
pub fn full(d: &Path) -> String {
    SERIES.full(d)
}

/// Where byte `at` of the whole plan [`full_with`] reads (each file read by `read`) stands (477 T331): its file, feature-relative,
/// and its 1-based line there - plan.md's head, a part's sections below the part's opening line, or plan.md's lines after the
/// list's end. None for a plan not split, where the whole plan is plan.md itself and `at` its own offset.
#[must_use]
pub fn place_with(read: super::Read, at: usize) -> Option<(String, usize)> {
    let text = read(PLAN)?;
    let (Some(mark), Some(end)) = (text.find(MARK), text.find(END)) else {
        return None;
    };
    let line = |file: &str, offset: usize| file[..offset.min(file.len())].matches('\n').count() + 1;
    if at < mark {
        return Some((PLAN.to_owned(), line(&text, at)));
    }
    let mut start = mark;
    for part in listed(&text) {
        let whole = read(&part).unwrap_or_default();
        let own = body(&whole).len();
        if at < start + own {
            return Some((part, line(&whole, whole.len() - own + at - start)));
        }
        start += own;
    }
    let tail = text.len() - after_end(&text, end).len();
    Some((PLAN.to_owned(), line(&text, tail + at - start)))
}

/// The files a section of feature directory `d`'s plan may stand in: `plan.md`, then each listed part that stands.
#[must_use]
pub fn files(d: &Path) -> Vec<PathBuf> {
    SERIES.files(d)
}

/// Whether `path` names a rolled-over part of a feature's plan, `specs/<feature>/plan/<name>.md` (477 T329): a file a task's section
/// may stand in beside plan.md, read, held and merged as plan.md is.
#[must_use]
pub fn is_part(path: &str) -> bool {
    SERIES.is_part(path)
}

/// The split of a plan's `text` ([`Series::split_room`], nothing added).
#[must_use]
pub fn split(feature: &str, text: &str) -> Option<(String, Vec<(String, String)>)> {
    SERIES.split_room(feature, text, 0)
}

/// Split feature directory `d`'s plan where it runs past the bar ([`Series::write_room`], nothing added).
///
/// # Errors
/// A plan that cannot be read, or a file that cannot be written.
pub fn write(d: &Path) -> Result<Vec<String>, String> {
    SERIES.write_room(d, 0)
}

/// [`write`] where `adding` more bytes would carry the plan past the bar (477 T328): `make task-add` runs it before its section goes
/// in, so the section lands in plan.md within the bar.
///
/// # Errors
/// As [`write`]'s.
pub fn write_room(d: &Path, adding: usize) -> Result<Vec<String>, String> {
    SERIES.write_room(d, adding)
}

/// After a writer took sections out of feature directory `d`'s parts: each emptied part removed and dropped from plan.md's list
/// ([`Series::tidy`]); whether anything changed.
///
/// # Errors
/// A plan or part that cannot be written or removed.
pub fn tidy(d: &Path) -> Result<bool, String> {
    SERIES.tidy(d)
}

#[cfg(test)]
mod tests;
