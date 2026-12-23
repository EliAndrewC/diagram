// A BUILDER'S SCRATCH IS LEFT OUT OF ITS HAND-IN (497 T13): the untracked files under the tree's `.scratch/` and its root `*.out`
// files are moved into the tree's own git directory for the hand-in's whole run, so no `git add -A` of any of its paths stages them,
// said in one line, and put back where they were when the run ends ([`Aside`]'s drop). WHY: staging held 17 such files (491 T03's
// 14, `491-t03-branch.json` alone 27,075,031 bytes; 495 T29's 2; 495 T92's 1), committed by hand-ins because `.scratch/` was ignored
// by nothing and the hand-in stages the whole tree. `.gitignore` names both now; this holds where a tree's ignore file lacks them or
// a builder forced one in. A root `*.out` is the other name the month's hand-ins show (r278's `main-r278-done.out`, removed by
// r279; `468-t158-hand.out`); the root logs and `<feature>-t<n>-` files and `scratchpad/`, `scratch/`, `tmp/` stay the task
// crate's refusals (`builder_done/delta.rs`, 468 T151, 477 T457). A tracked file is no scratch to set aside: it is the work's, as
// a deletion of one is.

use std::path::{Path, PathBuf};

use super::super::unfinished::git_dir;
use super::{io, must};

// Where a run's scratch stands while it runs, in the tree's own git directory.
const ASIDE: &str = "l7r-scratch-aside";
// The scratch's paths: the scratch directory, and a root file ending `.out`.
const SCRATCH_DIR: &str = ".scratch";
const SCRATCH_OUT: &str = ".out";

// THE SCRATCH OF A TREE SET ASIDE FOR ITS HAND-IN, until drop puts it back.
pub(super) struct Aside {
    tree: PathBuf,
    dir: PathBuf,
    moved: usize,
}

// `tree`'s untracked scratch moved out of it, a run killed before its drop put back first.
pub(super) fn set_aside(tree: &Path) -> Result<Aside, String> {
    let dir = git_dir(tree)?.join(ASIDE);
    put_back(tree, &dir);
    // the root's `.out` files by name: a pathspec opening with `*` walks every directory of the tree, the ignored ones too (502 T21)
    let named = io(std::fs::read_dir(tree))?.flatten();
    let outs: Vec<String> = named
        .filter(|e| e.file_type().is_ok_and(|t| !t.is_dir()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(SCRATCH_OUT))
        .map(|n| format!("./{n}"))
        .collect();
    let mut args = vec!["ls-files", "-z", "--others", "--", SCRATCH_DIR];
    args.extend(outs.iter().map(String::as_str));
    let listed = must(tree, &args)?;
    // made before the first move, so a move that fails puts back the ones before it
    let mut aside = Aside {
        tree: tree.to_path_buf(),
        dir,
        moved: 0,
    };
    for rel in listed.split('\0').filter(|r| !r.is_empty()) {
        let to = aside.dir.join(rel);
        io(std::fs::create_dir_all(to.parent().unwrap_or(&aside.dir)))?;
        io(std::fs::rename(tree.join(rel), &to))?;
        aside.moved += 1;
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
