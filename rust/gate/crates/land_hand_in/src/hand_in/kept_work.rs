// A HAND-IN'S WORK IS A COMMIT BEFORE ANYTHING ELSE IS DONE WITH IT (501 T91; the GM 2026-12-22: "Surely there's a better way to protect
// unsaved work, right?"). As the hand-in starts, the whole tree as its builder left it - new files too, a resume's hand resolutions
// too - is committed on the tree's HEAD without touching the tree, its index or its HEAD, and kept at `refs/l7r/hand-in-work/
// <feature>-<task>`, one a task. It stands whatever stops the hand-in, killed or refused, and is deleted once the work is handed in. WHY:
// 491 T58's scratch commit lacked the last edits its builder made after an earlier stop, so its 41 files stood in the tree alone.
//
// NOT ON THE TASK BRANCH: every reader of the hand-in refs (`task_refs::read`) takes a task branch's commit as a hand-in made, to be
// queued, landed and swept (463 T158, `tests/branch.rs`), so work not handed in is kept beside them.
//
// Nothing is kept where the tree has no change, nor over paths still unmerged: those hold a conflict's markers, and the commit kept
// before them, the work whole, stands.

use std::path::Path;
use std::process::Command;

use l7r_gate_task_brief::builder_done::Found;
use l7r_lane::lane_log::ref_name;

use super::super::unfinished::{git, git_dir};
use super::must;

// Where the commits are kept.
pub(super) const WORK: &str = "refs/l7r/hand-in-work/";
// The index the commit is written from, in the tree's own git directory.
const INDEX: &str = "l7r-hand-in-work-index";

fn refs(f: &Found) -> impl Iterator<Item = String> + '_ {
    let name = |t: &String| format!("{WORK}{}", ref_name(f.feature(), t));
    f.tasks().iter().map(name)
}

// The tree's work committed and kept: its commit, none where there is nothing to keep (the module's doc).
pub(super) fn keep(f: &Found) -> Result<Option<String>, String> {
    let tree = f.tree();
    if !must(tree, &["ls-files", "-u"])?.is_empty()
        || must(tree, &["status", "--porcelain"])?.is_empty()
    {
        return Ok(None);
    }
    let dir = git_dir(tree)?;
    let index = dir.join(INDEX);
    // the tree's own index as the start, so only what changed is read
    std::fs::copy(dir.join("index"), &index).map_err(|e| format!("{}: {e}", index.display()))?;
    let written = by_index(tree, &index, &["add", "-A"])
        .and_then(|_| by_index(tree, &index, &["write-tree"]));
    let _ = std::fs::remove_file(&index);
    let files = written?;
    let sha = must(
        tree,
        &["commit-tree", &files, "-p", "HEAD", "-m", &f.message()],
    )?;
    for name in refs(f) {
        must(tree, &["update-ref", &name, &sha])?;
    }
    Ok(Some(sha))
}

// `git args` in `tree` on the index at `index`, its output.
fn by_index(tree: &Path, index: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(tree)
        .args(args)
        .env("GIT_INDEX_FILE", index);
    let out = l7r_gate_core::spawn::output(&mut cmd).map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "git {} failed in {}: {}",
            args.join(" "),
            tree.display(),
            why.trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

// The kept commits deleted: the work is handed in.
pub(super) fn spent(f: &Found) {
    for name in refs(f) {
        let _ = git(f.tree(), &["update-ref", "-d", &name]);
    }
}

// What a hand-in that did not end says of the commit `kept`, "" where none was.
pub(super) fn said(f: &Found, kept: Option<&str>) -> String {
    let at = refs(f).next().unwrap_or_default();
    kept.map_or(String::new(), |sha| {
        format!(
            "hand-in: the work as this run found it is kept whole, a commit: {at} {}\n",
            super::Hand::short(sha)
        )
    })
}

#[cfg(test)]
mod tests;
