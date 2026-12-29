// What the no-commit apply ([`super::apply::apply`]) of a commit would stop on, asked before anything is applied: the same merge and the
// same rules ([`super::resolve::stopped`]), with the asking tree, its index and its refs untouched. `make builder-checks` asks it before a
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
// What grows with a move of a thousand files, though none of it can conflict, is not done (S1924): no list of an ident is regenerated and
// nothing a rule resolves is staged, and past [`NAMED`] paths none is named to a git command that holds each against every file.
//
// The generated page is no conflict: the apply regenerates it.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_gate_core::spawn;
use karo_gate_process_claims::process::{NEW_LAYOUT, OLD_LAYOUT};

use super::super::unfinished::{git_apart, lines, merge_tree};
use super::super::{common_dir, index_lock::past_lock, io};
use super::keyed::NO_KEYED;
pub use super::ledger::unions;
use super::ledger::NO_UNION;
use super::resolve::stopped;
use super::{claims_rows, feature_dir, refs_ident, PAGE};

// A plan's driver set to its own fallback (`scripts/container/setup-dev-env.sh`): outside a `git merge` it leaves every plan to that
// (`pull_plan.rs`), after a start of the gate for each.
// PROCESS: PLAN_MERGED_BY_SECTION.git_merge_alone
const PLAN_AS_TEXT: &str = "merge.plan.driver=git merge-file --diff-algorithm histogram %A %O %B";
// Which merge a file takes: read by the merge where it runs, and asked of the scratch index (`ledger::is_union`).
const ATTRIBUTES: &str = ".gitattributes";

// The paths named to one `git ls-tree`, which holds each against every file it lists: past these the whole is listed, and picked from here.
// Of a tree of 43,394 files, 900 names took 0.08 to 0.12 s, 2,300 0.31 to 0.34 s and the whole 0.14 to 0.16 s (measured 2026-12-26, three runs each at a load of 70, S1924).
// PROCESS: NONE
const NAMED: usize = 1000;

// Each path that applying `sha` onto the commit `onto` would stop on, `<path> (<why>)`; empty where it would not stop.
//
// # Errors
// Git failed, or a rule could not be asked: nothing is known of the conflict.
pub fn stops(root: &Path, sha: &str, onto: &str) -> Result<Vec<String>, String> {
    // a commit cut before the features moved is asked as the apply picks it
    let sha = &*super::relaid::onto(root, sha, onto)?;
    let dir = karo_os::tempdir::TempDir::new("karo-foresee");
    let tree = scratch(root, dir.path(), onto)?;
    let config = [NO_KEYED, NO_UNION, PLAN_AS_TEXT, "core.quotePath=false"];
    let merge = merge_tree(&tree, &config, Some(&format!("{sha}^")), [onto, sha])?;
    if merge.rc == 0 {
        return Ok(Vec::new());
    }
    if merge.rc != 1 {
        let said = lines(&merge.said).join(" | ");
        return Err(format!("git merge-tree said: {said}"));
    }
    let (merged, stages) = (&*merge.tree, &*merge.stages);
    let mut paths: Vec<String> = stages
        .lines()
        .filter_map(|l| Some(l.split_once('\t')?.1.to_owned()))
        .collect();
    paths.dedup();
    stopped_index(&tree, merged, stages, &paths)?;
    paths.retain(|p| p != PAGE);
    stopped(&tree, &paths, sha)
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
    read.push(ATTRIBUTES.to_owned());
    let rows = rows_of(tree, merged, &read)?;
    // written out but for the attributes, which stand already as the asking tree has them
    let held = rows
        .split_terminator('\0')
        .filter_map(|r| r.split_once('\t'));
    let held = held.filter(|(_, path)| *path != ATTRIBUTES);
    let held: String = held.map(|(_, path)| format!("{path}\0")).collect();
    fed(tree, &["update-index", "-z", "--index-info"], &rows)?;
    fed(
        tree,
        &["checkout-index", "-q", "-u", "-z", "--stdin"],
        &held,
    )?;
    // a rule writes the file it resolves, and the scratch tree holds only the directories read out above
    for dir in paths.iter().filter_map(|p| Path::new(p).parent()) {
        std::fs::create_dir_all(tree.join(dir)).map_err(io)?;
    }
    let gone = "0".repeat(merged.trim().len());
    let mut info: String = paths.iter().map(|p| format!("0 {gone}\t{p}\n")).collect();
    info += stages;
    // merge-tree's lines, whose odd names are quoted as this form reads them
    fed(tree, &["update-index", "--index-info"], &info)
}

// The rows of `rev`'s tree at and below `paths`, as `git ls-tree -z` writes them and `git update-index -z --index-info` reads them.
//
// # Errors
// git failed: there is no such tree.
pub fn rows_of(root: &Path, rev: &str, paths: &[String]) -> Result<String, String> {
    let mut args = vec!["ls-tree", "-r", "-z", rev, "--"];
    let few = paths.len() <= NAMED;
    if few {
        args.extend(paths.iter().map(String::as_str));
    }
    let (rc, mut rows, err) = git_apart(root, &args)?;
    if rc != 0 {
        return Err(format!("git ls-tree said: {}", lines(&err).join(" | ")));
    }
    if !few {
        let paths: HashSet<&str> = paths.iter().map(String::as_str).collect();
        let named = |row: &&str| {
            let path = row.trim_end_matches('\0').split_once('\t');
            path.is_some_and(|(_, p)| under(&paths, p))
        };
        rows = rows.split_inclusive('\0').filter(named).collect();
    }
    Ok(rows)
}

// Whether `path` is one of `paths` or stands below one. It is asked of every file of a tree, so it cuts the text and builds no path.
#[must_use]
pub fn under(paths: &HashSet<&str>, path: &str) -> bool {
    let mut dirs = path.match_indices('/').map(|(at, _)| &path[..at]);
    paths.contains(path) || dirs.any(|dir| paths.contains(dir))
}

// `git args` in `tree`, `text` on its input.
pub(in super::super) fn fed(tree: &Path, args: &[&str], text: &str) -> Result<(), String> {
    let (rc, _, err) = past_lock(|| {
        let mut set = Command::new("git");
        set.arg("-C").arg(tree).args(args);
        spawn::fed_bytes(&mut set, text.as_bytes().to_vec()).map_err(io)
    })?;
    if rc == 0 {
        return Ok(());
    }
    let why = lines(&err).join(" | ");
    Err(format!("git {} refused: {why}", args[0]))
}

// What `path`'s rule reads beside the path itself, each a file or a directory: its feature's directory, the decision files a process
// ident's list needs to stand, the other file of the process claims, or a log's new path where this is the one it left.
#[must_use]
pub fn beside(path: &str) -> Vec<String> {
    if let Some(to) = karo_text::logs_dir::moved(path) {
        return vec![to];
    }
    if path == claims_rows::INDEX || path == claims_rows::BLOCKS {
        return [claims_rows::INDEX, claims_rows::BLOCKS]
            .map(str::to_owned)
            .to_vec();
    }
    if let Some(dir) = super::history::dir(path) {
        return vec![format!("{dir}history.md"), format!("{dir}history")];
    }
    if refs_ident(path).is_some() {
        let dir = Path::new(path).with_file_name("");
        let files = NEW_LAYOUT.iter().chain(&OLD_LAYOUT);
        return files.map(|f| dir.join(f).display().to_string()).collect();
    }
    let dir = karo_gate_core::spec_dir::feature_of(path).map(|_| feature_dir(path));
    dir.into_iter()
        .map(|d| d.trim_end_matches('/').to_owned())
        .collect()
}
