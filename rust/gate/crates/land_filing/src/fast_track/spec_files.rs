// Two commits merged by the spec files' own rules, where git's text merge would stop or go wrong. A tick archives its tasks' boxes and
// plan sections; a task the other side filed after the last of them is then a text conflict in that feature's tasks.md and plan.md,
// though the two changes have nothing to do with each other. The rules, the carry's own:
//
// - A `specs/*/tasks.md` is merged by the union of its blocks, each a list line with the lines under it (`carry`'s `tasks_union`), the
//   first side's before the other's: the box one side archived is gone, the other's new box kept. A box one side rolled over into a
//   part is no removal, and the other side's edit of it is laid in that part (`carry/rolled.rs`).
// - A `specs/*/plan.md` is merged by section (`carry/sections.rs`). The commit taken in stands as that rule's clone, the side whose
//   archive markers count, as `pull_archive.rs`'s `by_section` stands main: a section it archived is dropped, the other side's new
//   ones are kept. A section one side archived and the other edited is archived, and the edit is written into its part once the
//   archive's parts are settled (`carry/sections/archived.rs`).
// - A `specs/*/tasks.md` that git merged without a conflict, its text neither side's, can hold a task block twice that both sides hold
//   once. No conflict means that the union never ran on it, so such a block is laid once afterward (`carry/once.rs`).
// - Outside a filing's lay, a queue.txt, request.md or tasks.md that one side only added to is tried first by putting the additions into
//   the other side's text (`additions.rs`).
// - A feature's archive index, note and parts go by the archive's own rule (`archive_index.rs`).
// - A box that the merge lays in tasks.md beside the same task in the merged archive is left out, last (`archived_box.rs`).
// - An ident's `refs.json` is no one's words: the first side's copy is taken, and [`super::refs`] writes the list from the merged tree.
//
// The same rules serve [`super::under_staging`], a filing's lay onto `develop` and `promote`'s merge of a snapshot with `develop`'s tip.
// For a filing's lay the base is given, `staging`'s tip before the filing. `develop`'s side then reads as the hand-ins' change taken
// back, so a rule lays the filing's lines alone, and a hand-in's lines, its archived box and its plan section all stay off `develop`.
//
// Any other conflicted path, a side missing, or a rule's stop leaves the merge undone, said with the path and why. The tick is not made
// again on `staging`'s tip instead: that would run every check of the tick twice, on a tip whose own state can refuse it, and a retry
// of the merge would meet the same conflict.

use std::path::Path;
use std::process::Command;

use super::super::carry::{once, plan_file, rolled, sections, tasks_md, tasks_union};
use super::super::unfinished::{git, lines};
use super::additions;

// `git -C tree args` against the scratch index `index`: its stdout, or why not.
fn indexed(tree: &Path, index: &Path, args: &[&str]) -> Result<String, String> {
    let out = l7r_base::spawn::output(
        Command::new("git")
            .arg("-C")
            .arg(tree)
            .env("GIT_INDEX_FILE", index)
            .args(args),
    )
    .map_err(super::super::io)?;
    let said = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    out.status.success().then_some(said).ok_or_else(|| {
        format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )
    })
}

// A path's merged text, with what is still to be written into parts: a plan's sections that one side archived and the other edited, and
// a tasks.md's box edits owed to the part the other side rolled the box into.
type Ruled = (String, Vec<sections::Carried>, Vec<rolled::Moved>);

// One conflicted path's text merged by its file's rule, or why it is left. `blobs` are its three stages: the base, ours and theirs.
// Ours is the tip the commit is laid on: `staging`'s in [`super::under_staging`], `develop`'s for a filing's lay (`lay`), the green
// snapshot for a promotion. `sides_at` is the commits ours and theirs, asked which of them archived a plan section or rolled a box over.
fn ruled(
    tree: &Path,
    path: &str,
    blobs: [Option<&str>; 3],
    sides_at: (&str, &str),
    lay: bool,
) -> Result<Ruled, String> {
    let text = |blob: &str| git(tree, &["cat-file", "blob", blob]).map(|(_, text)| text);
    let read = |blob: Option<&str>| blob.map(text).transpose();
    let [was, ours, theirs] = [read(blobs[0])?, read(blobs[1])?, read(blobs[2])?];
    // a plan's base is read against every real merge base and each side's other plan files, but not for a filing's lay
    let was = match (&was, &ours, &theirs) {
        (Some(was), Some(o), Some(t)) if !lay && plan_file(path) => Some(known::base(
            tree,
            path,
            was,
            [(sides_at.0, o), (sides_at.1, t)],
        )?),
        _ => was,
    };
    // what one side only added is put into the other's; a filing's lay asks `additions.rs` itself
    if let (Some(o), Some(t), false) = (&ours, &theirs, lay) {
        let base = was.as_deref().unwrap_or_default();
        if let Some(text) = additions::both(path, [base, o, t]) {
            return Ok((text, Vec::new(), Vec::new()));
        }
    }
    // tasks.md or a rolled-over part of it
    let tasks = tasks_md(path);
    // plan.md or a rolled-over part of it
    if !tasks && !plan_file(path) {
        return Err("no rule merges it".to_owned());
    }
    let (Some(was), Some(ours), Some(theirs)) = (was, ours, theirs) else {
        return Err("a side lacks it".to_owned());
    };
    if tasks {
        // a box one side rolled over into a part is no removal: the other side's edit goes to the part
        let parts = rolled_parts::joined(tree, sides_at, path)?;
        let (sides, moved) = rolled::unrolled([&was, &ours, &theirs], [&parts[0], &parts[1]]);
        let text = union(tree, path, sides_at, lay, [&sides[0], &sides[1], &sides[2]])?;
        Ok((text, Vec::new(), moved))
    } else {
        // the commit taken in stands as the rule's clone
        let texts = [was.as_str(), theirs.as_str(), ours.as_str()];
        let (text, carried) =
            sections::archived::of_commits(tree, path, sides_at.1, sides_at.0, texts)?;
        Ok((text, carried, Vec::new()))
    }
}

// A tasks.md's union (`carry`'s `tasks_union`), asked of each real merge base where the two commits have more than one and this is no
// filing's lay. git's own base is then a merge of those bases that holds their conflict as lines, markers included, which the union
// would read as added lines. A real base on which the union refuses is passed over, since another can show the same block as one side's
// change alone. Where all the unions that resolve agree, that one is taken; else git's base is asked. A plan's sections are read against
// the real bases too, by another rule (`carry/sections/known.rs`).
fn union(
    tree: &Path,
    path: &str,
    sides_at: (&str, &str),
    lay: bool,
    [was, ours, theirs]: [&str; 3],
) -> Result<String, String> {
    let bases = if lay {
        Vec::new()
    } else {
        known::real_bases(tree, path, [sides_at.0, sides_at.1])?
    };
    // a base that refuses gives no answer: it lacks what another shows one side alone changed
    let mut answers = bases
        .iter()
        .filter_map(|b| tasks_union(tree, b, ours, theirs).ok());
    match answers.next() {
        Some(first) if answers.all(|a| a == first) => Ok(first),
        _ => tasks_union(tree, was, ours, theirs),
    }
}

// The tree of `ours` (the side laid on, as [`ruled`] says) and `theirs` merged (`base` their merge base where given), a conflicted path
// merged by its rule (the file's opening comment): `Ok(Err)` naming the path left and why, or what failed.
//
// # Errors
// A git call that cannot be started.
pub(super) fn merged(
    tree: &Path,
    base: Option<&str>,
    ours: &str,
    theirs: &str,
) -> Result<Result<String, String>, String> {
    let based = base.map(|b| format!("--merge-base={b}"));
    let mut args = vec!["merge-tree", "--write-tree"];
    args.extend(based.as_deref());
    args.extend([ours, theirs]);
    let (rc, out) = git(tree, &args)?;
    let mut lines = out.lines();
    let written = lines.next().unwrap_or_default().trim().to_owned();
    if rc == 0 {
        // a box one side rolled into a part and the other edited: git's text merge lays the edit under another box
        return Ok(rolled_parts::clean(tree, base, [ours, theirs], &written)
            .and_then(|of| laid_once(tree, [ours, theirs], &of))
            .and_then(|of| archived_box::once_filed(tree, [ours, theirs], &of)));
    }
    // the conflicted file info, up to the blank line before the messages: `<mode> <blob> <stage>\t<path>`, a path's stages together
    let mut paths: Vec<Conflicted> = Vec::new();
    for (info, path) in lines.map_while(|l| l.split_once('\t')) {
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
    Ok(
        settled(tree, &written, &paths, (ours, theirs), base.is_some())
            .and_then(|of| laid_once(tree, [ours, theirs], &of))
            .and_then(|of| archived_box::once_filed(tree, [ours, theirs], &of)),
    )
}

// The `specs/*/tasks.md` paths whose text in the tree `of` is neither of `sides`' - the ones git merged.
fn both_changed(tree: &Path, sides: [&str; 2], of: &str) -> Result<Vec<String>, String> {
    let mut each = Vec::new();
    for side in sides {
        let (_, out) = git(tree, &["diff", "--no-renames", "--name-only", side, of])?;
        each.push(lines(&out));
    }
    let [a, b] = [&each[0], &each[1]];
    Ok(a.iter()
        .filter(|p| tasks_md(p) && b.contains(p))
        .cloned()
        .collect())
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

// The tree `of` with each task block laid once that git's merge of `sides` laid twice in a `specs/*/tasks.md` and neither side holds
// twice (the file's opening comment) - or the path and why its two copies were left.
fn laid_once(tree: &Path, sides: [&str; 2], of: &str) -> Result<String, String> {
    let mut fixed = Vec::new();
    for path in both_changed(tree, sides, of)? {
        let (mode, merged) = file(tree, of, &path)?;
        // a part one side lacks, changed by a box's edit laid in it: git laid nothing in it twice
        let (Ok((_, a)), Ok((_, b))) = (file(tree, sides[0], &path), file(tree, sides[1], &path))
        else {
            continue;
        };
        let text = once::laid(&merged, [&a, &b]).map_err(|why| format!("{path} ({why})"))?;
        if text != merged {
            fixed.push((mode, path, text));
        }
    }
    if fixed.is_empty() {
        return Ok(of.to_owned());
    }
    written(tree, of, &fixed, &[])
}

// The tree `of` with each `(mode, path, text)` of `files` put in and each of `gone` taken out, written by a scratch index.
pub fn written(
    tree: &Path,
    of: &str,
    files: &[(String, String, String)],
    gone: &[String],
) -> Result<String, String> {
    let dir = l7r_base::tempdir::TempDir::new("l7r-land-under-staging");
    let index = dir.path().join("index");
    indexed(tree, &index, &["read-tree", of])?;
    for (mode, path, text) in files {
        let file = dir.path().join("blob");
        std::fs::write(&file, text).map_err(super::super::io)?;
        let blob = indexed(
            tree,
            &index,
            &["hash-object", "-w", &file.to_string_lossy()],
        )?;
        let info = format!("{mode},{blob},{path}");
        indexed(
            tree,
            &index,
            &["update-index", "--add", "--cacheinfo", &info],
        )?;
    }
    for path in gone {
        indexed(
            tree,
            &index,
            &["update-index", "--force-remove", "--", path],
        )?;
    }
    indexed(tree, &index, &["write-tree"])
}

// The tree of `of` with each of `paths` as `at` has it, absent where `at` has none.
pub(super) fn as_at(tree: &Path, of: &str, at: &str, paths: &[String]) -> Result<String, String> {
    let (mut files, mut gone) = (Vec::new(), Vec::new());
    for path in paths {
        match file(tree, at, path) {
            Ok((mode, text)) => files.push((mode, path.clone(), text)),
            Err(_) => gone.push(path.clone()),
        }
    }
    written(tree, of, &files, &gone)
}

// One conflicted path of a merge-tree: its mode and its stages' blobs.
struct Conflicted {
    path: String,
    mode: String,
    blobs: [Option<String>; 3],
}

// The merge-tree's `written` tree with each of `paths` merged by its rule, written by a scratch index - or the path left and why.
// A feature's archive index or note goes by the archive's rule after the others (`archive_index.rs`).
// `sides_at` is the side laid on and the commit taken in, asked which of them archived a plan section; `lay` whether this is a filing's
// lay, its base given.
fn settled(
    tree: &Path,
    of: &str,
    paths: &[Conflicted],
    sides_at: (&str, &str),
    lay: bool,
) -> Result<String, String> {
    let (mut files, mut gone) = (Vec::new(), Vec::new());
    let mut features: Vec<&str> = Vec::new();
    let mut archived = Vec::new();
    let mut moved = Vec::new();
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
        let (text, carried, boxes) =
            ruled(tree, path, blobs, sides_at, lay).map_err(|why| format!("{path} ({why})"))?;
        files.push((mode.clone(), path.clone(), text));
        archived.push((path, carried));
        moved.extend(boxes.into_iter().map(|m| (path.clone(), m)));
    }
    let of = written(tree, of, &files, &gone)?;
    let of = archive_index::settled(tree, &of, &features, paths)?;
    // a box's edit into the part the other side rolled it into
    let into = rolled_parts::carried(tree, &of, &moved)?;
    let of = if into.is_empty() {
        of
    } else {
        written(tree, &of, &into, &[])?
    };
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
mod archived_box;
mod known;
mod rolled_parts;
