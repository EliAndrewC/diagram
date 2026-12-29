// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike
// Two commits merged by the spec files' own rules, where git's text merge would stop or go wrong. A tick archives its feature's plan
// sections; one the other side wrote after the last of them is then a text conflict in that feature's plan.md, though the two changes
// have nothing to do with each other. A task is a file of its own, so no rule here is a `tasks.md`'s: only closed features have one, and
// one that both sides changed is git's own merge or a stop. The rules, the carry's own:
//
// - A `specs/open/features/*/plan.md` is merged by section (`carry/sections.rs`). The commit taken in stands as that rule's clone, the side whose
//   archive markers count, as `pull_archive.rs`'s `by_section` stands main: a section it archived is dropped, the other side's new
//   ones are kept. A section one side archived and the other edited is archived, and the edit is written into its part once the
//   archive's parts are settled (`carry/sections/archived.rs`).
// - A feature's archive index, note and parts go by the archive's own rule (`archive_index.rs`).
// - A feature's `tasks-done.md` and `plan-done.md` go by the done files' own rule (`merge/flat.rs` of `karo_records`), the one the hand-in
//   asks: the commit taken in stands as its incoming side, whose sections come first, and the other side's are added after them.
// - An ident's `refs.json` is no one's words: the first side's copy is taken, and [`super::refs`] writes the list from the merged tree.
//
// The same rules serve [`super::under_staging`] and `promote`'s merge of a snapshot with `develop`'s tip. A filing's lay onto `develop` is
// git's own merge, and waits where that conflicts (`specs_alone.rs`).
//
// Any other conflicted path, a side missing, or a rule's stop leaves the merge undone, said with the path and why. The tick is not made
// again on `staging`'s tip instead: that would run every check of the tick twice, on a tip whose own state can refuse it, and a retry
// of the merge would meet the same conflict.

use std::path::Path;

use karo_records::features::archive::merge::flat;

use super::super::carry::{keyed, plan_file, sections};
use super::super::tree_edit::Edits;
use super::super::unfinished::{git, lines, merge_tree};

// A path's merged text, with what is still to be written into parts: a plan's sections that one side archived and the other edited.
type Ruled = (String, Vec<sections::Carried>);

// One conflicted path's text merged by its file's rule, or why it is left. `blobs` are its three stages: the base, ours and theirs.
// Ours is the tip the commit is laid on: `staging`'s in [`super::under_staging`], the green snapshot
// for a promotion. `sides_at` is the commits ours and theirs, asked which of them archived a plan section.
fn ruled(
    tree: &Path,
    path: &str,
    blobs: [Option<&str>; 3],
    sides_at: (&str, &str),
) -> Result<Ruled, String> {
    let text = |blob: &str| git(tree, &["cat-file", "blob", blob]).map(|(_, text)| text);
    let read = |blob: Option<&str>| blob.map(text).transpose();
    let [was, ours, theirs] = [read(blobs[0])?, read(blobs[1])?, read(blobs[2])?];
    // a plan's base is read against every real merge base and each side's other plan files
    let was = match (&was, &ours, &theirs) {
        (Some(was), Some(o), Some(t)) if plan_file(path) => Some(known::base(
            tree,
            path,
            was,
            [(sides_at.0, o), (sides_at.1, t)],
        )?),
        _ => was,
    };
    // a file of records under keys, where no driver settled it in git's own merge
    if let (Some(was), Some(o), Some(t)) = (&was, &ours, &theirs) {
        if let Some(text) = keyed::merged(path, [was, o, t]) {
            return Ok((text?, Vec::new()));
        }
    }
    // a feature's done files, both sides' sections kept
    if let (Some(record), Some(o), Some(t)) = (flat::record_of(path), &ours, &theirs) {
        return flat::merged(record, was.as_deref(), o, t)
            .map(|(text, _)| (text, Vec::new()))
            .ok_or_else(|| "one side changed a section the other holds too".to_owned());
    }
    // plan.md or a rolled-over part of it
    if !plan_file(path) {
        return Err("no rule merges it".to_owned());
    }
    let (Some(was), Some(ours), Some(theirs)) = (was, ours, theirs) else {
        return Err("a side lacks it".to_owned());
    };
    // the commit taken in stands as the rule's clone
    let texts = [was.as_str(), theirs.as_str(), ours.as_str()];
    sections::archived::of_commits(tree, path, sides_at.1, sides_at.0, texts)
}

// The tree of `ours` (the side laid on, as [`ruled`] says) and `theirs` merged, a conflicted path
// merged by its rule (the file's opening comment): `Ok(Err)` naming the path left and why, or what failed.
//
// # Errors
// A git call that cannot be started.
pub(super) fn merged(
    tree: &Path,
    ours: &str,
    theirs: &str,
) -> Result<Result<String, String>, String> {
    let merge = merge_tree(tree, &[], None, [ours, theirs])?;
    let written = merge.tree;
    if merge.rc == 0 {
        return Ok(Ok(written));
    }
    // a path's stages stand together
    let mut paths: Vec<Conflicted> = Vec::new();
    for (info, path) in merge.stages.lines().filter_map(|l| l.split_once('\t')) {
        let f: Vec<&str> = info.splitn(3, ' ').collect();
        if paths.last().is_none_or(|p| p.path != path) {
            let blobs = [None, None, None];
            paths.push(Conflicted {
                path: path.to_owned(),
                mode: f[0].to_owned(),
                blobs,
            });
        }
        let stage = f
            .get(2)
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(1)
            .clamp(1, 3);
        let at = paths.len() - 1;
        paths[at].blobs[stage - 1] = f.get(1).map(|b| (*b).to_owned());
    }
    Ok(settled(tree, &written, &paths, (ours, theirs)))
}

// `path`'s mode and text in `at`, or why not (a side lacking a path git merged is a modify/delete conflict, met before this).
pub fn file(tree: &Path, at: &str, path: &str) -> Result<(String, String), String> {
    let (_, entry) = git(tree, &["ls-tree", at, "--", path])?;
    let (info, _) = entry
        .split_once('\t')
        .ok_or(format!("{path} (a side lacks it)"))?;
    let f: Vec<&str> = info.split(' ').collect();
    let text = git(tree, &["cat-file", "blob", f[2]])?.1;
    Ok((f[0].to_owned(), text))
}

// The tree `of` with each `(mode, path, text)` of `files` put in and each of `gone` taken out.
pub fn written(
    tree: &Path,
    of: &str,
    files: &[(String, String, String)],
    gone: &[String],
) -> Result<String, String> {
    let mut edits = Edits::default();
    edits.put_texts(tree, files)?;
    for path in gone {
        edits.out(path);
    }
    edits.made(tree, of)
}

// The tree of `of` with each of `paths` put in as `at` has it, its bytes and its mode.
pub(super) fn with_files(
    tree: &Path,
    of: &str,
    at: &str,
    paths: &[String],
) -> Result<String, String> {
    moved(tree, of, at, &[], paths)
}

// The tree `of` with each directory of `homes`, `[from, into]`, taken out at both paths and put in at `into` as `at` has it, and then
// each of `files` as `at` has it. One that `at` does not hold is an error: the tree would be made without it.
pub(super) fn moved(
    tree: &Path,
    of: &str,
    at: &str,
    homes: &[[&str; 2]],
    files: &[String],
) -> Result<String, String> {
    let mut edits = Edits::default();
    edits.out_of(tree, of, &homes.concat())?;
    let wanted: Vec<&str> = homes
        .iter()
        .map(|[_, into]| *into)
        .chain(files.iter().map(String::as_str))
        .collect();
    let put = edits.put_from(tree, at, &wanted)?;
    let stands = |w: &str| {
        let below = |p: &String| {
            p.strip_prefix(w)
                .is_some_and(|r| r.is_empty() || r.starts_with('/'))
        };
        put.iter().any(below)
    };
    if let Some(lacked) = wanted.iter().find(|w| !stands(w)) {
        return Err(format!("{at} holds no {lacked}"));
    }
    edits.made(tree, of)
}

// One conflicted path of a merge-tree: its mode and its stages' blobs.
struct Conflicted {
    path: String,
    mode: String,
    blobs: [Option<String>; 3],
}

// The merge-tree's `written` tree with each of `paths` merged by its rule, written by a scratch index - or the path left and why.
// A feature's archive index or note goes by the archive's rule after the others (`archive_index.rs`).
// `sides_at` is the side laid on and the commit taken in, asked which of them archived a plan section.
fn settled(
    tree: &Path,
    of: &str,
    paths: &[Conflicted],
    sides_at: (&str, &str),
) -> Result<String, String> {
    let (mut files, mut gone) = (Vec::new(), Vec::new());
    let mut features: Vec<&str> = Vec::new();
    let mut archived = Vec::new();
    for Conflicted { path, mode, blobs } in paths {
        if let Some(d) = archive_index::feature_of(path) {
            if !features.contains(&d) {
                features.push(d);
            }
            continue;
        }
        if super::refs::regenerated(path) {
            match file(tree, sides_at.0, path) {
                Ok((mode, text)) => files.push((mode, path.clone(), text)),
                Err(_) => gone.push(path.clone()),
            }
            continue;
        }
        let blobs = [0, 1, 2].map(|i| blobs[i].as_deref());
        let (text, carried) =
            ruled(tree, path, blobs, sides_at).map_err(|why| format!("{path} ({why})"))?;
        files.push((mode.clone(), path.clone(), text));
        archived.push((path, carried));
    }
    let of = written(tree, of, &files, &gone)?;
    let of = archive_index::settled(tree, &of, &features, paths, sides_at)?;
    // a section one side archived: the other's words into its part, now the parts are settled
    let mut parts = Vec::new();
    for (path, carried) in archived {
        parts.extend(
            sections::archived::in_tree(tree, &of, path, &carried)
                .map_err(|why| format!("{path} ({why})"))?,
        );
    }
    if parts.is_empty() {
        return Ok(of);
    }
    written(tree, &of, &parts, &[])
}

mod archive_index;
mod known;
