// THE CLONE LEFT BEHIND ITS FILING, AND WHAT HOLDS IT THERE (499 T82): a filing replays the coordinator's commits onto `staging` and then
// moves the tree onto the new tip by a plain checkout; where uncommitted files of the tree would be overwritten by that checkout, the
// tree stays at its old commit. These are those files, and the one command that files them so the next move goes through. In the
// guard's library because the unfiled Stop rule (`promise/unfiled.rs`) and `make file-staged` (`l7r_gate_land_filing`'s
// `file_staged/replay.rs`) both name them, and the guard reaches no gate crate.
// WHY: on 2026-12-21 from ~04:50Z to ~05:05Z the tree stood behind `staging` for an arbiter ruling in specs/491-fast-tests/arbiter.jsonl
// and two conversions' queue lines left uncommitted there; file-staged said only "the clone not moved" and the Stop named
// `make file-staged COMMITTED=1`, which cannot move it.
// GUARD_EDIT_OK: feature 499 T82 - adding an operation, the files that keep the coordinator's tree behind staging

use std::path::Path;

use l7r_check_rounds::checks::git_stdout;

// The files of `tree` whose uncommitted state stops its checkout of `to`: a tracked file changed since HEAD that `to` holds
// differently from HEAD, and an untracked (not ignored) file where `to` has one and HEAD none. Sorted, each once.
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
    let untracked = lines(&["ls-files", "--others", "--exclude-standard"]);
    let mut out: Vec<String> = changed
        .into_iter()
        .filter(|p| moved.contains(p))
        .chain(untracked.into_iter().filter(|p| added.contains(p)))
        .collect();
    out.sort();
    out.dedup();
    out
}

// The command that files `files` - committed as the coordinator's on its HEAD and filed onto `staging`, the tree moved after.
#[must_use]
pub fn command(files: &[String]) -> String {
    format!(
        "make file-staged MSG=\"<subject>\" FILES=\"{}\"",
        files.join(" ")
    )
}

#[cfg(test)]
mod tests;
