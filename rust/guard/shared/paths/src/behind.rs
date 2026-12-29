// What keeps the coordinator's tree behind `staging`. A filing replays the coordinator's commits onto `staging` and then moves the tree
// onto the new tip by a plain checkout. Where that checkout would overwrite uncommitted files, the tree stays at its old commit, and filing
// again cannot move it while they stand. This module names those files and the one command that files them, so that the next move goes
// through.
//
// It is in the guard's library because both the Stop rule for unfiled work
// (`rust/guard/questions/src/guards/escalation_hooks/promise/unfiled.rs`) and `make file-staged`
// (`rust/gate/crates/land_filing/src/file_staged/replay.rs`) name them, and the guard reaches no gate crate.

use std::path::Path;

use karo_check_rounds::checks::git_stdout;

// The files of `tree` whose uncommitted state stops its checkout of `to`: a tracked file changed since HEAD that `to` holds differently
// from HEAD, and an untracked file, not ignored, that `to` has and HEAD does not. Sorted, each once.
#[must_use]
pub fn stopping(tree: &Path, to: &str) -> Vec<String> {
    let lines = |args: &[&str]| -> Vec<String> {
        git_stdout(tree, args)
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let moved = lines(&["diff", "--no-renames", "--name-only", "HEAD", to]);
    let changed = lines(&["diff", "--no-renames", "--name-only", "HEAD"]);
    let added = lines(&[
        "diff",
        "--no-renames",
        "--name-only",
        "--diff-filter=A",
        "HEAD",
        to,
    ]);
    let untracked = karo_base::untracked::under(tree, &[]);
    let mut out: Vec<String> = changed
        .into_iter()
        .filter(|p| moved.contains(p))
        .chain(untracked.into_iter().filter(|p| added.contains(p)))
        .collect();
    out.sort();
    out.dedup();
    out
}

// The command that commits `files` as the coordinator's on its HEAD and files them onto `staging`, the tree moved after.
#[must_use]
pub fn command(files: &[String]) -> String {
    format!(
        "make file-staged MSG=\"<subject>\" FILES=\"{}\"",
        files.join(" ")
    )
}

#[cfg(test)]
mod tests;
