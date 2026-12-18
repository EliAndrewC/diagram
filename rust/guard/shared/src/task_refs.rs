// THE HAND-IN REFS, READ IN ONE PLACE (463 T148, step 9's unit B2a): a hand-in's commit is kept under a done ref,
// `refs/l7r/done/<feature>-<task>` ([`DONE_REFS`]), and, once the knob `hand-in-ref` is `branch` (T158), on its handout's task
// branch, `refs/heads/task/<feature>-<T1>[+<T2>...]` ([`TASK_BRANCHES`], D5). Every reader of the done refs moves onto [`read`]
// (T149 to T156), so a task branch counts wherever a done ref does, and each keeps its key: a branch reads back ([`names`]) as the
// done-ref names `<feature>-<task>` of its tasks.
//
// THE BRANCH'S FORM, the drafter's (the plan names the branch and no form for several tasks): one branch a handout, its segments
// joined by `+` (valid in a ref name, in no task id); the first `<feature>-<task>`, each later one bare where its feature is the
// first's and `<feature>-<task>` where not - a task of another feature (`464:T82`) as [`crate::lane_log::own`] reads it and its
// done ref keeps it (`464-T82`). A bare segment takes the first segment's feature, so the name is read back whatever task leads.
// GUARD_EDIT_OK: feature 463 T148 - the hand-in refs read in one place (step 9, unit B2a)

use std::collections::BTreeSet;
use std::path::Path;

use crate::names::DONE_REFS;

// Where a handout's task branch is kept: `refs/heads/task/<feature>-<T1>[+<T2>...]` (D5).
pub const TASK_BRANCHES: &str = "refs/heads/task/";

// [`read`]'s `for-each-ref` format: a ref's full name, its commit and the worktree its branch is checked out in, empty where none.
pub const CHECKED_OUT_FORMAT: &str = "--format=%(refname)%09%(objectname)%09%(worktreepath)";

// A TASK BRANCH A WORKTREE STANDS ON IS NO HAND-IN YET (463 T161): at `hand-in-ref` `branch` a handout checks its tree out on its
// task branch at its base, before any hand-in (T158), and the hand-in detaches the tree before it keeps its commit there. Read as
// a hand-in, the branch at its base was the builder's own hand-in's `done and not yet carried` refusal where the base is not on
// `origin/main` (start-base `develop`), and where it is, read carried, any other hand-in or a carry deleted it under the held tree
// (`git update-ref -d` asks no worktree). So every reader passes over a ref git's `%(worktreepath)` names a worktree for - any
// worktree's HEAD, the main one's too: git's own reading of `<common>/worktrees/*/HEAD`, in the same `for-each-ref`. A done ref is
// never checked out.
#[must_use]
pub fn checked_out(worktreepath: &str) -> bool {
    !worktreepath.trim().is_empty()
}

// One name a hand-in ref stands for: the ref's full name, its commit, and the done-ref name `<feature>-<task>` (a branch gives
// one a task).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskRef {
    pub refname: String,
    pub commit: String,
    pub name: String,
}

// The branch a handout of `feature`'s `tasks` makes, `task/<feature>-<T1>[+<T2>...]` (the module's doc), each task read by its own
// feature ([`crate::lane_log::own`]). No task gives `task/<feature>-`, which stands for none ([`names`]).
#[must_use]
pub fn branch_of(feature: &str, tasks: &[&str]) -> String {
    let owned: Vec<(&str, &str)> = tasks
        .iter()
        .map(|t| crate::lane_log::own(feature, t))
        .collect();
    let lead = owned.first().map_or(feature, |(f, _)| *f);
    let segments: Vec<String> = owned
        .iter()
        .enumerate()
        .map(|(i, (f, t))| {
            if i > 0 && *f == lead {
                (*t).to_owned()
            } else {
                format!("{f}-{t}")
            }
        })
        .collect();
    if segments.is_empty() {
        format!("task/{feature}-")
    } else {
        format!("task/{}", segments.join("+"))
    }
}

// The done-ref names `<feature>-<task>` the ref `refname` (its full name) stands for: a done ref's one, a task branch's each, in
// its order; a ref under neither prefix, or a branch whose first segment names no feature and task, none. An empty segment is
// skipped.
#[must_use]
pub fn names(refname: &str) -> Vec<String> {
    if let Some(name) = refname.strip_prefix(DONE_REFS) {
        return vec![name.to_owned()];
    }
    let Some(branch) = refname.strip_prefix(TASK_BRANCHES) else {
        return Vec::new();
    };
    let mut segments = branch.split('+').filter(|s| !s.is_empty());
    let Some((lead, first)) = segments
        .next()
        .and_then(|s| s.rsplit_once('-'))
        .filter(|(f, t)| !f.is_empty() && !t.is_empty())
    else {
        return Vec::new();
    };
    std::iter::once(format!("{lead}-{first}"))
        .chain(segments.map(|s| {
            if s.contains('-') {
                s.to_owned()
            } else {
                format!("{lead}-{s}")
            }
        }))
        .collect()
}

// Every hand-in ref of the repository at `dir`, done refs and task branches, in ONE `git for-each-ref` over both prefixes: each
// name a ref stands for ([`names`]) with its full name and commit, in git's order of the refs.
//
// # Errors
//
// A git that did not start, or that ran and failed (462 T650's rule, `builder_done::dones_of`: never read as none).
pub fn read(dir: &Path) -> Result<Vec<TaskRef>, String> {
    read_of(
        crate::spawn::output(std::process::Command::new("git").arg("-C").arg(dir).args([
            "for-each-ref",
            CHECKED_OUT_FORMAT,
            DONE_REFS,
            TASK_BRANCHES,
        ])),
        dir,
    )
}

// [`read`]'s answer from its run in `dir`.
fn read_of(ran: std::io::Result<std::process::Output>, dir: &Path) -> Result<Vec<TaskRef>, String> {
    let o = ran.map_err(|e| {
        format!(
            "the hand-in refs ({DONE_REFS}, {TASK_BRANCHES}) could not be read in {}: git did not start ({e}) - run it again",
            dir.display()
        )
    })?;
    if !o.status.success() {
        return Err(format!(
            "the hand-in refs ({DONE_REFS}, {TASK_BRANCHES}) could not be read in {}: git failed ({})",
            dir.display(),
            String::from_utf8_lossy(&o.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter_map(|l| {
            let mut parts = l.splitn(3, '\t');
            let (refname, commit) = (parts.next()?, parts.next()?);
            (!checked_out(parts.next().unwrap_or(""))).then_some((refname, commit))
        })
        .flat_map(|(refname, commit)| {
            // 489 T06 (plan D10 (b)): a name read where its task stands now, a moved task's old reference as its new
            names(refname).into_iter().map(|name| TaskRef {
                refname: refname.to_owned(),
                commit: commit.to_owned(),
                name: crate::speckit::moved::resolve_name(dir, &name),
            })
        })
        .collect())
}

// The commits the hand-in refs keep, alone ([`read`]), for the readers that ask only them.
//
// # Errors
//
// [`read`]'s.
pub fn commits(dir: &Path) -> Result<BTreeSet<String>, String> {
    Ok(read(dir)?.into_iter().map(|r| r.commit).collect())
}

#[cfg(test)]
mod tests;
