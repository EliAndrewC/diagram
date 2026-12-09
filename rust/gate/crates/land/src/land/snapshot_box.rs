//! A TASK'S BOX READ FROM THE BATCH'S SNAPSHOT (477 T187; the round arbiter's tooling fix on ask:r376-t24-unrevertable): under
//! `L7R_LANE_BATCH`, a task the first pass's tick check finds no open box for in the landing tree's tasks.md, whose box the snapshot
//! the batch's `batch` line names (`snapshot`) holds open, is no refusal. It lands unticked - the tree has no box to tick, and main
//! takes the box with the filing at a later batch - said once. Its tick is never this landing's: a box ticks when it reaches
//! `develop` (477 T198, the lane's `snapshot/promoted.rs`), and one the snapshot holds open is a tick that promotion refused, owed
//! to the session (`make tick F= T= NOTE=`, as its `promotion-tick` owed line names it).
//!
//! WHY: batch lane-325 (2026-12-08) gated a candidate built on `origin/main`, which lacked 484 T24's box (filed on `staging` after
//! main), and the first pass refused "no open task T24 in tasks.md" though the snapshot cfb9230686, develop and staging all held it
//! open: 4 runs, 20.9 minutes, nothing landed, and an eject whose revert could not be made (repair r376). Reading the snapshot for the
//! box alone is the narrower road: taking its filing onto the candidate would carry a commit no tier gated there.

use std::path::Path;

use l7r_shared::speckit::archive::tasks_parts;

use super::carry_done::batch_line;
use super::unfinished::git;

/// The snapshot of lane batch `batch` (its open `batch` line's `snapshot`, [`batch_line`]'s terms), where it holds `task`'s box open
/// in `rel` (`specs/<feature>/tasks.md`): its sha and that tasks.md's text (477 T192: the first pass's checks read the task's line there);
/// none where any of those fails.
pub(super) fn open_in(root: &Path, batch: &str, rel: &str, task: &str) -> Option<(String, String)> {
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
    let open = format!("- [ ] {task}");
    let boxed = text.lines().any(|l| {
        l.strip_prefix(&open)
            .is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    });
    boxed.then(|| (snap.to_owned(), text))
}

impl super::Land {
    /// The snapshot that lets task `task` of `d` through (the module's doc): its tick check said `why`, "no open task", and the lane
    /// batch's snapshot holds its box open, with that snapshot's tasks.md text ([`open_in`]); none otherwise.
    pub(super) fn snapshot_box(&self, d: &Path, task: &str, why: &str) -> Option<(String, String)> {
        if !why.starts_with("no open task") {
            return None;
        }
        let rel = format!("{}/tasks.md", super::rel_of(&self.root, d));
        open_in(&self.root, &self.root.var("L7R_LANE_BATCH"), &rel, task)
    }

    /// `groups` with the tasks the first pass let through on the snapshot's box left out: the ticks' groups (477 T187).
    pub(super) fn on_tree(&self, groups: &[super::Group]) -> Vec<super::Group> {
        let off = self.off_tree.borrow();
        groups
            .iter()
            .map(|g| super::Group {
                d: g.d.clone(),
                tasks: g
                    .tasks
                    .iter()
                    .filter(|t| !off.contains(&super::box_key(&g.d, t)))
                    .cloned()
                    .collect(),
                prefix: g.prefix.clone(),
            })
            .collect()
    }
}
