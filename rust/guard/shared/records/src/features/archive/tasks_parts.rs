// A feature's OPEN tasks rolled over into parts (477 T330), as its plan rolls over ([`super::plan_parts`], 477 T238, T328): where
// `tasks.md` runs past [`MD_BOUND`](super::MD_BOUND), the md-size bar, its oldest task blocks (a column-0 `- [ ] T<n>` line, its
// indented lines and what follows it to the next such line) move, whole and in order, to `tasks/<nn>-<first>-to-<last>.md` beside
// it, and `tasks.md` keeps its head (the title, the pointer, the occasions), a list of the parts where the blocks stood, and its
// newer blocks after the list's end mark - the last block always, so the GM-review box below it never moves. WHY: a feature's
// open tasks.md had no roll-over (md-rolling.jsonl's row `rolls: false`), so a feature with many open tasks met the bar with no
// way past it (477's 18,137 bytes on 2026-12-09, 30 open tasks).
//
// WHO READS IT: every reader of a feature's open tasks reads [`full`] (or [`full_with`] at a revision), byte for byte the text as
// it stood unsplit - through [`crate::features::tasks::all_text`], `TextsAt` and `holding_with` where it reads the tasks with the
// archived ones. A writer that changes one task's lines (the tick's box, a withdrawal, a tag) changes them in the file holding
// them ([`holding`]); the tick's archive takes the ticked blocks out of each file ([`files`]) and then runs [`tidy`].
//
// WHO ROLLS IT OVER: the writers that append a box - `make task-add` before its box goes in, the hand-in after its apply and
// `make file-staged` before its commit, as they roll the plan over ([`write_room`], [`write`]).
// GUARD_EDIT_OK: 477 T330 a new operation - the open tasks' roll-over into parts, beside the plan's, adding no refusal

use std::path::{Path, PathBuf};

use super::series::Series;
use crate::features::tasks::{line_id, OPEN};

// The parts' directory, feature-relative.
pub const DIR: &str = "tasks";
// The line the list of parts opens with, where the moved blocks stood.
pub const MARK: &str = "<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->";
// The line the list ends at: the newer tasks follow it.
pub const END: &str =
    "<!-- the open tasks' parts end here: a task below it was filed since the last split -->";

// The open tasks' series: the task blocks the units.
pub const SERIES: Series = Series {
    file: OPEN,
    dir: DIR,
    mark: MARK,
    end: END,
    holds: "its open tasks",
    task: "477 T330",
    cuts,
    left: |_| false,
    prefix: "",
    name: super::series::led,
    head: None,
};

// The start of each task block in `text` from byte `from`: a column-0 task line with an id, outside a code fence.
fn cuts(text: &str, from: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let (mut at, mut fenced) = (0, false);
    for line in text.split_inclusive('\n') {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if !fenced && at >= from && line_id(line).is_some() {
            out.push(at);
        }
        at += line.len();
    }
    out
}

// The parts a split tasks.md's `text` lists, feature-relative, in order; none for one not split.
#[must_use]
pub fn listed(text: &str) -> Vec<String> {
    SERIES.listed(text)
}

// The whole open tasks as they stood unsplit, each file read by `read` ([`Series::full_with`]).
#[must_use]
pub fn full_with(read: super::Read) -> String {
    SERIES.full_with(read)
}

// [`full_with`] reading feature directory `d`'s working tree.
#[must_use]
pub fn full(d: &Path) -> String {
    SERIES.full(d)
}

// The files a task of feature directory `d` may stand in: `tasks.md`, then each listed part that stands.
#[must_use]
pub fn files(d: &Path) -> Vec<PathBuf> {
    SERIES.files(d)
}

// The file of feature directory `d` whose column-0 line carries `task` (`T7` finds `T07`): its part where one holds it, else
// `tasks.md` - where a writer changes that task's lines.
#[must_use]
pub fn holding(d: &Path, task: &str) -> PathBuf {
    let key = crate::features::tasks::id_key(task);
    files(d)
        .into_iter()
        .skip(1)
        .find(|p| {
            std::fs::read_to_string(p).is_ok_and(|t| {
                t.lines()
                    .filter_map(line_id)
                    .any(|id| crate::features::tasks::id_key(id) == key)
            })
        })
        .unwrap_or_else(|| d.join(OPEN))
}

// Whether `path` names a rolled-over part of a feature's open tasks, `specs/<feature>/tasks/<nn>-<first>-to-<last>.md`: a file a
// task's box may stand in beside tasks.md, read, held and merged as tasks.md is. By its name, which opens with a digit: a task's own
// file, `F498.T06.md`, stands in the same directory and is no part (498 T06, plan D1).
#[must_use]
pub fn is_part(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    name.starts_with(|c: char| c.is_ascii_digit()) && SERIES.is_part(path)
}

// The split of a tasks.md's `text` ([`Series::split_room`], nothing added).
#[must_use]
pub fn split(feature: &str, text: &str) -> Option<(String, Vec<(String, String)>)> {
    SERIES.split_room(feature, text, 0)
}

// Split feature directory `d`'s tasks.md where it runs past the bar ([`Series::write_room`], nothing added).
//
// # Errors
// A tasks.md that cannot be read, or a file that cannot be written.
pub fn write(d: &Path) -> Result<Vec<String>, String> {
    SERIES.write_room(d, 0)
}

// [`write`] where `adding` more bytes would carry tasks.md past the bar: `make task-add` runs it before its box goes in, so the box
// lands in tasks.md within the bar.
//
// # Errors
// As [`write`]'s.
pub fn write_room(d: &Path, adding: usize) -> Result<Vec<String>, String> {
    SERIES.write_room(d, adding)
}

// After a writer took tasks out of feature directory `d`'s parts: each emptied part removed and dropped from tasks.md's list
// ([`Series::tidy`]); whether anything changed.
//
// # Errors
// A tasks.md or part that cannot be written or removed.
pub fn tidy(d: &Path) -> Result<bool, String> {
    SERIES.tidy(d)
}

#[cfg(test)]
mod tests;
