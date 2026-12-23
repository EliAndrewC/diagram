// A feature's OPEN plan rolled over into parts (477 T238): where `plan.md` runs past [`MD_BOUND`](super::MD_BOUND), the md-size bar, its oldest
// open task sections move, whole and in order, to `plan/<nn>-<heading>.md` beside it, and `plan.md` keeps its head, a list of the
// parts where the sections stood, and its newer sections after the list's end mark, where a filing or a builder appends as before.
// A later run moves the oldest sections after the end mark into the next parts. WHY: 477's plan.md stood at 40,984 bytes against
// its 25,108-byte md-size row on 2026-12-09, every section in it an open task's (so `make plan-archive` freed nothing), and every
// lane batch failed `make done`'s preflight md-size on it (ask:lane-370-stuck-on-rows-naming-no-change).
//
// THE PLAN IS NEVER CHANGED BY THE CUT: a part holds whole task sections (a `## ` or `### ` heading led by a task id, to the next
// such heading of another task), each byte as it stood, after one comment line naming it; [`full`] reads the plan back byte for
// byte as it stood unsplit. A section's own edits (a builder filling its stub) are made in the part that holds it.
//
// WHO READS IT: every reader of the whole plan or of one task's section reads [`full`] (or [`full_with`] at a revision): the plan
// crate's reads of plan.md (`make plan-section`, `make plan-delta`, `make decide`, the verdict's record, the push at its
// reference) and the tick's. A writer that takes a section out (the tick's archive) takes it from the file holding it
// ([`files`]) and then runs [`tidy`], which drops an emptied part from the list.
//
// WHO ROLLS IT OVER (477 T328): the writers themselves - `make task-add` before its section goes in ([`write_room`]), a builder's
// hand-in after its work is applied onto the base, and `make file-staged` before its commit ([`write`]); `make plan-split` by hand.
//
// THE HEAD ROLLS TOO (477 T384): where the plan stands past the bar once its open sections have moved, its head's oldest decisions
// move whole into `plan/decisions-<nn>-...` parts ([`HEAD`]), listed where they stood, and [`full`] reads them back first. WHY: 483's
// plan.md stood at 23,946 bytes on 2026-12-11, its `## Decisions` alone 16,609, with one open section left, so no split could bring
// it under the bar and every change touching it was refused (lane-403's r457).
// GUARD_EDIT_OK: 477 T238 a new operation - the open plan's roll-over into parts, beside the request's split, adding no refusal
// (477 T330: its roll-over is `series::Series`, shared with tasks.md's)

use std::path::{Path, PathBuf};

use super::series::Series;
#[cfg(test)]
use super::series::{body, number, FILL, KEEP};
#[cfg(test)]
use super::MD_BOUND;
use crate::features::task_view;
use l7r_base::plan_text::{leading_tasks, STUB_TITLE};

// The plan, feature-relative.
pub const PLAN: &str = "plan.md";
// Its parts' directory, feature-relative.
pub const DIR: &str = "plan";
// The line the list of parts opens with, where the moved sections stood.
pub const MARK: &str = "<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->";
// The line the list ends at: the plan's newer sections follow it.
pub const END: &str =
    "<!-- the open plan's parts end here: a section below it was added since the last split -->";

// The plan's series: its task sections the units.
pub const SERIES: Series = Series {
    file: PLAN,
    dir: DIR,
    mark: MARK,
    end: END,
    holds: "its open task sections",
    task: "477 T238",
    cuts,
    left: |l| l.starts_with("<!-- plan-archive:"),
    prefix: "",
    name: super::series::led,
    head: Some(&HEAD),
};

// The line the list of the head's decisions' parts opens with, where the moved decisions stood (477 T384).
pub const HEAD_MARK: &str = "<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->";
// The line that list ends at: the newer decisions follow it.
pub const HEAD_END: &str =
    "<!-- the decisions' parts end here: a decision below it was added since the last split -->";

// The plan's head's decisions as a series of their own (477 T384): where the plan stands past the bar once its open task sections
// have moved (its head alone past it, 483's plan.md of 2026-12-11 at 23,946 bytes with a 16,609-byte `## Decisions`), its oldest
// decisions move whole into `plan/decisions-<nn>-<first>-to-<last>.md`, listed where they stood, the newest always kept.
pub const HEAD: Series = Series {
    file: PLAN,
    dir: DIR,
    mark: HEAD_MARK,
    end: HEAD_END,
    holds: "its head's oldest decisions",
    task: "477 T384",
    cuts: decision_cuts,
    left: |_| false,
    prefix: "decisions-",
    name: decision,
    head: None,
};

// The decision id a line opens with - a column-0 `**D<n>` paragraph or a `### D<n>` heading - none for any other line.
fn decision(line: &str) -> String {
    let first = line.lines().next().unwrap_or("");
    let title = if first.starts_with('#') {
        first.trim_start_matches('#').trim_start()
    } else {
        first.strip_prefix("**").unwrap_or("")
    };
    let digits: String = title
        .strip_prefix('D')
        .unwrap_or("")
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    if digits.is_empty() {
        String::new()
    } else {
        format!("D{digits}")
    }
}

// The start of each decision in `text` from byte `from`: [`decision`]'s lines inside the head's `## ` section titled with
// "decisions" (to the next `## ` heading, a heading led by a task id or the task parts' list), outside a code fence.
fn decision_cuts(text: &str, from: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let (mut at, mut fenced, mut inside) = (0, false, false);
    for line in text.split_inclusive('\n') {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            let title = line.trim_start_matches('#').trim();
            if line.starts_with("## ") {
                inside = leading_tasks(title).is_empty()
                    && title.to_ascii_lowercase().contains("decisions");
            } else if line.starts_with(MARK)
                || (line.starts_with("### ") && !leading_tasks(title).is_empty())
            {
                inside = false;
            } else if inside && at >= from && !decision(line).is_empty() {
                out.push(at);
            }
        }
        at += line.len();
    }
    out
}

// The start of each task's run of sections in `text` from byte `from`: a `## ` or `### ` heading led by a task id other than the
// heading before it's, outside a code fence.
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

// The parts a split plan's `text` lists, feature-relative, in order; none for a plan not split.
#[must_use]
pub fn listed(text: &str) -> Vec<String> {
    SERIES.listed(text)
}

// The whole plan as it stood unsplit, each file read by `read` ([`Series::full_with`]).
#[must_use]
pub fn full_with(read: super::Read) -> String {
    SERIES.full_with(read)
}

// [`full_with`] reading feature directory `d`'s working tree, and the text of each open task that is a file of its own (498 T07).
#[must_use]
pub fn full(d: &Path) -> String {
    let files = task_view::of_dir(d);
    task_view::with_sections(SERIES.full(d), &files, true)
}

// [`full_with`] of the feature directory `home` (`specs/<name>`, a `/` after it or not) as the revision `rev` of the repository at
// `dir` holds it, its files read by `read`, with the text of each open task that is a file of its own.
#[must_use]
pub fn full_at(read: super::Read, dir: &Path, rev: &str, home: &str) -> String {
    let home = home.trim_end_matches('/');
    let home = home.strip_prefix("specs/").unwrap_or(home);
    let files = task_view::of_revision(dir, rev, &[home]).concat();
    task_view::with_sections(SERIES.full_with(read), &files, true)
}

// Where byte `at` of the whole plan [`full_with`] reads (each file read by `read`) stands (477 T331): its file, feature-relative,
// and its 1-based line there - plan.md's head, a part's sections below the part's opening line, or plan.md's lines after the
// list's end; a decision rolled out of the head (477 T384) by its `plan/decisions-` part's line. None for a plan not split, where
// the whole plan is plan.md itself and `at` its own offset.
#[must_use]
pub fn place_with(read: super::Read, at: usize) -> Option<(String, usize)> {
    let raw = read(PLAN)?;
    // the plan with its head's decisions read back, which the task parts' list is read over
    let headed = HEAD.full_with(read);
    let tasks = SERIES.locate(&headed, read, at);
    let (file, offset) = tasks.clone().unwrap_or_else(|| (PLAN.to_owned(), at));
    let decisions = if file == PLAN {
        HEAD.locate(&raw, read, offset)
    } else {
        None
    };
    if tasks.is_none() && decisions.is_none() {
        return None;
    }
    let (file, offset) = decisions.unwrap_or((file, offset));
    let text = if file == PLAN {
        raw
    } else {
        read(&file).unwrap_or_default()
    };
    Some((
        file,
        text[..offset.min(text.len())].matches('\n').count() + 1,
    ))
}

// The files a section of feature directory `d`'s plan may stand in: `plan.md`, then each listed part that stands.
#[must_use]
pub fn files(d: &Path) -> Vec<PathBuf> {
    SERIES.files(d)
}

// Whether `path` names a rolled-over part of a feature's plan, `specs/<feature>/plan/<name>.md` (477 T329): a file a task's section
// may stand in beside plan.md, read, held and merged as plan.md is.
#[must_use]
pub fn is_part(path: &str) -> bool {
    SERIES.is_part(path)
}

// The split of a plan's `text` ([`Series::split_room`], nothing added).
#[must_use]
pub fn split(feature: &str, text: &str) -> Option<(String, Vec<(String, String)>)> {
    SERIES.split_room(feature, text, 0)
}

// Split feature directory `d`'s plan where it runs past the bar ([`Series::write_room`], nothing added).
//
// # Errors
// A plan that cannot be read, or a file that cannot be written.
pub fn write(d: &Path) -> Result<Vec<String>, String> {
    SERIES.write_room(d, 0)
}

// [`write`] where `adding` more bytes would carry the plan past the bar (477 T328): `make task-add` runs it before its section goes
// in, so the section lands in plan.md within the bar.
//
// # Errors
// As [`write`]'s.
pub fn write_room(d: &Path, adding: usize) -> Result<Vec<String>, String> {
    SERIES.write_room(d, adding)
}

// After a writer took sections out of feature directory `d`'s parts: each emptied part removed and dropped from plan.md's list
// ([`Series::tidy`]); whether anything changed.
//
// # Errors
// A plan or part that cannot be written or removed.
pub fn tidy(d: &Path) -> Result<bool, String> {
    SERIES.tidy(d)
}

// After a merge of feature directory `d`'s split plan: each task section two roll-overs both moved, read twice, kept once - the
// first of two with the same words, the filled one beside an unfilled stub ([`Series::once`], 477 T465); the files changed,
// feature-relative.
//
// # Errors
// A plan or part that cannot be written or removed.
// GUARD_EDIT_OK: 477 T465 the plan's duplicate sections kept once after a merge, adding no refusal
pub fn once(d: &Path) -> Result<Vec<String>, String> {
    SERIES.once(d, stub)
}

// Whether a task's run of sections is the unfilled stub `make task-add` wrote: its first heading titled [`STUB_TITLE`].
fn stub(unit: &str) -> bool {
    unit.lines()
        .next()
        .is_some_and(|l| l.trim_end().ends_with(STUB_TITLE))
}

#[cfg(test)]
mod tests;
