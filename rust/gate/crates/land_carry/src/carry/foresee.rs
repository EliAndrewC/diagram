// What the no-commit apply ([`super::apply::apply`]) of a commit would stop on, asked before anything is applied: the same merge and the
// same rules ([`super::resolve_all`]), with the asking tree, its index and its refs untouched. `make builder-checks` asks it before a
// builder compiles (`rust/gate/crates/land_hand_in/src/hand_in/foreseen.rs`).
//
// - The merge is git's own of the two commits (`merge-tree`), its base the commit's parent, as a cherry-pick's is, and with the two
//   drivers failing that the apply fails. Most asks end here, with no conflict. It runs in the scratch tree below: git writes a driver's
//   three sides beside where it runs, `.merge_file_*`, and an ask ended at its limit left them in the builder's tree.
// - The rules read an unmerged index and the files beside each path. So the conflicted paths' stages stand in the index of a scratch tree
//   under the temporary directory, HEAD at the commit applied onto, with what the rules read ([`beside`]) checked out. Its index holds
//   nothing else: the whole tree's is 39,000 files, read and written again at each command. It is a linked worktree by its two files
//   alone, and the repository's list of worktrees never names it.
//
// The generated page is no conflict: the apply regenerates it.

use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_gate_core::spawn;

use super::super::unfinished::{git, git_apart, lines};
use super::super::{common_dir, io};
use super::ledger::NO_UNION;
use super::{claims_rows, feature_dir, ident_json, refs_ident, resolve_all, Form, NO_DRIVER, PAGE};

// A plan's driver set to its own fallback (`scripts/container/setup-dev-env.sh`): outside a `git merge` it leaves every plan to that
// (`pull_plan.rs`), after a start of the gate for each.
const PLAN_AS_TEXT: &str = "merge.plan.driver=git merge-file --diff-algorithm histogram %A %O %B";
// Which merge a file takes: read by the merge where it runs, and asked of the scratch index (`ledger::is_union`).
const ATTRIBUTES: &str = ".gitattributes";

// Each path that applying `sha` onto the commit `onto` would stop on, `<path> (<why>)`; empty where it would not stop.
//
// # Errors
// Git failed, or a rule could not be asked: nothing is known of the conflict.
pub fn stops(root: &Path, sha: &str, onto: &str) -> Result<Vec<String>, String> {
    // a commit cut before the features moved is asked as the apply picks it
    let sha = &*super::relaid::onto(root, sha, onto)?;
    let dir = l7r_base::tempdir::TempDir::new("l7r-foresee");
    let tree = scratch(root, dir.path(), onto)?;
    let base = format!("--merge-base={sha}^");
    let args = [
        "-c",
        NO_DRIVER,
        "-c",
        NO_UNION,
        "-c",
        PLAN_AS_TEXT,
        "-c",
        "core.quotePath=false",
        "merge-tree",
        "--write-tree",
        "--no-messages",
        &base,
        onto,
        sha,
    ];
    // stdout alone is the stages: a merge driver's words are on stderr
    let (rc, out, err) = git_apart(&tree, &args)?;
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
    stopped_index(&tree, merged, stages, &paths)?;
    paths.retain(|p| p != PAGE);
    Ok(resolve_all(&tree, &paths, sha, Form::NoCommit)?
        .err()
        .unwrap_or_default())
}

// A work tree of `root`'s repository under `dir`, its HEAD at `onto`, holding `root`'s attributes alone.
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
    if let Ok(rules) = std::fs::read(root.join(ATTRIBUTES)) {
        std::fs::write(tree.join(ATTRIBUTES), rules).map_err(io)?;
    }
    Ok(tree)
}

// `tree`'s index as the stopped apply leaves it at `paths` and at what their rules read, which is written out: of the tree `merged`, but
// each of `paths` at its `stages` (merge-tree's lines, which are `update-index`'s own).
pub(super) fn stopped_index(
    tree: &Path,
    merged: &str,
    stages: &str,
    paths: &[String],
) -> Result<(), String> {
    let mut read: Vec<String> = paths.iter().flat_map(|p| beside(p)).collect();
    read.sort();
    read.dedup();
    let mut args = vec!["ls-tree", "-r", merged, "--", ATTRIBUTES];
    args.extend(read.iter().map(String::as_str));
    // its rows are `update-index`'s own too
    let (rc, rows, err) = git_apart(tree, &args)?;
    if rc != 0 {
        return Err(format!("git ls-tree said: {}", lines(&err).join(" | ")));
    }
    let held = |at: &String| {
        let mut paths = rows.lines().filter_map(|l| l.split_once('\t'));
        paths.any(|(_, p)| Path::new(p).starts_with(at))
    };
    // git refuses to check out a path the index has nothing at
    read.retain(held);
    indexed(tree, &rows)?;
    if !read.is_empty() {
        let mut args = vec!["checkout", "-q", "--"];
        args.extend(read.iter().map(String::as_str));
        let (rc, said) = git(tree, &args)?;
        if rc != 0 {
            return Err(format!("git checkout said: {}", lines(&said).join(" | ")));
        }
    }
    // a rule writes the file it resolves, and the scratch tree holds only the directories read out above
    for dir in paths.iter().filter_map(|p| Path::new(p).parent()) {
        std::fs::create_dir_all(tree.join(dir)).map_err(io)?;
    }
    let gone = "0".repeat(merged.trim().len());
    let mut info: String = paths.iter().map(|p| format!("0 {gone}\t{p}\n")).collect();
    info += stages;
    indexed(tree, &info)
}

// `rows` put in `tree`'s index.
fn indexed(tree: &Path, rows: &str) -> Result<(), String> {
    let mut set = Command::new("git");
    set.arg("-C")
        .arg(tree)
        .args(["update-index", "--index-info"]);
    let done = spawn::fed_bytes(&mut set, rows.as_bytes().to_vec()).map_err(io)?;
    if done.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&done.stderr);
    Err(format!(
        "git update-index refused the stages: {}",
        lines(&why).join(" | ")
    ))
}

// What `path`'s rule reads beside the path itself, each a file or a directory: its feature's directory, its process ident's, or the other
// file of the process claims.
#[must_use]
pub fn beside(path: &str) -> Vec<String> {
    if path == claims_rows::INDEX || path == claims_rows::BLOCKS {
        return [claims_rows::INDEX, claims_rows::BLOCKS]
            .map(str::to_owned)
            .to_vec();
    }
    let of_ident = refs_ident(path).or_else(|| ident_json(path)).is_some();
    let dir = if of_ident {
        path.rsplit_once('/').map(|(dir, _)| dir.to_owned())
    } else {
        l7r_gate_core::spec_dir::feature_of(path).map(|_| feature_dir(path))
    };
    dir.into_iter()
        .map(|d| d.trim_end_matches('/').to_owned())
        .collect()
}
