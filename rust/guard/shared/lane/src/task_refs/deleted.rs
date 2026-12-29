// A hand-in ref is deleted only where nothing stands on it at the moment of the delete. Every sweep of the hand-in refs (a
// hand-in's spent refs, the lane's landed ones, a carry's, a folded fix-up's) reads them by [`super::read`], which passes over a
// task branch a worktree stands on, and deletes them later, by `git update-ref -d`, which asks no worktree. A held tree detaches
// for a moment (`ONTO_STAGING=1` and the hand-in each do), so a read then takes its task branch, still at a commit of its base,
// for a carried hand-in, and the delete would come once the tree stands on it again, leaving that tree with no HEAD. So the
// delete asks again just before it: a task branch that a worktree stands on now, or one naming a task that a builder's tree of
// the pool holds (detached or not), is kept. The release's own drop of its branch (`task_branch::dropped`, which reads while the
// hold is still on the entry) is no sweep and does not come here.

use std::path::Path;

use super::checked_out;
use karo_lane_facts::ref_names::{names, TASK_BRANCHES};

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

// Whether a builder's tree of the pool (`karo_text::builder_pool::read`, the tools' trees left out) holds a task `refname` names, each
// read by its feature's number: a held task's branch is its tree's, detached or not.
fn held(dir: &Path, refname: &str) -> bool {
    let Some(common) = karo_text::layout::common_dir(dir) else {
        return false;
    };
    let key = |f: &str, t: &str| format!("{}-{t}", f.split('-').next().unwrap_or_default());
    let named: Vec<String> = names(refname)
        .iter()
        .filter_map(|n| n.rsplit_once('-').map(|(f, t)| key(f, t)))
        .collect();
    karo_text::builder_pool::read(&common).iter().any(|tree| {
        tree.tasks.iter().any(|task| {
            let (f, t) = karo_text::names::own(&tree.feature, task);
            named.contains(&key(f, t))
        })
    })
}

fn git(dir: &Path, args: &[&str]) -> Result<std::process::Output, String> {
    started(
        karo_os::spawn::output(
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
