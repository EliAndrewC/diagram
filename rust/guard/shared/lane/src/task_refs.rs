// The hand-in refs, read in one place. A hand-in's commit is kept under a done ref, `refs/l7r/done/<feature>-<task>`
// ([`DONE_REFS`]), or, where the knob `hand-in-ref` is `branch`, on its handout's task branch,
// `refs/heads/task/<feature>-<T1>[+<T2>...]` ([`TASK_BRANCHES`]). A reader of the hand-ins asks [`read`], so a task branch counts
// wherever a done ref does, and it needs one key alone: a branch reads back ([`names`]) as the done-ref names `<feature>-<task>`
// of its tasks.
//
// The branch's form: one branch a handout, its segments joined by `+`, which is valid in a ref name and stands in no task id. The
// first is `<feature>-<task>`; each later one is bare where its feature is the first's and `<feature>-<task>` where not: a task
// of another feature (`464:T82`) as [`l7r_base::names::own`] reads it and its done ref keeps it (`464-T82`). A bare segment takes
// the first segment's feature, so the name is read back whatever task leads.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_base::names::DONE_REFS;

// Where a handout's task branch is kept: `refs/heads/task/<feature>-<T1>[+<T2>...]`.
pub const TASK_BRANCHES: &str = "refs/heads/task/";

// [`read`]'s `for-each-ref` format: a ref's full name, its commit and the worktree its branch is checked out in, empty where none.
pub const CHECKED_OUT_FORMAT: &str = "--format=%(refname)%09%(objectname)%09%(worktreepath)";

// Whether a worktree stands on the branch, given git's `%(worktreepath)` for it; such a branch is no hand-in yet, and [`read`]
// passes over it. Where `hand-in-ref` is `branch`, a handout checks its tree out on its task branch at its base, before any
// hand-in, and the hand-in detaches the tree before it keeps its commit there. Read as a hand-in at its base, the branch would
// make the builder's own hand-in refuse as done and not yet carried, or, where the base is on `origin/main`, would read as
// carried and be deleted under the held tree, since `git update-ref -d` asks no worktree. Git names any worktree's HEAD, the main
// one's too, in the same `for-each-ref`. A done ref is never checked out.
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
// A git that did not start, or that ran and failed: a failure is never read as no hand-in.
pub fn read(dir: &Path) -> Result<Vec<TaskRef>, String> {
    read_of(
        l7r_base::spawn::output(std::process::Command::new("git").arg("-C").arg(dir).args([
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
            // a moved task's old reference is read as the task it moved to
            names(refname).into_iter().map(|name| TaskRef {
                refname: refname.to_owned(),
                commit: commit.to_owned(),
                name: l7r_records::features::moved::resolve_name(dir, &name),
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

mod deleted;
pub use deleted::delete;

#[cfg(test)]
mod tests;
