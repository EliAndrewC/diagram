// Whether a filing only adds files, so that it goes onto `develop` at once (498 FR-014), and which. Each path it changes must be new, and
// either the file of a new open task or in the directory of a feature that neither `develop` nor `staging` held before it. Nothing such a
// filing holds stands in a file another writer changes, so it meets no conflict, now or at the promotion after it.
//
// A filing of new files waits all the same where the files would be wrong on `develop`:
// - a task's feature stands elsewhere on `develop` or not at all, its own filing or its reopening being on `staging` alone: the task would
//   make a second directory of it;
// - a new feature's directory, where the layouts of `specs/` differ, the move of it being on `staging` alone: no one path is right on both.
//   A standalone task's path is one in both layouts;
// - `develop` holds a file of that path;
// - the task is finished: a ticked task is judged by its review record, which may be on `staging` alone.

use std::path::Path;

use l7r_records::features::lookup::{self, At, Feature, Folder, Unit, Which};
use l7r_records::features::{archive::tasks_parts, task_file};

use super::super::branches::STAGING;
use super::{must, refs::regenerated, spec_files};

// The files that the filing `tip`..`to` adds, for `develop` at `d` to take, the idents' `refs.json` aside: `Ok(Err)` says why it waits.
//
// # Errors
// A git call that fails, or a revision that cannot be read.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.new_files_laid_at_once
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break
pub(super) fn alone(
    tree: &Path,
    [tip, d, to]: [&str; 3],
) -> Result<Result<Vec<String>, String>, String> {
    let said = must(tree, &["diff", "--no-renames", "--name-status", tip, to])?;
    let changed: Vec<(&str, &str)> = said
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(_, path)| !regenerated(path))
        .collect();
    if let Some((how, path)) = changed.iter().find(|(how, _)| *how != "A") {
        let does = if *how == "D" { "takes away" } else { "changes" };
        return Ok(Err(format!(
            "it {does} {path}, which stands, and only new files go there at once"
        )));
    }
    if changed.is_empty() {
        return Ok(Ok(Vec::new()));
    }
    let held = |rev| lookup::features(At::Rev(tree, rev), Which::All);
    let homes = [held(tip)?, held(d)?];
    let mut files = Vec::new();
    for (_, path) in changed {
        let waits =
            kept_off([&homes[0], &homes[1]], path).or_else(|| stands_or_done(tree, [d, to], path));
        if let Some(why) = waits {
            return Ok(Err(why));
        }
        files.push(path.to_owned());
    }
    Ok(Ok(files))
}

// Why the new file `path` is none `develop` takes at once, by its place alone; `homes` are the features of `staging`'s tip and of
// `develop`'s.
fn kept_off([staging, develop]: [&[Feature]; 2], path: &str) -> Option<String> {
    let Some(read) = lookup::read(path) else {
        return Some(format!(
            "it adds {path}, no file of a new task or a new feature"
        ));
    };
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
    if !is_task(name, read.file) {
        return Some(format!(
            "it adds {path} to feature {name}, which stands, and it is no new task's file"
        ));
    }
    (!develop.iter().any(|f| f.path == read.home))
        .then(|| format!("develop holds no {} for {path}", read.home))
}

// Whether `file` of the feature `name` is the file of an open task of it, `tasks/F498.T06.md`.
fn is_task(name: &str, file: &str) -> bool {
    file.strip_prefix(tasks_parts::DIR)
        .and_then(|r| r.strip_prefix('/')?.strip_suffix(".md"))
        .and_then(lookup::task_file)
        .is_some_and(|(feature, _)| lookup::same_number(feature, name))
}

// Why the new file `path` of the filing `to` waits for what `develop` at `d` holds or for the text it has.
fn stands_or_done(tree: &Path, [d, to]: [&str; 2], path: &str) -> Option<String> {
    if spec_files::file(tree, d, path).is_ok() {
        return Some(format!("develop holds {path} already"));
    }
    let name = path.rsplit('/').next().unwrap_or_default();
    let id = name.strip_suffix(".md").filter(|n| lookup::is_task_id(n))?;
    let (_, text) = spec_files::file(tree, to, path).ok()?;
    let done = task_file::read(name, &text).is_ok_and(|t| t.finished());
    done.then(|| format!("it adds {id} finished already"))
}
