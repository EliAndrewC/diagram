// A feature's OPEN plan rolled over into parts: where `plan.md` runs past [`MD_BOUND`](super::MD_BOUND), the md-size bar, its
// oldest open task sections move, whole and in order, to `plan/<nn>-<first>-to-<last>.md` (its first and last task) beside it,
// and `plan.md` keeps its head, a list of the parts where the sections stood, and its newer sections after the list's end mark,
// where a filing or a builder appends as before. A later run moves the oldest sections after the end mark into the next parts.
// `make plan-archive` moves finished sections alone, so a plan whose every section is an open task's would otherwise stand past
// the bar, and the md-size check would refuse every batch until one closed.
//
// THE PLAN IS NEVER CHANGED BY THE CUT: a part holds whole task sections (a `## ` or `### ` heading led by a task id, to the
// next such heading of another task), each byte as it stood, after one comment line naming it; [`full`] reads the plan back
// byte for byte as it stood unsplit. A section's own edits (a builder filling its stub) are made in the part that holds it.
//
// WHO READS IT: every reader of the whole plan or of one task's section reads [`full`] (or [`full_at`] at a revision): the plan
// crate's reads of plan.md (`make plan-section`, `make plan-delta`, `make decide`, the verdict's record, the push at its
// reference) and the tick's. A writer that takes a section out (the tick's archive) takes it from the file holding it
// ([`files`]) and then runs [`tidy`], which drops an emptied part from the list.
//
// WHO ROLLS IT OVER ([`write`]): the writers onto `staging` - a builder's hand-in after its work is applied onto the base, and
// `make file-staged` on the merged commit; `make plan-split` by hand. `make task-add` does not: two trees that each rolled the
// plan over at a filing would make the same part, and their merge would conflict.
//
// THE HEAD ROLLS TOO: where the plan stands past the bar once its open sections have moved, its head's oldest decisions move
// whole into `plan/decisions-<nn>-...` parts ([`HEAD`]), listed where they stood, and [`full`] reads them back first. A long
// `## Decisions` can hold the plan past the bar with no open section left to move.
// A session may cut its decisions out by hand, with a link to the part and no list mark: [`HEAD`] reads such a part in after the
// paragraph that names it (`Series::named`), so a review is shown it as it is a listed one.

use std::path::{Path, PathBuf};

use super::series::Series;
#[cfg(test)]
use super::series::{body, number, FILL, KEEP};
#[cfg(test)]
use super::MD_BOUND;
use crate::features::task_view;
use karo_os::plan_text::{leading_tasks, STUB_TITLE};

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
// PROCESS: MARKDOWN_SIZE_CAPPED.units_moved_whole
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

// The line the list of the head's decisions' parts opens with, where the moved decisions stood.
pub const HEAD_MARK: &str = "<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->";
// The line that list ends at: the newer decisions follow it.
pub const HEAD_END: &str =
    "<!-- the decisions' parts end here: a decision below it was added since the last split -->";

// The plan's head's decisions as a series of their own: where the plan stands past the bar once its open task sections have
// moved, its oldest decisions move whole into `plan/decisions-<nn>-<first>-to-<last>.md`, listed where they stood, the newest
// always kept.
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

// Every part a plan's `text` names, feature-relative: its head's decisions' parts, listed or named by hand, then its task sections'; none
// for a plan not split.
#[must_use]
pub fn listed(text: &str) -> Vec<String> {
    let mut parts = HEAD.parts(text);
    parts.extend(SERIES.listed(text));
    parts
}

// The whole plan as it stood unsplit, each file read by `read` ([`Series::full_with`]).
#[must_use]
pub fn full_with(read: super::Read) -> String {
    SERIES.full_with(read)
}

// [`full_with`] reading feature directory `d`'s working tree, and the text of each open task that is a file of its own, which is all that is
// read of it (`task_view::apart`).
#[must_use]
pub fn full(d: &Path) -> String {
    let whole = karo_os::held::made("whole plan", d, || {
        let files = task_view::once_of(d);
        task_view::with_sections(task_view::apart(&SERIES.full(d), &files), &files, true)
    });
    whole.as_ref().clone()
}

// [`full_with`] of the feature directory `home` (`specs/<name>`, a `/` after it or not) as the revision `rev` of the repository at
// `dir` holds it, its files read by `read`, with the text of each open task that is a file of its own, as in [`full`].
#[must_use]
pub fn full_at(read: super::Read, dir: &Path, rev: &str, home: &str) -> String {
    let home = home.trim_end_matches('/');
    let home = home.strip_prefix("specs/").unwrap_or(home);
    let files = task_view::of_revision(dir, rev, &[home]).concat();
    let own = task_view::apart(&SERIES.full_with(read), &files);
    task_view::with_sections(own, &files, true)
}

// Where byte `at` of the whole plan [`full_with`] reads (each file read by `read`) stands: its file, feature-relative, and its
// 1-based line there - plan.md's head, a part's sections below the part's opening line, or plan.md's lines after the list's
// end; a decision rolled out of the head by its `plan/decisions-` part's line. None for a plan not split, where the whole plan
// is plan.md itself and `at` its own offset.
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

// The files a section of feature directory `d`'s plan may stand in: `plan.md`, then each part that stands, its task sections' and its
// decisions'.
#[must_use]
pub fn files(d: &Path) -> Vec<PathBuf> {
    SERIES.files(d)
}

// Whether `path` names a rolled-over part of a feature's plan, `specs/<feature>/plan/<name>.md`: a file a task's section may
// stand in beside plan.md, read, held and merged as plan.md is.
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

// [`write`] where `adding` more bytes would carry the plan past the bar: a section of that size can then be added to plan.md
// within the bar.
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

// After a merge of feature directory `d`'s split plan: each task section two roll-overs both moved, and so read twice, kept
// once - the first of two with the same words, the filled one beside an unfilled stub ([`Series::once`]); the files changed,
// feature-relative.
//
// # Errors
// A plan or part that cannot be written or removed.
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
