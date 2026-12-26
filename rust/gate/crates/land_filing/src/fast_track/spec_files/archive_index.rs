// A feature's archive index and note merged by the archive's own rule. Two ticks on two branches - a promotion's on `develop`'s tip and
// one `staging` took meanwhile - each add a part numbered after the parts they see. The part files are apart
// (`tasks-done/153-T246-T246.md`, `tasks-done/153-T339-T346.md`), but `archive/index.json` and `archive/INDEX.md` conflict, and
// without a rule for them the promotion would stop.
//
// The rule is the one by which `make land --merge-archive` resolves a stopped merge (`l7r_records`'s `archive::merge`), here on a tree
// in place of a working tree. The commit taken in (stage 3) keeps its parts' names. Where both sides added parts to a record, each part
// `staging` (stage 2) added is renumbered after every part either side holds, its header line with it. The index is the two merged, and
// the note is written again from the merged index and the merged tree's parts, also where the note alone conflicts.
//
// Two cases go further, as they do in that resolver:
// - A task archived on both sides keeps the copy of the commit taken in. `staging`'s part is removed where it holds no other task;
//   else the task's pieces are cut from it.
// - A part of one name that both sides added, a conflict on the part itself, keeps the copy of the commit taken in at that name.
//   `staging`'s goes to the next number, with its twice-archived pieces cut.
//
// A part of the base that both sides renumbered is a conflict on three paths. The old one, which neither side holds, is taken out, and
// `staging`'s copy folds into that of the commit taken in. A part's text is read from its side's commit and never from the merge's
// stages, since git writes one text into both new names' stages, the two headers between conflict markers.
//
// Any other conflicted part that the merged index does not name, or one a side lacks, is said with its path.

use std::collections::BTreeMap;

use l7r_records::features::archive::{merge, note_with, DIR, INDEX, NOTE};
use serde_json::Value;

use super::super::super::unfinished::git;
use super::{file, written, Conflicted};

// The feature directory (`specs/open/features/<feature>`) of a path in a feature's archive (its index, its note or a part), none for any other
// path.
pub(super) fn feature_of(path: &str) -> Option<&str> {
    merge::feature_of(path)
}

// The tree `of` with each of `features`' archive index and note merged by the rule (the file's opening comment), `paths` the merge's
// conflicted ones and `sides_at` the commits ours and theirs - or the path and why it was left.
pub fn settled(
    tree: &std::path::Path,
    of: &str,
    features: &[&str],
    paths: &[Conflicted],
    sides_at: (&str, &str),
) -> Result<String, String> {
    let mut of = of.to_owned();
    for d in features {
        of = feature(tree, &of, d, paths, sides_at)?;
    }
    Ok(of)
}

fn blob(tree: &std::path::Path, blob: &str) -> Result<String, String> {
    Ok(git(tree, &["cat-file", "blob", blob])?.1)
}

// One feature directory `d`'s index and note merged into the tree `of`.
fn feature(
    tree: &std::path::Path,
    of: &str,
    d: &str,
    paths: &[Conflicted],
    sides_at: (&str, &str),
) -> Result<String, String> {
    let at = format!("{d}/{INDEX}");
    let said = |why: &str| format!("{at} ({why})");
    // the index's three stages, or (the note or a part alone in conflict) the merged tree's index as all three
    let texts = match paths.iter().find(|c| c.path == at) {
        Some(c) => {
            let mut texts = Vec::new();
            for b in &c.blobs {
                let b = b.as_deref().ok_or_else(|| said("a side lacks it"))?;
                texts.push(blob(tree, b)?);
            }
            texts
        }
        None => vec![file(tree, of, &at)?.1; 3],
    };
    let mut sides = Vec::new();
    for (n, text) in texts.iter().enumerate() {
        let side: Value = serde_json::from_str(text)
            .map_err(|e| said(&format!("stage {} is not JSON: {e}", n + 1)))?;
        sides.push(side);
    }
    let (index, renamed, folded) = merge::merged(&sides[0], &sides[1], &sides[2]);
    let (mut files, gone) = parts(
        tree,
        (of, sides_at),
        d,
        paths,
        [&index, &sides[2]],
        &renamed,
        &folded,
    )?;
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

// [`parts`]' reply: the files to write (`(mode, path, text)`) and the paths to take out.
type Parts = (Vec<(String, String, String)>, Vec<String>);

// The parts' files to write (`(mode, path, text)`) and to take out of the tree `of` for feature directory `d`: each folded part, each
// renamed one, and each conflicted part of one name (the file's opening comment). `index` is the merged index, `theirs` that of the
// commit taken in. Whether both sides added a name is asked of `theirs`, since the merged index also names `staging`'s own parts that
// were not renamed.
// `ours` and `incoming` are the commits of `staging` and of the commit taken in.
fn parts(
    tree: &std::path::Path,
    (of, (ours, incoming)): (&str, (&str, &str)),
    d: &str,
    paths: &[Conflicted],
    [index, theirs]: [&Value; 2],
    renamed: &BTreeMap<String, String>,
    folded: &[merge::Folded],
) -> Result<Parts, String> {
    let inside = format!("{d}/{DIR}/");
    let conflicted = |path: &str| paths.iter().any(|c| c.path == path);
    // `staging`'s copy of a part: its commit's own where the part is in conflict, else the merged tree's
    let own = |path: &str| file(tree, if conflicted(path) { ours } else { of }, path);
    let mut files = Vec::new();
    let mut gone = Vec::new();
    // Where the commit taken in has a part of the same name, that copy stands and is not cut; a renamed part is cut in the next loop.
    for (part, ids, whole) in folded {
        if merge::listed(theirs, part) || renamed.contains_key(part) {
            continue;
        }
        let path = format!("{inside}{part}");
        if *whole {
            gone.push(path);
        } else {
            let (mode, text) = own(&path)?;
            files.push((mode, path, merge::cut_from(part, &text, ids)));
        }
    }
    for (from, to) in renamed {
        let path = format!("{inside}{from}");
        let (mode, text) = own(&path)?;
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
    // each conflicted part the merged index names is one both sides hold: the copy of the commit taken in is kept. One neither side
    // holds is taken out, and one folded or renamed above is settled
    let (at, note) = (format!("{d}/{INDEX}"), format!("{d}/{NOTE}"));
    let others = paths.iter().filter(|c| c.path != at && c.path != note);
    for (c, part) in others.filter_map(|c| Some((c, c.path.strip_prefix(&inside)?))) {
        if !merge::listed(index, part) {
            if gone.contains(&c.path) {
                continue;
            }
            if c.blobs[1].is_none() && c.blobs[2].is_none() {
                gone.push(c.path.clone());
                continue;
            }
            return Err(format!(
                "{} (a part the merged index does not name)",
                c.path
            ));
        }
        let (mode, text) = file(tree, incoming, &c.path)?;
        files.push((mode, c.path.clone(), text));
    }
    Ok((files, gone))
}
