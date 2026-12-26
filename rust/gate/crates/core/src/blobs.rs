// The blob ids of many files, asked of git once for all of them: a git for each is minutes on a loaded machine where a commit holds
// thousands.

use std::collections::HashMap;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::Command;

// Past this many paths a commit is listed whole, since all of them on one command line can pass what a program may be given. GUESS: a
// whole listing took 0.25 s on 2026-12-25, for 42,436 files.
// PROCESS: NONE - how many paths one git is given, no process rule lies behind it.
pub(crate) const NAMED: usize = 500;

// The blob id of each of `paths` as `root`'s working tree holds it, in order; none where neither a file nor a link stands there. A
// link's id is its own, of the path it holds, as a commit gives it: `git hash-object` of it would read what it leads to, and fails
// for every path asked with it where that is a folder (S1821).
//
// # Errors
// A git that did not start or did not answer for every path, or a path whose name holds a line end, which cannot be asked so. An
// unread path is never told as absent: two of those would compare as the same file.
pub fn here(root: &Path, paths: &[&str]) -> Result<Vec<Option<String>>, String> {
    standing(root, paths, &["hash-object"])
}

// [`here`], each blob written to `root`'s objects too, so that what stood there can be read later.
//
// # Errors
// As [`here`].
pub fn kept(root: &Path, paths: &[&str]) -> Result<Vec<Option<String>>, String> {
    standing(root, paths, &["hash-object", "-w"])
}

fn standing(root: &Path, paths: &[&str], ask: &[&str]) -> Result<Vec<Option<String>>, String> {
    let link = |p: &&str| std::fs::read_link(root.join(p)).ok();
    let links: Vec<Option<PathBuf>> = paths.iter().map(link).collect();
    let is_file = |(p, link): (&&str, &Option<PathBuf>)| link.is_none() && root.join(p).is_file();
    let there: Vec<bool> = paths.iter().zip(&links).map(is_file).collect();
    let files = paths.iter().zip(&there).filter(|(_, is)| **is);
    let asks: Vec<&str> = files.map(|(p, _)| *p).collect();
    let mut ids = hashed(root, &asks, ask)?.into_iter();
    let mut out = Vec::new();
    for (link, is) in links.into_iter().zip(there) {
        out.push(match link {
            Some(to) => {
                let to = to.into_os_string().into_vec();
                answered(root, &[ask, &["--stdin"]].concat(), to, 1)?.pop()
            }
            None if is => ids.next(),
            None => None,
        });
    }
    Ok(out)
}

// The id of the file `rev` holds at each of `paths`, in order; none where it holds no file there.
//
// One listing, and not `git cat-file --batch-check` of `<rev>:<path>`: that reads a path's directories again for each path, 8.2 s for the
// 4,113 files of one directory where the listing took 0.03 (measured 2026-12-25).
//
// # Errors
// A git that did not start, or a `rev` it cannot read.
pub fn at(root: &Path, rev: &str, paths: &[&str]) -> Result<Vec<Option<String>>, String> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let named = if paths.len() > NAMED { &[] } else { paths };
    let mut git = Command::new("git");
    git.arg("-C").arg(root);
    git.args(["ls-tree", "-r", "-z", "--full-tree", rev, "--"]);
    let done = crate::spawn::output(git.args(named)).map_err(|e| format!("git ls-tree: {e}"))?;
    if !done.status.success() {
        let why = String::from_utf8_lossy(&done.stderr);
        return Err(format!("git ls-tree {rev}: {}", why.trim()));
    }
    let said = String::from_utf8_lossy(&done.stdout);
    // `<mode> <kind> <id>`, a tab and the path, each ended by a NUL
    let held: HashMap<&str, &str> = said
        .split('\0')
        .filter_map(|l| l.split_once('\t'))
        .filter_map(|(what, path)| Some((path, what.rsplit(' ').next()?)))
        .collect();
    let id = |p: &&str| held.get(p).map(|id| (*id).to_owned());
    Ok(paths.iter().map(id).collect())
}

// The blob id of each of `files`, all standing in the working tree, by `ask`; git is not run for none.
fn hashed(root: &Path, files: &[&str], ask: &[&str]) -> Result<Vec<String>, String> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    if let Some(p) = files.iter().find(|p| p.contains('\n')) {
        return Err(format!("git hash-object: {p:?} holds a line end"));
    }
    let named = files.join("\n") + "\n";
    let words = [ask, &["--stdin-paths"]].concat();
    answered(root, &words, named.into_bytes(), files.len())
}

// The `all` ids git's `words` answer on `input`.
fn answered(
    root: &Path,
    words: &[&str],
    input: Vec<u8>,
    all: usize,
) -> Result<Vec<String>, String> {
    let mut git = Command::new("git");
    git.arg("-C").arg(root).args(words);
    let done =
        crate::spawn::fed_bytes(&mut git, input).map_err(|e| format!("git hash-object: {e}"))?;
    let said = String::from_utf8_lossy(&done.stdout);
    let ids: Vec<String> = said.lines().map(str::to_owned).collect();
    if ids.len() == all {
        return Ok(ids);
    }
    let some = ids.len();
    Err(format!("git hash-object answered {some} of {all} paths"))
}

#[cfg(test)]
mod tests;
