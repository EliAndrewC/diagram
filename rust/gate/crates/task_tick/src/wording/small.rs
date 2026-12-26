// A small change owes no plan review: a section with a `**Small change.** <what changes and why>` line of its own passes with none where
// the work's code lines stay under the setting `small-change-lines`. The count is of the diff handed in, since a builder's guess before
// the work is often short. Over 8 days the reviews of changes under 50 lines found a serious fault in 2% and an edge case in 5%, under the
// GM's bars of 5% and 20% (`docs/records/measurements/2026-12-26/s1836-review-by-size/results.md`).
//
// The lines are counted by the plan gate's `small.rs`, which leaves out tests, comments and blank lines. It counts every file that lands
// code, where the measurement counted `.rs` and `.sh` alone, which can only ask for more reviews.
//
// A count that cannot be made refuses, and so does a verdict of BLOCKED on the section: a fault once found is answered whatever the size.
//
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed

use std::path::Path;

use l7r_gate_plan::plan::{commit_lines, tree_lines};
use l7r_lane_facts::knobs;

const LINE: &str = "**Small change.**";

// What a review is owed for next, whatever the reason.
fn review(then: &str) -> String {
    format!(
        "take the `{LINE}` line out, make decide and dispatch the plan review it prints, {then}"
    )
}

// Why the line does not pass the task: its section's review ruled BLOCKED.
pub(super) fn blocked(spec_dir: &Path, task: &str, section: &str, then: &str) -> Option<String> {
    l7r_gate_plan::plan::section_blocked(spec_dir, section).then(|| {
        format!("{task}'s section says small change, but its plan review ruled BLOCKED, and a fault found is answered whatever the size - mend it, {}", review(then))
    })
}

// The refusal of a change of `lines` code lines, or None: `lines` is None where git gave no diff.
fn over(root: &Path, task: &str, lines: Option<usize>, then: &str) -> Option<String> {
    // a record that does not read is a limit of none: every change is reviewed
    let most = knobs::common_of(root).map_or(0, |c| knobs::count(&c, knobs::SMALL_CHANGE_LINES, 0));
    let Some(lines) = lines else {
        return Some(format!("{task}'s section says small change, but git gave no diff to count its lines in - run the same command again, or {}", review(then)));
    };
    (lines >= most).then(|| {
        format!("{task}'s section says small change, but it changes {lines} code lines and only one under {most} (`small-change-lines`) owes no plan review - {}", review(then))
    })
}

// The refusal at a hand-in: the tree's uncommitted work counted against its HEAD, the base it was applied on.
pub(super) fn tree_over(root: &Path, task: &str, then: &str) -> Option<String> {
    over(root, task, tree_lines(root), then)
}

// The refusal at a tick: each of the task's commits counted by itself, as each was handed in.
pub(super) fn commits_over(root: &Path, task: &str, revs: &[String], then: &str) -> Option<String> {
    revs.iter()
        .find_map(|c| over(root, task, commit_lines(root, c), then))
}

#[cfg(test)]
mod tests;
