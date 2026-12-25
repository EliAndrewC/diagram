// Whether a filing holds files under `specs/` alone, so that it goes onto `develop` at once, and which. No check that compiles reads
// `specs/` (`rustc_base`'s `under`), so the promotion has nothing to say of such a filing that its own checks have not said.
//
// Such a filing waits all the same where:
// - it takes a file away. A feature moved between the folders, a close or a reopening, is judged by itself, whole (`moves.rs`);
// - `develop` lacks a file it edits, or holds one it adds: that file's own filing or removal is on `staging` alone;
// - a feature it adds a file to stands elsewhere on `develop` or not at all: the file would make a second directory of it;
// - a new feature's directory is added where the layouts of `specs/` differ, the move of it being on `staging` alone: no one path is right
//   on both. A standalone task's path is one in both layouts;
// - it finishes a task: a ticked task is judged by its review record, which may be on `staging` alone, as its code may be;
// - it edits a `tasks.md` that `develop` holds with other text: git can merge two such lists without a conflict and still lose or double
//   a box, so only an equal copy is taken;
// - its edits do not merge with `develop`'s copies cleanly ([`merged`]).

use std::path::Path;

use l7r_records::features::lookup::{self, Feature, Folder, Unit};
use l7r_records::features::task_file;
use l7r_records::features::tasks::{all_text_at, ticked_ids};

use super::super::branches::STAGING;
use super::super::carry::tasks_md;
use super::super::taken_ids::{features, number};
use super::super::unfinished::merge_tree;
use super::{commit, moves::Move, must, refs::regenerated, spec_files};

// The files that the filing `tip`..`to` adds or edits, for `develop` at `d` to take, the idents' `refs.json` and the features it moves
// (`moves`) aside: `Ok(Err)` says why it waits. `homes` are the features of `tip` and of `d`.
//
// # Errors
// A git call that fails, or a revision that cannot be read.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.specs_alone_laid_at_once
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break
pub(super) fn files(
    tree: &Path,
    [tip, d, to]: [&str; 3],
    homes: [&[Feature]; 2],
    moves: &[Move],
) -> Result<Result<Vec<String>, String>, String> {
    let said = must(tree, &["diff", "--no-renames", "--name-status", tip, to])?;
    let changed: Vec<(&str, &str)> = said
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(_, path)| !regenerated(path) && !moves.iter().any(|m| m.holds(path)))
        .collect();
    if let Some((_, path)) = changed.iter().find(|(_, p)| !p.starts_with("specs/")) {
        return Ok(Err(format!(
            "it carries {path}, and only files under specs/ go there at once"
        )));
    }
    if let Some((_, path)) = changed.iter().find(|(how, _)| *how == "D") {
        return Ok(Err(format!("it takes away {path}")));
    }
    if changed.is_empty() {
        return Ok(Ok(Vec::new()));
    }
    // read over a feature's every list, since a filing's roll-over moves a box it finds ticked out of tasks.md
    let listed = features(tree, tip, to)?;
    for dir in listed
        .iter()
        .filter(|d| !moves.iter().any(|m| m.name == **d))
    {
        let before = ticked_ids(&all_text_at(tree, tip, dir));
        let after = ticked_ids(&all_text_at(tree, to, dir));
        if let Some(first) = after.difference(&before).next() {
            return Ok(Err(format!("it ticks {} {first}", number(dir))));
        }
    }
    let mut files = Vec::new();
    for (how, path) in changed {
        let waits = if how == "A" {
            kept_off(homes, path).or_else(|| stands(tree, d, path))
        } else {
            edit_waits(tree, [tip, d], path)
        };
        if let Some(why) = waits.or_else(|| finishes(tree, [tip, to], path)) {
            return Ok(Err(why));
        }
        files.push(path.to_owned());
    }
    Ok(Ok(files))
}

// The tree of `develop` at `d` with what the filing `tip`..`to` does to `files` merged in, or the paths that conflict. The filing's side
// is a commit no branch holds, `tip` with those files alone, so nothing else that `staging` has moves. Renames are not followed: what
// `staging` holds beyond `develop` reads as removed there, and an edit would be laid in a like-named file.
//
// # Errors
// A git call that fails.
pub(super) fn merged(
    tree: &Path,
    [tip, d, to]: [&str; 3],
    files: &[String],
) -> Result<Result<String, String>, String> {
    let of = spec_files::with_files(tree, tip, to, files)?;
    let own = commit(tree, &of, &[tip], "the filing's own files")?;
    let merge = merge_tree(tree, &["merge.renames=false"], Some(tip), [d, &own])?;
    if merge.rc == 0 {
        return Ok(Ok(merge.tree));
    }
    let mut paths: Vec<&str> = merge
        .stages
        .lines()
        .filter_map(|l| Some(l.split_once('\t')?.1))
        .collect();
    paths.dedup();
    Ok(Err(format!(
        "its edits do not merge with develop's copies cleanly: {}",
        paths.join(", ")
    )))
}

// Why the new file `path` is none `develop` takes at once, by its place alone; `homes` are the features of `staging`'s tip and of
// `develop`'s.
fn kept_off([staging, develop]: [&[Feature]; 2], path: &str) -> Option<String> {
    let read = lookup::read(path)?;
    let name = match read.unit {
        Unit::Feature(name) => name,
        Unit::Standalone(id) => {
            let closed = read.folder == Some(Folder::Closed);
            return closed.then(|| format!("it adds {id} closed already"));
        }
    };
    let of = |all: &[Feature]| all.iter().any(|f| f.name == name);
    if !of(staging) && !of(develop) {
        let laid = |all: &[Feature]| all.iter().any(|f| f.folder.is_some());
        return (laid(staging) != laid(develop)).then(|| {
            format!("feature {name} is new, and specs/ has another layout there than on {STAGING}")
        });
    }
    (!develop.iter().any(|f| f.path == read.home))
        .then(|| format!("develop holds no {} for {path}", read.home))
}

// Why the new file `path` waits for what `develop` at `d` holds.
fn stands(tree: &Path, d: &str, path: &str) -> Option<String> {
    let held = spec_files::file(tree, d, path).is_ok();
    held.then(|| format!("develop holds {path} already"))
}

// Why the edit of `path`, which `staging` held at `tip`, waits for what `develop` at `d` holds.
fn edit_waits(tree: &Path, [tip, d]: [&str; 2], path: &str) -> Option<String> {
    let Ok(there) = spec_files::file(tree, d, path) else {
        return Some(format!("it edits {path}, which develop lacks"));
    };
    (tasks_md(path) && spec_files::file(tree, tip, path) != Ok(there))
        .then(|| format!("it edits {path}, a list develop holds with other text"))
}

// Why the filing's `path`, a task's own file, waits: the task is finished at `to` and was not at `tip`.
fn finishes(tree: &Path, [tip, to]: [&str; 2], path: &str) -> Option<String> {
    let text = |at| spec_files::file(tree, at, path).map_or(String::new(), |(_, text)| text);
    let name = path.rsplit('/').next().unwrap_or_default();
    let id = name.strip_suffix(".md").filter(|n| lookup::is_task_id(n))?;
    let done = |text: &str| task_file::read(name, text).is_ok_and(|t| t.finished());
    (done(&text(to)) && !done(&text(tip))).then(|| format!("it finishes {id}"))
}
