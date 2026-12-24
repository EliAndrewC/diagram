// What the no-commit apply ([`super::apply::apply`]) of a commit would stop on, asked before anything is applied: the same merge and the
// same rules ([`super::resolve_all`]), with the asking tree, its index and its refs untouched. `make builder-checks` asks it before a
// builder compiles (`rust/gate/crates/land_hand_in/src/hand_in/foreseen.rs`).
//
// - The merge is git's own of the two commits (`merge-tree`), its base the commit's parent, as a cherry-pick's is, and with the two
//   drivers failing that the apply fails. Most asks end here, with no conflict.
// - The rules read an unmerged index and the files beside each path. So the conflicted paths' stages stand in the index of a scratch tree
//   under the temporary directory, HEAD at the commit applied onto, with the directories the rules read checked out. It is a linked
//   worktree by its two files alone, and the repository's list of worktrees never names it.
//
// The generated page is no conflict: the apply regenerates it.

use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_gate_core::spawn;

use super::super::unfinished::{git, git_apart, lines};
use super::super::{common_dir, io};
use super::ledger::NO_UNION;
use super::{feature_dir, ident_json, refs_ident, resolve_all, Form, NO_DRIVER, PAGE};

// Each path that applying `sha` onto the commit `onto` would stop on, `<path> (<why>)`; empty where it would not stop.
//
// # Errors
// Git failed, or a rule could not be asked: nothing is known of the conflict.
pub fn stops(root: &Path, sha: &str, onto: &str) -> Result<Vec<String>, String> {
    // a commit cut before the features moved is asked as the apply picks it
    let sha = &*super::relaid::onto(root, sha, onto)?;
    let base = format!("--merge-base={sha}^");
    let args = [
        "-c",
        NO_DRIVER,
        "-c",
        NO_UNION,
        "-c",
        "core.quotePath=false",
        "merge-tree",
        "--write-tree",
        "--no-messages",
        &base,
        onto,
        sha,
    ];
    // stdout alone is the stages: a feature's plan, both sides changed, has its driver say on stderr that it leaves it to git's merge
    let (rc, out, err) = git_apart(root, &args)?;
    if rc == 0 {
        return Ok(Vec::new());
    }
    if rc != 1 {
        return Err(format!("git merge-tree said: {}", lines(&err).join(" | ")));
    }
    let (merged, stages) = out.split_once('\n').unwrap_or_default();
    let mut paths: Vec<String> = stages
        .lines()
        .filter_map(|l| Some(l.split_once('\t')?.1.to_owned()))
        .collect();
    paths.dedup();
    let dir = l7r_base::tempdir::TempDir::new("l7r-foresee");
    let tree = scratch(root, dir.path(), onto)?;
    stopped_index(&tree, merged, stages, &paths)?;
    paths.retain(|p| p != PAGE);
    Ok(resolve_all(&tree, &paths, sha, Form::NoCommit)?
        .err()
        .unwrap_or_default())
}

// A work tree of `root`'s repository under `dir`, empty, its HEAD at `onto`.
fn scratch(root: &Path, dir: &Path, onto: &str) -> Result<PathBuf, String> {
    let (tree, own) = (dir.join("tree"), dir.join("git"));
    for d in [&tree, &own] {
        std::fs::create_dir_all(d).map_err(io)?;
    }
    let common = common_dir(root)?;
    for (file, text) in [
        (own.join("commondir"), format!("{}\n", common.display())),
        (own.join("HEAD"), format!("{onto}\n")),
        (tree.join(".git"), format!("gitdir: {}\n", own.display())),
    ] {
        std::fs::write(file, text).map_err(io)?;
    }
    Ok(tree)
}

// `tree`'s index as the stopped apply leaves it: the tree `merged` with each of `paths` at its `stages` (merge-tree's lines, which are
// `update-index`'s own), and the directories the paths' rules read written out.
pub(super) fn stopped_index(
    tree: &Path,
    merged: &str,
    stages: &str,
    paths: &[String],
) -> Result<(), String> {
    let ran = |args: &[&str]| match git(tree, args)? {
        (0, _) => Ok(()),
        (_, why) => Err(format!("git {} said: {}", args[0], why.trim())),
    };
    ran(&["read-tree", merged])?;
    let mut read: Vec<String> = paths.iter().filter_map(|p| beside(p)).collect();
    read.sort();
    read.dedup();
    if !read.is_empty() {
        let mut args = vec!["checkout", "-q", "--"];
        args.extend(read.iter().map(String::as_str));
        ran(&args)?;
    }
    // a rule writes the file it resolves, and the scratch tree holds only the directories read out above
    for dir in paths.iter().filter_map(|p| Path::new(p).parent()) {
        std::fs::create_dir_all(tree.join(dir)).map_err(io)?;
    }
    let gone = "0".repeat(merged.trim().len());
    let mut info: String = paths.iter().map(|p| format!("0 {gone}\t{p}\n")).collect();
    info += stages;
    let mut set = Command::new("git");
    set.arg("-C")
        .arg(tree)
        .args(["update-index", "--index-info"]);
    let done = spawn::fed_bytes(&mut set, info.into_bytes()).map_err(io)?;
    if done.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&done.stderr);
    Err(format!(
        "git update-index refused the stages: {}",
        lines(&why).join(" | ")
    ))
}

// The directory `path`'s rule reads files of beside the path itself: its feature's, or its process ident's.
fn beside(path: &str) -> Option<String> {
    let of_ident = refs_ident(path).or_else(|| ident_json(path)).is_some();
    if of_ident {
        return path.rsplit_once('/').map(|(dir, _)| dir.to_owned());
    }
    l7r_gate_core::spec_dir::feature_of(path).map(|_| feature_dir(path))
}
