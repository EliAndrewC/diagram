// A FILE A PICK ADDS FOLLOWS ITS DIRECTORY (499 T27): after [`super::pick_copy`]'s `cherry-pick -n -m 1`, each file the pick added
// whose directory HEAD lacks but the pick's base (its first parent) holds - its siblings moved off since, a held-out change's renames
// taken back - is moved to where those siblings went: the one directory every rename of a file under it from the base to HEAD names,
// its path below kept. A directory renamed to no one place, or a file already standing at the new path, is left as git laid it.
//
// WHY: lane-628 (2026-12-20) held out 497 T92 (e669a92ae9, `land` split into six crates) and picked the merge 6fe654eb50 onto the
// chain without it. Git followed the edit to `land_filing/src/fast_track/spec_files/rolled_parts.rs` back to `land/src/land/...` by
// the file's rename, but the merge's NEW `rolled_parts/tests.rs` sits in a directory the base never held, so no directory rename
// covered it: it was laid at `rust/gate/crates/land_filing/...`, a crate directory with no `Cargo.toml`, and every full run of the
// batch failed cargo's workspace load. Its red named no unit, so the batch was halved, and the half's prefix (staging 0c350f4286,
// T78's and T79's stubs laid twice there by fa63228f1e) was refused at the first pass, which stopped the runner (attempts 3 to 11).

use std::collections::BTreeSet;
use std::path::Path;

use super::super::super::unfinished::git;

// The files the pick of `sha` added in `root` that were moved to follow their directory, each `moved: <from> -> <to> (499 T27)`.
//
// # Errors
//
// git that cannot be run, or a directory that cannot be made.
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
        if let Some(parent) = Path::new(&new).parent() {
            std::fs::create_dir_all(root.join(parent)).map_err(|e| format!("{new}: {e}"))?;
        }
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

// The directory of `p`, or the nearest above it, that `base` holds and HEAD does not; none where HEAD holds the first that either
// holds (a directory new to both is the pick's own).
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

// Every rename from `base` to HEAD, `(from, to)`, read with no limit (a split moves hundreds of files).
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

// The one directory the files under `dir` were renamed into, their paths below it kept; none where they went to none or several.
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
