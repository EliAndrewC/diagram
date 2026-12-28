// The paths a failing test's message names, kept where they are files of the tree. A message prints the values its assertion
// compared, and a test of a tool that reads paths compares made-up ones (`specs/999-x/plan.md`, `rust/c/src/lib.rs`). Such a path
// is no file found wrong: kept, it would stand among a repair's reds and put a crate that is not there into its brief's `CRATE=`.
//
// A path the tree lacks is kept where one of the tree's last [`BACK`] commits deleted it, since a check that finds a file gone names
// it, and the change that deleted it is the one at fault. Where git cannot say, every path is kept, as a true one lost would place
// the red on the wrong change.
//
// Only a test's message is read so. A shell check's finding (`findings.rs`) is about the tree's own files and holds no made-up path.

use std::cell::OnceCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{findings, Kind, Red, PANICKED, WORKSPACE};

// How many commits back a deleted file is still a path of the tree (GUESS knob: well past the changes one snapshot carries; the git
// call took 0.3 s over them on 2026-12-27).
const BACK: &str = "-n300";

// Which paths are the tree's, its deleted files asked of git at the first path it lacks and once a reading.
pub(super) struct Paths<'a> {
    tree: &'a Path,
    deleted: OnceCell<Option<BTreeSet<String>>>,
}

impl<'a> Paths<'a> {
    pub(super) fn of(tree: &'a Path) -> Self {
        Self {
            tree,
            deleted: OnceCell::new(),
        }
    }

    // Whether `file`, from the tree's root, is one the tree holds or lately held.
    fn hold(&self, file: &str) -> bool {
        self.tree.join(file).exists()
            || self
                .deleted
                .get_or_init(|| deleted(self.tree))
                .as_ref()
                .is_none_or(|gone| gone.contains(file))
    }
}

// The files the last [`BACK`] commits of `tree` deleted or moved away; none where git could not say.
fn deleted(tree: &Path) -> Option<BTreeSet<String>> {
    let args = [
        "log",
        BACK,
        "--diff-filter=D",
        "--no-renames",
        "--name-only",
        "--format=",
    ];
    crate::git::git(tree, &args).map(|said| said.lines().map(str::to_owned).collect())
}

// The paths of `known` a failing test's message names, read on the lines after its `panicked at` line. `panic` is the test's file
// while its message is being read; returned is the same for the next line, none once the message ends.
pub(super) fn units(
    line: &str,
    panic: Option<String>,
    (roots, known): (&[PathBuf], &Paths),
    add: &mut impl FnMut(Red),
) -> Option<String> {
    if let Some((_, at)) = line.split_once(PANICKED) {
        let path = at.split(':').next().unwrap_or_default().trim();
        return Some(format!("{WORKSPACE}{path}"));
    }
    let test = panic?;
    if line.trim().is_empty() || line.starts_with("note:") {
        return None;
    }
    for file in findings::paths(line, roots) {
        if !known.hold(&file) {
            continue;
        }
        add(Red {
            unit: format!("{file} named by {test} test"),
            kind: Kind::Named {
                file,
                test: test.clone(),
            },
        });
    }
    Some(test)
}

#[cfg(test)]
mod tests;
