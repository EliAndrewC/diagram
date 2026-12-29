// A deletion the resolution kept: a file the commit's parent held and both the base (`before`) and the tree lack. Git never merges such
// a modify/delete conflict, so it is resolved by hand; where that was done as the base's deletion, the file is held, since the commit's
// change to it has no file left to stand in.
//
// The base must have held the file to delete it: the merge base of `before` and the commit is asked for it. Otherwise a builder's edit
// to a file that its start held and the landing tree never received would pass though it was dropped. Where there is no merge base,
// nothing is held.
//
// A file the work moved: the commit holds it at a new path, which the base never held, so the deletion is looked for at the path the
// commit moved it from. A split of a crate meets this where another task deletes one of the moved files at its old path. The work's copy
// must then be the merge base's own text with its paths alone changed ([`repathed`]): any other change is the work's own, which no
// deletion of the old file answers for, and is refused.

use std::path::Path;

use super::super::unfinished::git;
use super::text_at;

// Whether `path`, a file of the commit `sha` the resolved tree lacks, is lacking as the base's own deletion kept.
pub fn kept(root: &Path, before: &str, sha: &str, path: &str) -> Result<bool, String> {
    let holds = |rev: &str, path: &str| -> Result<bool, String> {
        let name = format!("{rev}:{path}");
        Ok(git(root, &["rev-parse", "-q", "--verify", &name])?.0 == 0)
    };
    if holds(before, path)? {
        return Ok(false);
    }
    let parent = format!("{sha}^");
    let from = if holds(&parent, path)? {
        path.to_owned()
    } else {
        match moved_from(root, &parent, sha, path)? {
            Some(old) if !holds(before, &old)? => old,
            _ => return Ok(false),
        }
    };
    let (rc, base) = git(root, &["merge-base", before, sha])?;
    let base = base.trim();
    Ok(rc == 0
        && holds(base, &from)?
        && (from == path || repathed(&text_at(root, base, &from)?, &text_at(root, sha, path)?)))
}

// The path the commit moved `path` from, as git reads its renames; none where it added the file, or has no parent. `-l0`: a split of
// a crate moves more files than git's own limit on the pairs it compares.
fn moved_from(root: &Path, parent: &str, sha: &str, path: &str) -> Result<Option<String>, String> {
    let ask = [
        "diff-tree",
        "-r",
        "-z",
        "-M",
        "-l0",
        "--diff-filter=R",
        "--name-status",
        parent,
        sha,
    ];
    let (rc, out) = git(root, &ask)?;
    if rc != 0 {
        return Ok(None);
    }
    // each rename `R<similarity>`, the old path, the new
    let fields: Vec<&str> = out.split('\0').collect();
    Ok(fields
        .chunks_exact(3)
        .find(|r| r[2] == path)
        .map(|r| r[1].to_owned()))
}

// Whether `new` is `old` with its paths alone changed: the same text, spaces and line breaks too, but for words that are a path in
// both ([`same_kind`]). Strict on purpose: a line rewrapped, an import regrouped or a file that is no text is not read as moved
// alone, and its hand-in is refused and answered by hand.
fn repathed(old: &str, new: &str) -> bool {
    let (was, is) = (words(old), words(new));
    !old.contains('\u{FFFD}')
        && was.len() == is.len()
        && was.iter().zip(&is).all(|(a, b)| a == b || same_kind(a, b))
}

// A text cut into its path-like words (letters, digits and `_ : / . -`) and the runs of anything else between them.
fn words(text: &str) -> Vec<&str> {
    let part = |c: char| c.is_alphanumeric() || "_:/.-".contains(c);
    let mut out = Vec::new();
    let mut from = 0;
    let mut last = None;
    for (at, c) in text.char_indices() {
        if last.is_some_and(|was| was != part(c)) {
            out.push(&text[from..at]);
            from = at;
        }
        last = Some(part(c));
    }
    out.push(&text[from..]);
    out
}

// Whether two words are the same kind of path, one re-pathed as the other: a Rust path from this project's crates (`crate`, `self`,
// `super` or an `karo_` crate) to an item of one name, or a file path of one top directory and one extension. `u32::MAX` and
// `u64::MAX` are neither, nor are the paths of two items with different names.
fn same_kind(a: &str, b: &str) -> bool {
    let item = |w: &str| {
        let (root, rest) = w.split_once("::")?;
        let ours = ["crate", "self", "super"].contains(&root) || root.starts_with("karo_");
        ours.then(|| rest.rsplit("::").next().unwrap_or(rest).to_owned())
    };
    let file = |w: &str| {
        let (top, rest) = w.trim_end_matches(['.', ':']).split_once('/')?;
        let name = rest.rsplit('/').next().unwrap_or(rest);
        let ext = name.rsplit_once('.').map(|(_, ext)| ext.to_owned());
        top.starts_with(char::is_alphabetic)
            .then(|| (top.to_owned(), ext))
    };
    (item(a).is_some() && item(a) == item(b)) || (file(a).is_some() && file(a) == file(b))
}

#[cfg(test)]
mod tests;
