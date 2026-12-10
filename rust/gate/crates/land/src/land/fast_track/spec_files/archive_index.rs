//! A FEATURE'S ARCHIVE INDEX AND NOTE BY THE ARCHIVE'S OWN MERGE RULE (477 T362): two ticks on two branches - a promotion's tick
//! on `develop`'s tip and one `staging` took meanwhile - each add a part numbered after the parts they see, their files apart
//! (`tasks-done/153-T246-T246.md`, `tasks-done/153-T339-T346.md`), `archive/index.json` and `archive/INDEX.md` in conflict. On
//! 2026-12-10 check-2238 (477 T246) and check-2244 (477 T353) stopped there, `archive/INDEX.md (no rule merges it)`, each ticked by
//! hand with `make tick`.
//!
//! The rule is the one `make land --merge-archive` resolves a stopped merge by (`l7r_shared`'s `archive::merge`, 464 T133), on a
//! tree in place of a working tree: the commit taken in (stage 3) keeps its parts' names, each part `staging` (stage 2) added is
//! renumbered after every part either side holds, its header line with it, the index is the two merged, and the note is written
//! again from the merged index and the merged tree's parts. A conflicted note with the index merged clean is written again too.
//! A task archived on both sides (the resolver's fold, 465 T05) is said and left: none of the fast track's merges met one, and
//! folding it cuts a part's text. A part of one name both sides added (465 T06) is a conflict on the part, which no rule takes.

use l7r_shared::speckit::archive::{merge, note_with, DIR, INDEX, NOTE};
use serde_json::Value;

use super::super::super::unfinished::git;
use super::{file, written, Conflicted};

/// The feature directory (`specs/<feature>`) of a feature's archive index or note, none for any other path.
pub(super) fn feature_of(path: &str) -> Option<&str> {
    let d = path
        .strip_suffix(&format!("/{INDEX}"))
        .or_else(|| path.strip_suffix(&format!("/{NOTE}")))?;
    d.strip_prefix("specs/")
        .filter(|f| !f.contains('/'))
        .map(|_| d)
}

/// The tree `of` with each of `features`' archive index and note merged by the rule (the module's doc), `paths` the merge's
/// conflicted ones - or the index's path and why it was left.
pub(super) fn settled(
    tree: &std::path::Path,
    of: &str,
    features: &[&str],
    paths: &[Conflicted],
) -> Result<String, String> {
    let mut of = of.to_owned();
    for d in features {
        of = feature(tree, &of, d, paths)?;
    }
    Ok(of)
}

/// One feature directory `d`'s index and note merged into the tree `of`.
fn feature(
    tree: &std::path::Path,
    of: &str,
    d: &str,
    paths: &[Conflicted],
) -> Result<String, String> {
    let at = format!("{d}/{INDEX}");
    let said = |why: &str| format!("{at} ({why})");
    // the index's three stages, or (the note alone in conflict) the merged tree's index as all three
    let texts = match paths.iter().find(|c| c.path == at) {
        Some(c) => {
            let mut texts = Vec::new();
            for blob in &c.blobs {
                let blob = blob.as_deref().ok_or_else(|| said("a side lacks it"))?;
                texts.push(git(tree, &["cat-file", "blob", blob])?.1);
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
    if !folded.is_empty() {
        let ids: Vec<String> = folded.into_iter().flat_map(|(_, ids, _)| ids).collect();
        return Err(said(&format!(
            "a task archived on both sides: {}",
            ids.join(", ")
        )));
    }
    let mut files = Vec::new();
    let mut gone = Vec::new();
    for (from, to) in &renamed {
        let path = format!("{d}/{DIR}/{from}");
        let (mode, text) = file(tree, of, &path)?;
        let text = merge::renumbered(&text, from, to).unwrap_or(text);
        files.push((mode, format!("{d}/{DIR}/{to}"), text));
        gone.push(path);
    }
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
