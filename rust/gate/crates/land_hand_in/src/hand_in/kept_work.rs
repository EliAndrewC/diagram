// A hand-in's work is a commit before anything else is done with it. As the hand-in starts, the whole tree as its builder left it,
// with new files and a resume's hand resolutions, is committed on the tree's HEAD without touching the tree, its index or its HEAD,
// and kept at `refs/l7r/hand-in-work/<feature>-<task>`, one a task. It stands whatever stops the hand-in, killed or refused, and is
// deleted once the work is handed in. The scratch commit is not enough: it lacks what the builder edits after a stop, and those
// edits would stand in the tree alone.
//
// It is not on the task branch, since every reader of the hand-in refs (`task_refs::read`) takes a task branch's commit as a
// hand-in made, to be queued, landed and swept.
//
// Nothing is kept where the tree has no change, nor over paths still unmerged: those hold a conflict's markers, and the commit kept
// before them, the work whole, stands.

use std::fs::File;
use std::path::Path;
use std::process::Command;

use l7r_gate_task_brief::builder_done::Found;
use l7r_lane::lane_log::ref_name;

use super::super::carry::foresee;
use super::super::unfinished::{git, git_dir, merge_tree};
use super::{must, staging};

// Where the commits are kept.
pub(super) const WORK: &str = "refs/l7r/hand-in-work/";
// The index the commit is written from, in the tree's own git directory.
const INDEX: &str = "l7r-hand-in-work-index";
// The index [`keep`] staged the whole work in, left there for [`staged`].
const STAGED: &str = "l7r-hand-in-staged-index";

fn refs(f: &Found) -> impl Iterator<Item = String> + '_ {
    let name = |t: &String| format!("{WORK}{}", ref_name(f.feature(), t));
    f.tasks().iter().map(name)
}

// The tree's work committed and kept: its commit, none where there is nothing to keep.
// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.hand_in_work_kept
pub(super) fn keep(f: &Found) -> Result<Option<String>, String> {
    let tree = f.tree();
    let index = git_dir(tree)?.join(STAGED);
    // one a killed run left is of another work
    let _ = std::fs::remove_file(&index);
    // git is asked once what changed: whether there is work to keep, and what to stage of it
    let Some(said) = staging::work(tree)? else {
        return Ok(None);
    };
    let files = filled(tree, &index, &|| staging::put(tree, Some(&index), &said))?;
    let sha = must(
        tree,
        &["commit-tree", &files, "-p", "HEAD", "-m", &f.message()],
    )?;
    for name in refs(f) {
        must(tree, &["update-ref", &name, &sha])?;
    }
    Ok(Some(sha))
}

// The index [`keep`] staged the work in made `tree`'s own, so that the files are not read and written to git's store a second time. The
// caller stages the tree after it, which takes what was edited since; so where there is no such index, only time is lost.
pub(super) fn staged(tree: &Path) {
    if let Ok(dir) = git_dir(tree) {
        let _ = std::fs::rename(dir.join(STAGED), dir.join("index"));
    }
}

// The git tree of the work `kept` ([`keep`]), else [`snapshot`]: what this run has just written is not staged and written again for each of
// its questions.
pub(super) fn tree_of(tree: &Path, kept: Option<&str>) -> Result<String, String> {
    kept.map_or_else(
        || snapshot(tree),
        |sha| must(tree, &["rev-parse", &format!("{sha}^{{tree}}")]),
    )
}

// The git tree of all `tree` holds now, new files too, its own index untouched.
pub(super) fn snapshot(tree: &Path) -> Result<String, String> {
    snapshot_by(tree, &git_dir(tree)?.join(INDEX))
}

// [`snapshot`], written through an index at `index`, removed after.
pub(super) fn snapshot_by(tree: &Path, index: &Path) -> Result<String, String> {
    written(tree, index, &|| staging::all_on(tree, Some(index)))
}

// The git tree of the commit `from` with what `tree` holds now at `paths`, one that is
// gone from disk gone from it. The whole work where that cannot be written.
//
// It goes through no index of the whole tree, whose 39,000 rows read and written twice took half a second and more: an index of `paths`
// alone, as `from` has them and then as the tree does, and git lays the difference over `from`. Renames are not looked for: to git
// every other file of `from` is one the other side added, and a directory's rename would carry them along.
pub(super) fn snapshot_of(
    tree: &Path,
    index: &Path,
    from: &str,
    paths: &[String],
) -> Result<String, String> {
    let laid = || {
        let mut set = on_index(tree, index, &["update-index", "-z", "--index-info"]);
        let rows = foresee::rows_of(tree, from, paths)?;
        let put = l7r_gate_core::spawn::fed_bytes(&mut set, rows.into_bytes());
        let put = put.is_ok_and(|o| o.status.success());
        let before = by_index(tree, index, &["write-tree"])?;
        staging::only(tree, index, paths)?;
        let after = by_index(tree, index, &["write-tree"])?;
        let config = ["merge.renames=false", "merge.directoryRenames=false"];
        let merge = merge_tree(tree, &config, Some(&before), [from, &after])?;
        (put && merge.rc == 0)
            .then_some(merge.tree)
            .ok_or(merge.said)
    };
    let laid = laid();
    let _ = std::fs::remove_file(index);
    laid.or_else(|_| snapshot_by(tree, index))
}

// [`filled`], the copy at `index` removed after.
fn written(
    tree: &Path,
    index: &Path,
    staged: &dyn Fn() -> Result<(), String>,
) -> Result<String, String> {
    let written = filled(tree, index, staged);
    let _ = std::fs::remove_file(index);
    written
}

// The git tree of `tree`'s own index once `staged` has put its work in the copy at `index`.
fn filled(
    tree: &Path,
    index: &Path,
    staged: &dyn Fn() -> Result<(), String>,
) -> Result<String, String> {
    // the tree's own index as the start, so only what changed is read; its mtime kept, since git reads a file again where the index is
    // no newer than it, and a newer copy would hide an edit of the same size made in the clock tick the index was written in
    let own = git_dir(tree)?.join("index");
    std::fs::copy(&own, index)
        .and_then(|_| std::fs::metadata(&own)?.modified())
        .and_then(|at| File::options().write(true).open(index)?.set_modified(at))
        .map_err(|e| format!("{}: {e}", index.display()))?;
    staged().and_then(|()| by_index(tree, index, &["write-tree"]))
}

fn on_index(tree: &Path, index: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(tree)
        .args(args)
        .env("GIT_INDEX_FILE", index);
    cmd
}

// `git args` in `tree` on the index at `index`, its output.
pub(super) fn by_index(tree: &Path, index: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = on_index(tree, index, args);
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
