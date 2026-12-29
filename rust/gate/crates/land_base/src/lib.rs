// What every crate of the landing reads: git in a tree, the two branches, and what stands unfinished.

pub mod backup;
pub mod branches;
pub mod ended_fixup;
pub mod index_lock;
pub mod lay;
pub mod scratch_tree;
pub mod taken_ids;
#[cfg(any(test, feature = "testkit"))]
pub mod testkit;
pub mod tools_look;
pub mod unfinished;

use std::path::{Path, PathBuf};

use karo_gate_core::Reply;

use unfinished::git;

// The name a landing's lines carry where no `make` is above it.
pub const LAND: &str = "land";

// The hand-in's mark in its commit's message, from the plan crate.
pub const MARK: &str = karo_gate_plan::plan::HAND_IN_MARK;

// Where a hand-in's scratch commit is kept while it stands.
pub use karo_gate_comments::comment_form::only::HAND_IN_REFS as REFS;

// An I/O failure's text, for the landing's own file and process errors, which a caller reads only as its failure.
pub fn io<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

// A directory's last component, "" where it has none.
#[must_use]
pub fn name_of(d: &Path) -> String {
    d.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

// The landing's make target, by the reading every writer of phase lines shares (`karo_base::make::outermost_goal`); `land` where no
// `make` is above it or its command line names no goal.
#[must_use]
pub fn run_target(proc_root: &Path, pid: u32) -> String {
    karo_base::make::outermost_goal(proc_root, pid).unwrap_or_else(|| LAND.to_owned())
}

// `git -C tree args`, a step that fails only where something is badly wrong: its stdout trimmed, or what it said.
pub fn must(tree: &Path, args: &[&str]) -> Result<String, String> {
    let (rc, out) = git(tree, args)?;
    if rc != 0 {
        return Err(format!(
            "git {} failed in {}: {}",
            args.join(" "),
            tree.display(),
            out.trim()
        ));
    }
    Ok(out.trim().to_owned())
}

// The git common directory of `tree`'s clone, where the lane's log and its repairs stand. Read from the
// tree's `.git` where that settles it, else asked of git.
pub fn common_dir(tree: &Path) -> Result<PathBuf, String> {
    let settled = karo_text::layout::settled_git_dir(tree);
    if let Some(dir) = settled.and_then(|_| karo_text::layout::common_dir(tree)) {
        return Ok(dir);
    }
    let (rc, out) = git(
        tree,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    if rc != 0 {
        return Err(format!("{} is no git tree: {}", tree.display(), out.trim()));
    }
    Ok(PathBuf::from(out.trim()))
}

#[cfg(test)]
mod tests;
