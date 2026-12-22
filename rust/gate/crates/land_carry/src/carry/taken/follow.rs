// A file a pick adds follows its directory. The lane picks a merge onto a chain that may lack an earlier change, one held out of
// the batch. Where that earlier change moved a whole directory, git takes the picked merge's edits back to the files' old places by
// their renames, but a file the merge adds in a subdirectory of its own is covered by no rename and is laid at the new path. If that
// path is in a crate the held-out change created, the crate stands there with no `Cargo.toml`, cargo cannot load the workspace, and
// every check of the batch fails with a red that names none of its changes.
//
// So after [`super::pick_copy`]'s `cherry-pick -n -m 1`, each added file whose directory the pick's base (its first parent) holds
// and HEAD does not is moved to where the rest of that directory went: the one directory that the renames from the base to HEAD
// give for the files under it, the path below it kept. Where they give none or several, or a file already stands at the new path,
// the file is left where git laid it.

use std::collections::BTreeSet;
use std::path::Path;

use super::super::super::unfinished::git;

// Moves the files that the pick of `sha` added in `root` to follow their directory, and returns one line for each file moved.
//
// # Errors
//
// git that cannot be run, a directory that cannot be made, or a move that git refuses.
pub(super) fn follow(root: &Path, sha: &str) -> Result<Vec<String>, String> {
    let base = format!("{sha}^1");
    if git(root, &["rev-parse", "--verify", "-q", &base])?.0 != 0 {
        return Ok(Vec::new());
    }
    let added = git(
        root,
        &["diff", "--cached", "--name-only", "--diff-filter=A", "HEAD"],
    )?
    .1;
    let mut stranded = Vec::new();
    for p in added.lines().filter(|p| !p.is_empty()) {
        if let Some(dir) = left_dir(root, &base, p)? {
            stranded.push((p.to_owned(), dir));
        }
    }
    if stranded.is_empty() {
        return Ok(Vec::new());
    }
    let renames = renamed(root, &base)?;
    let mut said = Vec::new();
    for (p, dir) in stranded {
        let Some(to) = went(&dir, &renames) else {
            continue;
        };
        let new = format!("{to}{}", &p[dir.len()..]);
        if has(root, "HEAD", &new)? || root.join(&new).exists() {
            continue;
        }
        let at = root.join(&new);
        std::fs::create_dir_all(at.parent().unwrap_or(root)).map_err(|e| format!("{new}: {e}"))?;
        let (rc, out) = git(root, &["mv", &p, &new])?;
        (rc == 0)
            .then_some(())
            .ok_or_else(|| format!("git mv: {}", out.trim()))?;
        said.push(format!("moved: {p} -> {new} (499 T27)"));
    }
    Ok(said)
}

// Whether `rev` holds `path` (a file or a directory).
fn has(root: &Path, rev: &str, path: &str) -> Result<bool, String> {
    Ok(git(root, &["cat-file", "-e", &format!("{rev}:{path}")])?.0 == 0)
}

// The directory of `p`, or the nearest above it, that `base` holds and HEAD does not. None where HEAD holds the first one that
// either of them holds: a directory new to both is the pick's own.
fn left_dir(root: &Path, base: &str, p: &str) -> Result<Option<String>, String> {
    let mut dir = p;
    while let Some((up, _)) = dir.rsplit_once('/') {
        dir = up;
        if has(root, "HEAD", dir)? {
            return Ok(None);
        }
        if has(root, base, dir)? {
            return Ok(Some(dir.to_owned()));
        }
    }
    Ok(None)
}

// Every rename from `base` to HEAD, as `(from, to)`. `-l0` lifts git's limit on how many it looks for, since splitting a crate moves
// hundreds of files.
fn renamed(root: &Path, base: &str) -> Result<Vec<(String, String)>, String> {
    let args = [
        "diff",
        "-M",
        "-l0",
        "--diff-filter=R",
        "--name-status",
        base,
        "HEAD",
    ];
    let out = git(root, &args)?.1;
    Ok(out
        .lines()
        .filter_map(|x| {
            let mut f = x.split('\t').skip(1);
            Some((f.next()?.to_owned(), f.next()?.to_owned()))
        })
        .collect())
}

// The one directory that the files under `dir` were renamed into with their paths below it kept; none where they went to several, or
// none was.
fn went(dir: &str, renames: &[(String, String)]) -> Option<String> {
    let under = format!("{dir}/");
    let to: BTreeSet<&str> = renames
        .iter()
        .filter_map(|(from, to)| {
            let below = from.strip_prefix(&under)?;
            to.strip_suffix(below)?.strip_suffix('/')
        })
        .collect();
    let mut one = to.into_iter();
    match (one.next(), one.next()) {
        (Some(t), None) if t != dir => Some(t.to_owned()),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
