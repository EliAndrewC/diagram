// A builder's scratch is left out of its hand-in: the new files under the tree's `.scratch/` and its root `*.out` files are
// moved into the tree's own git directory for the hand-in's whole run, so that no `git add -A` of any of its paths stages them,
// said in one line, and put back where they were when the run ends ([`Aside`]'s drop). The hand-in stages the whole tree, and would
// commit such files, some of them tens of megabytes. `.gitignore` names both; this holds where a tree's ignore file lacks them, and
// where a builder forced one into the index past it: that one is taken out of the index too, and comes back untracked. The root logs and
// `<feature>-t<n>-` files and `scratchpad/`, `scratch/`, `tmp/` are refused by the task crate instead (`builder_done/delta.rs`). A file
// HEAD holds is no scratch to set aside: it is the work's, as a deletion of one is.

use std::path::{Path, PathBuf};

use super::super::unfinished::git_dir;
use super::{io, must};

// Where a run's scratch stands while it runs, in the tree's own git directory.
const ASIDE: &str = "karo-scratch-aside";
// The scratch's paths: the scratch directory, and a root file ending `.out`.
// PROCESS: BUILDER_SCRATCH_NOT_COMMITTED.scratch_set_aside
const SCRATCH_DIR: &str = ".scratch";
const SCRATCH_OUT: &str = ".out";

// The scratch of a tree set aside for its hand-in, until its drop puts it back.
pub(super) struct Aside {
    tree: PathBuf,
    dir: PathBuf,
    moved: usize,
}

// `tree`'s new scratch, untracked or staged, moved out of it and out of its index, a run killed before its drop put back first.
// PROCESS: BUILDER_SCRATCH_NOT_COMMITTED.scratch_set_aside
pub(super) fn set_aside(tree: &Path) -> Result<Aside, String> {
    let dir = git_dir(tree)?.join(ASIDE);
    put_back(tree, &dir);
    // the root's `.out` files by name: a pathspec opening with `*` walks every directory of the tree, the ignored ones too
    let named = io(std::fs::read_dir(tree))?.flatten();
    let outs: Vec<String> = named
        .filter(|e| e.file_type().is_ok_and(|t| !t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(SCRATCH_OUT))
        .map(|n| format!("./{n}"))
        .collect();
    let listed = |args: &[&str]| -> Result<Vec<String>, String> {
        let mut args = args.to_vec();
        args.extend(["--", SCRATCH_DIR]);
        args.extend(outs.iter().map(String::as_str));
        let paths = must(tree, &args)?;
        let paths = paths.split('\0').filter(|r| !r.is_empty());
        Ok(paths.map(str::to_owned).collect())
    };
    let untracked = listed(&["ls-files", "-z", "--others"])?;
    // what the index holds and HEAD does not: `git add -f`, and `git add -N`, which a diff of the index leaves out
    let mut staged = listed(&["ls-files", "-z", "--cached"])?;
    if !staged.is_empty() {
        let work = listed(&["ls-tree", "-r", "-z", "--name-only", "HEAD"])?;
        staged.retain(|rel| !work.contains(rel));
    }
    // made before the first move, so a move that fails puts back the ones before it
    let mut aside = Aside {
        tree: tree.to_path_buf(),
        dir,
        moved: 0,
    };
    // a staged file since deleted has nothing to move
    let there = staged
        .iter()
        .filter(|r| tree.join(r).symlink_metadata().is_ok());
    for rel in untracked.iter().chain(there) {
        let to = aside.dir.join(rel);
        io(std::fs::create_dir_all(to.parent().unwrap_or(&aside.dir)))?;
        io(std::fs::rename(tree.join(rel), &to))?;
        aside.moved += 1;
    }
    // after the moves, so a refused move leaves the index as it was
    for rel in &staged {
        must(tree, &["update-index", "--force-remove", "--", rel])?;
    }
    Ok(aside)
}

impl Aside {
    // The hand-in's one line of what it left out, "" where nothing.
    pub(super) fn said(&self) -> String {
        match self.moved {
            0 => String::new(),
            n => format!("hand-in: left out of the hand-in: {n} file(s) of a builder's scratch (.scratch/, a root *.out) - never committed, put back in the tree (497 T13)\n"),
        }
    }
}

impl Drop for Aside {
    fn drop(&mut self) {
        put_back(&self.tree, &self.dir);
    }
}

// Every file under `dir` moved back to its place in `tree`, `dir` then removed; nothing where `dir` is none.
fn put_back(tree: &Path, dir: &Path) {
    for rel in files(dir, Path::new("")) {
        let to = tree.join(&rel);
        if let Some(parent) = to.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::rename(dir.join(&rel), to);
    }
    let _ = std::fs::remove_dir_all(dir);
}

// The files under `dir`'s `rel`, as paths below `dir`.
fn files(dir: &Path, rel: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir.join(rel)) else {
        return Vec::new();
    };
    entries
        .flatten()
        .flat_map(|e| {
            let at = rel.join(e.file_name());
            if e.path().is_dir() {
                files(dir, &at)
            } else {
                vec![at]
            }
        })
        .collect()
}
