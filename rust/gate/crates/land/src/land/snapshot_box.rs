//! A TASK'S LINE READ FROM THE BATCH'S SNAPSHOT (477 T187; the round arbiter's tooling fix on ask:r376-t24-unrevertable): under
//! `L7R_LANE_BATCH`, a task whose box the landing tree's tasks.md does not hold open, whose box the snapshot the batch's `batch` line
//! names (`snapshot`) does hold open, has its first-pass checks - its phase checklist, its open claims and the files its words name
//! (477 T192) - read against the snapshot's line, where it is. Its tick is no landing's: a box ticks inside the hand-in that carries
//! its work (486 T05), and a lane batch asks no tick check (486 T07, which took out this module's owed-tick note and the tick's own
//! refusal 477 T200 asked of the snapshot's line).
//!
//! WHY: batch lane-325 (2026-12-08) gated a candidate built on `origin/main`, which lacked 484 T24's box (filed on `staging` after
//! main), and the first pass refused "no open task T24 in tasks.md" though the snapshot cfb9230686, develop and staging all held it
//! open: 4 runs, 20.9 minutes, nothing landed, and an eject whose revert could not be made (repair r376). Reading the snapshot for the
//! line alone is the narrower road: taking its filing onto the candidate would carry a commit no tier gated there.

use std::path::Path;

use l7r_shared::speckit::archive::tasks_parts;

use super::carry_done::batch_line;
use super::unfinished::git;

/// Whether `text` holds `task`'s box open (`- [ ] T7` and no longer id).
fn boxed(text: &str, task: &str) -> bool {
    let open = format!("- [ ] {task}");
    text.lines().any(|l| {
        l.strip_prefix(&open)
            .is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    })
}

/// The tasks.md text (`rel`, `specs/<feature>/tasks.md`, its rolled-over parts too) of lane batch `batch`'s snapshot (its open
/// `batch` line's `snapshot`, [`batch_line`]'s terms), where it holds `task`'s box open; none where any of those fails.
fn open_in(root: &Path, batch: &str, rel: &str, task: &str) -> Option<String> {
    let line = batch_line(root, batch)?;
    let snap = line["snapshot"].as_str().filter(|s| !s.is_empty())?;
    // the tasks read whole, a rolled-over tasks.md's parts too (477 T330)
    let dir = rel.strip_suffix(tasks_parts::SERIES.file)?;
    let shown = |r: &str| {
        let (rc, text) = git(root, &["show", &format!("{snap}:{dir}{r}")]).ok()?;
        (rc == 0).then_some(text)
    };
    shown(tasks_parts::SERIES.file)?;
    let text = tasks_parts::full_with(&shown);
    boxed(&text, task).then_some(text)
}

impl super::Land {
    /// The snapshot's tasks.md text that task `task` of `d` is read against (the module's doc): where `text`, this tree's, holds no
    /// open box for it and the lane batch's snapshot does ([`open_in`]); none otherwise.
    pub(super) fn snapshot_text(&self, d: &Path, text: &str, task: &str) -> Option<String> {
        if boxed(text, task) {
            return None;
        }
        let rel = format!("{}/tasks.md", super::rel_of(&self.root, d));
        open_in(&self.root, &self.root.var("L7R_LANE_BATCH"), &rel, task)
    }
}
