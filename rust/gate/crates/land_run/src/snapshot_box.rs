// A task's line read from the batch's snapshot. Under `L7R_LANE_BATCH`, where the landing tree's tasks.md does not hold a task's
// box open but the snapshot the batch's `batch` line names (`snapshot`) does, the task's first-pass checks - its phase checklist,
// its open claims and the files its words name - are read against the snapshot's line. No tick is asked of it: a box ticks inside
// the hand-in that carries its work, and a lane batch asks no tick check.
//
// A box can be missing from the tree because the candidate is built on `origin/main` and the task was filed on `staging` after
// main; the first pass would refuse it as no open task though the snapshot, develop and staging all hold it. The snapshot is read
// for the line alone: taking the task's filing onto the candidate would carry a commit no tier gated there.

use std::path::Path;

use l7r_records::features::archive::tasks_parts;

use super::carry_done::batch_line;
use super::unfinished::git;

// Whether `text` holds `task`'s box open (`- [ ] T7` and no longer id).
fn boxed(text: &str, task: &str) -> bool {
    let open = format!("- [ ] {task}");
    text.lines().any(|l| {
        l.strip_prefix(&open)
            .is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    })
}

// The open tasks (`rel`, `specs/open/features/<feature>/tasks.md`, its rolled-over parts and the tasks that are files of their own too) of
// lane batch `batch`'s snapshot (its open `batch` line's `snapshot`, [`batch_line`]'s terms), where it holds `task`'s box open; none where
// any of those fails.
fn open_in(root: &Path, batch: &str, rel: &str, task: &str) -> Option<String> {
    let line = batch_line(root, batch)?;
    let snap = line["snapshot"].as_str().filter(|s| !s.is_empty())?;
    // the tasks read whole, a rolled-over tasks.md's parts too
    let dir = rel.strip_suffix(tasks_parts::SERIES.file)?;
    let shown = |r: &str| {
        let (rc, text) = git(root, &["show", &format!("{snap}:{dir}{r}")]).ok()?;
        (rc == 0).then_some(text)
    };
    // the standalone tasks' home has no list: every one of its tasks is a file
    if !l7r_records::features::lookup::is_home_dir(Path::new(dir)) {
        shown(tasks_parts::SERIES.file)?;
    }
    let text = l7r_records::features::task_view::open_tasks_at(&shown, root, snap, dir);
    boxed(&text, task).then_some(text)
}

impl super::Land {
    // The snapshot's tasks.md text that task `task` of `d` is read against: where `text`, this tree's, holds no open box for it and
    // the lane batch's snapshot does ([`open_in`]); none otherwise.
    pub(super) fn snapshot_text(&self, d: &Path, text: &str, task: &str) -> Option<String> {
        if boxed(text, task) {
            return None;
        }
        let rel = format!("{}/tasks.md", super::rel_of(&self.root, d));
        open_in(&self.root, &self.root.var("L7R_LANE_BATCH"), &rel, task)
    }
}
