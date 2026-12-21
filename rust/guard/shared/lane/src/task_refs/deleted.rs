// A HAND-IN REF DELETED ONLY WHERE NOTHING STANDS ON IT AT THE DELETE (497 T25): every sweep of the hand-in refs - a hand-in's spent
// refs (`builder_done`'s `kept_in`), the lane's landed ones (`run/form.rs`, `run/landed.rs`), a carry's (`carry.rs`), a folded
// fix-up's park (`folded.rs`) - read them by [`super::read`], which passes over a task branch a worktree stands on, and deleted them
// later, by `git update-ref -d`, which asks no worktree. A held tree detaches for a moment (`ONTO_STAGING=1` and the hand-in each do),
// so a read then took its task branch, at a commit of its base with none of its own, for a carried hand-in, and the delete came once
// the tree stood on it again: on 2026-12-19 about 23:00Z 494 T41's `task/494-T41` went from under b5 at aa4d83658e, and its hand-in
// died on `git rev-parse HEAD`. So the delete asks again, at once before it: a task branch a worktree stands on NOW, or one naming a
// task a builder's tree of the pool holds (detached or not), is kept. The release's own drop of its branch (`task_branch::dropped`,
// read while the hold is still on the entry) is no sweep and does not come here.
// GUARD_EDIT_OK: 497 T25 - a hand-in ref deleted only where no worktree stands on it and no held tree names it

use std::path::Path;

use super::{checked_out, names, TASK_BRANCHES};

// `refname` deleted in the repository at `dir` where it still stands at `sha` and, a task branch, no worktree stands on it now and no
// builder's tree of the pool holds a task it names: true where git deleted it, false where it was kept (stood on, held, moved or
// gone).
//
// # Errors
//
// A git that did not start, or that failed reading who stands on the branch: then nothing is deleted.
pub fn delete(dir: &Path, refname: &str, sha: &str) -> Result<bool, String> {
    if refname.starts_with(TASK_BRANCHES) && (stood_on(dir, refname)? || held(dir, refname)) {
        return Ok(false);
    }
    Ok(git(dir, &["update-ref", "-d", refname, sha])?
        .status
        .success())
}

// Whether a worktree's HEAD - any worktree's, the main one's too - names `refname` now.
fn stood_on(dir: &Path, refname: &str) -> Result<bool, String> {
    let o = git(dir, &["for-each-ref", "--format=%(worktreepath)", refname])?;
    if !o.status.success() {
        return Err(format!(
            "{refname} was kept: who stands on it could not be read in {} ({})",
            dir.display(),
            String::from_utf8_lossy(&o.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&o.stdout).lines().any(checked_out))
}

// Whether a builder's tree of the pool (`l7r_base::builder_pool::read`, the tools' trees left out) holds a task `refname` names, each
// read by its feature's number: a held task's branch is its tree's, detached or not.
fn held(dir: &Path, refname: &str) -> bool {
    let Some(common) = l7r_base::layout::common_dir(dir) else {
        return false;
    };
    let key = |f: &str, t: &str| format!("{}-{t}", f.split('-').next().unwrap_or_default());
    let named: Vec<String> = names(refname)
        .iter()
        .filter_map(|n| n.rsplit_once('-').map(|(f, t)| key(f, t)))
        .collect();
    l7r_base::builder_pool::read(&common).iter().any(|tree| {
        tree.tasks.iter().any(|task| {
            let (f, t) = l7r_base::names::own(&tree.feature, task);
            named.contains(&key(f, t))
        })
    })
}

fn git(dir: &Path, args: &[&str]) -> Result<std::process::Output, String> {
    started(
        l7r_base::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(args),
        ),
        dir,
        args,
    )
}

// [`git`]'s run `ran` of `args` in `dir`, a git that did not start said.
fn started(
    ran: std::io::Result<std::process::Output>,
    dir: &Path,
    args: &[&str],
) -> Result<std::process::Output, String> {
    ran.map_err(|e| format!("git {} did not start in {} ({e})", args[0], dir.display()))
}

#[cfg(test)]
mod tests;
