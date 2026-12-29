// A task filing that a rev holds already. A commit counts as one where it changes only the tasks and plans of its features, adds at
// least one box, and `rev` holds its every change by content: each box it adds there stands with the same id and words (in the tasks
// or their archive, [`super::held_at`]), no box it removes stands there with its words, and each plan line it adds stands in that
// feature's plan or plan-done.md. The filing's replay (`rust/gate/crates/land_filing/src/file_staged/replay.rs`) skips such a commit
// whole, its box and its plan stub.
//
// The replay cannot leave this to git's own comparison of patch ids (`git rev-list --cherry-pick`). Where the tip has archived the
// boxes above, or its plan stands otherwise, the ids differ, and git's clean pick lays the same box and stub a second time. Every
// later filing then stops on the check for taken ids.
//
// A box whose id `rev` holds with other words is another task and never counts as held: the commit is replayed, and `taken_ids`
// names it.

use std::path::Path;

use karo_base::diff::{rows, Row};
use karo_records::features::archive::{self, plan_parts, PLAN_DONE};
use karo_records::features::spec_dir;

use super::super::super::unfinished::{git, lines};
use super::super::paths::{feature_dir, plan_file, tasks_md};
use super::{held_at, task};

// `dir`'s file `rel` as `rev` holds it in `root`, or None where `rev` lacks it.
fn file_at(root: &Path, rev: &str, dir: &str, rel: &str) -> Option<String> {
    git(root, &["show", &format!("{rev}:{dir}{rel}")])
        .ok()
        .filter(|(rc, _)| *rc == 0)
        .map(|(_, out)| out)
}

// The whole open plan of `dir` (`specs/open/features/<feature>/`) at `rev` in `root`, with the parts it was split into, or "" where `rev` lacks it.
#[must_use]
pub fn open_plan_at(root: &Path, rev: &str, dir: &str) -> String {
    plan_parts::full_at(&|rel: &str| file_at(root, rev, dir, rel), root, rev, dir)
}

// [`open_plan_at`] followed by its archive's plan-done.md.
fn plan_at(root: &Path, rev: &str, dir: &str) -> String {
    let held = spec_dir::record_at(root, rev, dir, &[], PLAN_DONE);
    let done = archive::text(&|rel: &str| held.get(rel).cloned(), PLAN_DONE);
    format!("{}\n{done}", open_plan_at(root, rev, dir))
}

// The lines `sha` adds to `path` and the lines it removes, against its first parent.
fn changed(root: &Path, sha: &str, path: &str) -> Result<(Vec<String>, Vec<String>), String> {
    let diff = git(
        root,
        &[
            "diff",
            "-U0",
            "--no-color",
            "--no-ext-diff",
            &format!("{sha}^"),
            sha,
            "--",
            path,
        ],
    )?
    .1;
    let (mut added, mut removed) = (Vec::new(), Vec::new());
    for row in rows(&diff) {
        match row {
            Row::Added(_, l) => added.push(l.to_owned()),
            Row::Removed(_, l) => removed.push(l.to_owned()),
            _ => {}
        }
    }
    Ok((added, removed))
}

// Whether `sha` is a task filing whose every change `rev` holds (see the top of this file).
// PROCESS: FILING_REPLAYED_NEVER_MERGED.held_commit_skipped
pub fn held(root: &Path, sha: &str, rev: &str) -> Result<bool, String> {
    let names = lines(
        &git(
            root,
            &[
                "diff-tree",
                "--no-commit-id",
                "--no-renames",
                "--name-only",
                "-r",
                sha,
            ],
        )?
        .1,
    );
    if names.is_empty() || !names.iter().all(|p| tasks_md(p) || plan_file(p)) {
        return Ok(false);
    }
    let mut boxed = false;
    for path in &names {
        let dir = feature_dir(path);
        let (added, removed) = changed(root, sha, path)?;
        if tasks_md(path) {
            let base = held_at(root, rev, &dir);
            let holds =
                |(id, words): (&str, &str)| base.lines().filter_map(task).any(|b| b == (id, words));
            for b in added.iter().filter_map(|l| task(l)) {
                boxed = true;
                if !holds(b) {
                    return Ok(false);
                }
            }
            if removed.iter().filter_map(|l| task(l)).any(holds) {
                return Ok(false);
            }
        } else {
            let plan = plan_at(root, rev, &dir);
            let stands = |l: &String| plan.lines().any(|p| p.trim_end() == l.trim_end());
            if !added.iter().filter(|l| !l.trim().is_empty()).all(stands) {
                return Ok(false);
            }
        }
    }
    Ok(boxed)
}

#[cfg(test)]
mod tests;
