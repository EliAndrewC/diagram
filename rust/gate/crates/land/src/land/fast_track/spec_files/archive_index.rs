//! A FEATURE'S ARCHIVE INDEX AND NOTE BY THE ARCHIVE'S OWN MERGE RULE (477 T362): two ticks on two branches - a promotion's tick
//! on `develop`'s tip and one `staging` took meanwhile - each add a part numbered after the parts they see, their files apart
//! (`tasks-done/153-T246-T246.md`, `tasks-done/153-T339-T346.md`), `archive/index.json` and `archive/INDEX.md` in conflict. On
//! 2026-12-10 check-2238 (477 T246) and check-2244 (477 T353) stopped there, `archive/INDEX.md (no rule merges it)`, each ticked by
//! hand with `make tick`.
//!
//! The rule is the one `make land --merge-archive` resolves a stopped merge by (`l7r_shared`'s `archive::merge`, 464 T133), on a
//! tree in place of a working tree: the commit taken in (stage 3) keeps its parts' names, each part `staging` (stage 2) added is
//! renumbered after every part either side holds, its header line with it, the index is the two merged, and the note is written
//! again from the merged index and the merged tree's parts. A conflicted note or part with the index merged clean is written
//! again too, the three sides then read from the merge's own commits (its base, `staging`'s tip, the commit taken in; 477 T462),
//! never the merged index as all three, which folded nothing.
//!
//! THE FOLD AND THE SPLIT ON BLOBS (477 T372), as the resolver does them in a working tree: a task archived on both sides (465 T05)
//! keeps the commit taken in's copy - `staging`'s part removed where the task is all it holds, else its pieces cut from that part -
//! and a part of one name both sides added (465 T06, an add/add conflict on the part itself) keeps the commit taken in's copy at the
//! name, `staging`'s split out to the next number with its twice-archived pieces cut. 477 T362 said and left both; none of the fast
//! track's merges had met either. A conflicted part the merged index does not name, or one a side lacks, is said with its path.

use std::collections::BTreeMap;

use l7r_shared::speckit::archive::{merge, note_with, DIR, INDEX, NOTE};
use serde_json::Value;

use super::super::super::unfinished::git;
use super::{file, written, Conflicted};

/// The feature directory (`specs/<feature>`) of a path in a feature's archive (its index, its note or a part), none for any other
/// path.
pub(super) fn feature_of(path: &str) -> Option<&str> {
    merge::feature_of(path)
}

/// A merge's commits: its base where given (else theirs and ours' merge base), `staging`'s tip and the commit taken in.
pub(super) type Commits<'a> = (Option<&'a str>, &'a str, &'a str);

/// The tree `of` with each of `features`' archive index and note merged by the rule (the module's doc), `paths` the merge's
/// conflicted ones - or the path and why it was left.
pub(super) fn settled(
    tree: &std::path::Path,
    of: &str,
    features: &[&str],
    paths: &[Conflicted],
    commits: Commits,
) -> Result<String, String> {
    let mut of = of.to_owned();
    for d in features {
        of = feature(tree, &of, d, paths, commits)?;
    }
    Ok(of)
}

/// The index `at` as `commit` holds it, `{}` where it holds none (a feature the base had not archived).
fn index_in(tree: &std::path::Path, commit: &str, at: &str) -> Result<String, String> {
    let (_, entry) = git(tree, &["ls-tree", commit, "--", at])?;
    match entry.split_once('\t') {
        Some((info, _)) => blob(tree, info.split(' ').nth(2).unwrap_or_default()),
        None => Ok("{}".to_owned()),
    }
}

/// A blob's text.
fn blob(tree: &std::path::Path, blob: &str) -> Result<String, String> {
    Ok(git(tree, &["cat-file", "blob", blob])?.1)
}

/// One feature directory `d`'s index and note merged into the tree `of`.
fn feature(
    tree: &std::path::Path,
    of: &str,
    d: &str,
    paths: &[Conflicted],
    commits: Commits,
) -> Result<String, String> {
    let at = format!("{d}/{INDEX}");
    let said = |why: &str| format!("{at} ({why})");
    // the index's three stages, or (the note or a part alone in conflict, the index merged clean) the merge's three commits' -
    // never the merged tree's as all three, so a task archived on both sides is still folded (477 T462)
    let texts = match paths.iter().find(|c| c.path == at) {
        Some(c) => {
            let mut texts = Vec::new();
            for b in &c.blobs {
                let b = b.as_deref().ok_or_else(|| said("a side lacks it"))?;
                texts.push(blob(tree, b)?);
            }
            texts
        }
        None => {
            let (base, ours, theirs) = commits;
            // a merge-tree conflicted has a base (it refuses unrelated histories before any path), so git's answer is read as given
            let merge_base =
                || git(tree, &["merge-base", ours, theirs]).map(|(_, b)| b.trim().to_owned());
            let base = base.map_or_else(merge_base, |b| Ok(b.to_owned()))?;
            let mut texts = Vec::new();
            for c in [base.as_str(), ours, theirs] {
                texts.push(index_in(tree, c, &at)?);
            }
            texts
        }
    };
    let mut sides = Vec::new();
    for (n, text) in texts.iter().enumerate() {
        let side: Value = serde_json::from_str(text)
            .map_err(|e| said(&format!("stage {} is not JSON: {e}", n + 1)))?;
        sides.push(side);
    }
    let (index, renamed, folded) = merge::merged(&sides[0], &sides[1], &sides[2]);
    let (mut files, gone) = parts(tree, of, d, paths, [&index, &sides[2]], &renamed, &folded)?;
    let pretty = serde_json::to_string_pretty(&index).unwrap_or_default() + "\n";
    files.push(("100644".to_owned(), at.clone(), pretty));
    let of = written(tree, of, &files, &gone)?;
    let size = |p: &str| -> u64 {
        let blob = format!("{of}:{d}/{DIR}/{p}");
        git(tree, &["cat-file", "-s", &blob]).map_or(0, |(_, s)| s.trim().parse().unwrap_or(0))
    };
    let feature = d.rsplit('/').next().unwrap_or(d);
    let note = note_with(&size, feature, &index);
    written(
        tree,
        &of,
        &[("100644".to_owned(), format!("{d}/{NOTE}"), note)],
        &[],
    )
}

/// [`parts`]' reply: the files to write (`(mode, path, text)`) and the paths to take out.
type Parts = (Vec<(String, String, String)>, Vec<String>);

/// The parts' files to write (`(mode, path, text)`) and to take out of the tree `of` for feature directory `d`: each folded part
/// (465 T05), each renamed one, and each conflicted part of one name (465 T06) - the module's doc. `index` is the merged index,
/// `theirs` the commit taken in's: a name `theirs` holds is one both sides added, where the merged index names `staging`'s own
/// unrenamed parts too.
fn parts(
    tree: &std::path::Path,
    of: &str,
    d: &str,
    paths: &[Conflicted],
    [index, theirs]: [&Value; 2],
    renamed: &BTreeMap<String, String>,
    folded: &[merge::Folded],
) -> Result<Parts, String> {
    let inside = format!("{d}/{DIR}/");
    let conflicted = |path: &str| paths.iter().find(|c| c.path == path);
    let mut files = Vec::new();
    let mut gone = Vec::new();
    // a twice-archived part of the name the commit taken in kept is folded into its copy (the sweep below); one renamed is cut there
    for (part, ids, whole) in folded {
        if merge::listed(theirs, part) || renamed.contains_key(part) {
            continue;
        }
        let path = format!("{inside}{part}");
        if *whole {
            gone.push(path);
        } else {
            let (mode, text) = file(tree, of, &path)?;
            files.push((mode, path, merge::cut_from(part, &text, ids)));
        }
    }
    for (from, to) in renamed {
        let path = format!("{inside}{from}");
        // `staging`'s copy: its own blob where both sides added the name, else the merged tree's
        let (mode, text) = match conflicted(&path) {
            Some(c) => {
                let b = c.blobs[1]
                    .as_deref()
                    .ok_or(format!("{path} (a side lacks it)"))?;
                (c.mode.clone(), blob(tree, b)?)
            }
            None => file(tree, of, &path)?,
        };
        let cut = folded.iter().find(|(f, _, _)| f == from);
        let text = match cut {
            Some((_, ids, _)) => merge::cut_from(from, &text, ids),
            None => text,
        };
        let text = merge::renumbered(&text, from, to).unwrap_or(text);
        files.push((mode, format!("{inside}{to}"), text));
        if !merge::listed(theirs, from) {
            gone.push(path);
        }
    }
    // each conflicted part the merged index names is one both sides hold: the commit taken in's copy kept (465 T06)
    let (at, note) = (format!("{d}/{INDEX}"), format!("{d}/{NOTE}"));
    let others = paths.iter().filter(|c| c.path != at && c.path != note);
    for (c, part) in others.filter_map(|c| Some((c, c.path.strip_prefix(&inside)?))) {
        if !merge::listed(index, part) {
            return Err(format!(
                "{} (a part the merged index does not name)",
                c.path
            ));
        }
        let b = c.blobs[2]
            .as_deref()
            .ok_or(format!("{} (a side lacks it)", c.path))?;
        files.push((c.mode.clone(), c.path.clone(), blob(tree, b)?));
    }
    Ok((files, gone))
}
