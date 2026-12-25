// The idents' `refs.json` on a tree made here, on no checkout: written by the tree they stand in, never merged and never taken from the
// other branch. An ident's list names the files its own files name, so a filing of spec files alone that adds or removes one makes the
// list stale; `staging`'s copy, made from `staging`'s tree, would be wrong on `develop`.
//
// `ours`, the side laid on, passed its checks with its lists as they stand, so only an ident that the change from it touches is written
// (`process_idents/refs/refresh.rs` says which). That holds for a list both sides changed too, for which the merge takes `ours`' copy
// (`spec_files.rs`).

use std::path::Path;

use l7r_gate_process_checks::checks::process_idents::refresh_work;

use super::super::scratch_tree::standing;
use super::{commit, must, spec_files};

// Whether `path` is an ident's `refs.json` (`docs/process/<IDENT>/refs.json`), which `make process-refs` and the filing's door write.
pub(super) fn regenerated(path: &str) -> bool {
    path.strip_prefix("docs/process/")
        .and_then(|r| r.strip_suffix("/refs.json"))
        .is_some_and(|ident| !ident.contains('/'))
}

// The tree `of`, a change laid on commit `ours`, with the `refs.json` of each ident the change touches written from it. `of` itself
// where the change only edits files under `specs/`, as a promotion's merge can: that moves no list, and a checkout is spared.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.specs_alone_laid_at_once
pub(super) fn fresh(tree: &Path, ours: &str, of: &str) -> Result<String, String> {
    let said = must(tree, &["diff", "--no-renames", "--name-status", ours, of])?;
    let changed: Vec<(&str, &str)> = said.lines().filter_map(|l| l.split_once('\t')).collect();
    if changed
        .iter()
        .all(|(how, path)| *how == "M" && path.starts_with("specs/"))
    {
        return Ok(of.to_owned());
    }
    // a commit no branch holds, made only to be checked out
    let at = commit(tree, of, &[ours], "the tree whose refs are written")?;
    let aside = standing(tree, &at)?;
    let paths: Vec<String> = changed.iter().map(|(_, p)| (*p).to_owned()).collect();
    let mut files = Vec::new();
    for path in refresh_work(aside.at(), &paths)? {
        let text = std::fs::read_to_string(aside.at().join(&path)).map_err(super::super::io)?;
        files.push(("100644".to_owned(), path, text));
    }
    if files.is_empty() {
        return Ok(of.to_owned());
    }
    spec_files::written(tree, of, &files, &[])
}

// `ours` and `theirs` merged by the spec files' rules, the lists then written from the merged tree: `Ok(Err)` naming the path left and
// why.
pub(super) fn merged(
    tree: &Path,
    ours: &str,
    theirs: &str,
) -> Result<Result<String, String>, String> {
    match spec_files::merged(tree, ours, theirs)? {
        Ok(of) => fresh(tree, ours, &of).map(Ok),
        Err(why) => Ok(Err(why)),
    }
}
