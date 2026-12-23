// A TASK FILING A REV HOLDS ALREADY (477 T619): a commit that changes only its features' tasks and plans (their rolled-over parts
// too), adds at least one box, and whose every change `rev` holds by content - each box it adds there by id and words (the tasks and
// their archive read as one, [`super::held_at`]), none it removes still there with its words, each plan line it adds standing in
// that feature's plan or plan-done.md - is a filing `rev` took already, and the filing's replay (`file_staged/replay.rs`) skips it
// whole, its box and its plan stub alike. WHY: on 2026-12-16 at ~13:13Z the clone, left off `staging` since its earlier filings,
// replayed its task-adds of T616 and T617 onto a tip holding copies of both; git's patch ids differed (the tip had archived the
// boxes above them and its plan stood otherwise), so `--cherry-pick` kept them, and git's clean pick laid each box and stub a second
// time with the same words - every later filing and the runner's T617 handout stopped on `taken_ids`.
//
// A box under an id `rev` holds with OTHER words is another task, never held: the commit is replayed and `taken_ids` names it.

use std::path::Path;

use l7r_records::features::archive::{self, plan_parts, PLAN_DONE};

use super::super::super::unfinished::{git, lines};
use super::super::paths::{feature_dir, plan_file, tasks_md};
use super::{held_at, task};

// `dir`'s file `rel` as `rev` holds it in `root`; none where `rev` lacks it.
fn file_at(root: &Path, rev: &str, dir: &str, rel: &str) -> Option<String> {
    git(root, &["show", &format!("{rev}:{dir}{rel}")])
        .ok()
        .filter(|(rc, _)| *rc == 0)
        .map(|(_, out)| out)
}

// `dir`'s open plan (`specs/<feature>/`) read whole at `rev` in `root`, its parts too; "" where `rev` lacks it.
#[must_use]
pub fn open_plan_at(root: &Path, rev: &str, dir: &str) -> String {
    plan_parts::full_at(&|rel: &str| file_at(root, rev, dir, rel), root, rev, dir)
}

// [`open_plan_at`] with its archive's plan-done.md.
fn plan_at(root: &Path, rev: &str, dir: &str) -> String {
    format!(
        "{}\n{}",
        open_plan_at(root, rev, dir),
        archive::text(&|rel: &str| file_at(root, rev, dir, rel), PLAN_DONE)
    )
}

// The lines `sha` adds to `path` and the lines it removes, from its `-U0` diff against its first parent.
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
    for line in diff.lines() {
        if line.starts_with("+++") || line.starts_with("---") {
            continue;
        }
        if let Some(l) = line.strip_prefix('+') {
            added.push(l.to_owned());
        } else if let Some(l) = line.strip_prefix('-') {
            removed.push(l.to_owned());
        }
    }
    Ok((added, removed))
}

// Is `sha` a task filing whose every change `rev` holds (the module's doc)?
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
