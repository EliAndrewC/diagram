// The one way a hand-in stages its tree. `git add -A` opens every directory of the tree each time, thousands of them, and on a busy
// disk one took 4 to 7 s; a hand-in stages many times. `git status` answers the same question from the index's untracked cache,
// opening only what changed, so the paths it names are what is added.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::Command;

use karo_gate_core::spawn;

// The most paths given to one `git add`; past it the whole tree is added, its walk by then the smaller cost.
// PROCESS: GUESS
const PATHS: usize = 1000;

// Everything `tree` holds staged in its own index, as `git add -A` stages it.
pub(super) fn all(tree: &Path) -> Result<(), String> {
    all_on(tree, None)
}

// Everything `tree` holds staged, and git's tree of it: what the hand-in's later steps read in place of the disk ([`super::by_reading`]).
pub(super) fn read(tree: &Path) -> Result<String, String> {
    all(tree)?;
    super::must(tree, &["write-tree"])
}

// [`all`], in the index at `index` where one is given, the tree's own untouched.
pub(super) fn all_on(tree: &Path, index: Option<&Path>) -> Result<(), String> {
    let said = status(tree, index)?;
    put(tree, index, &said)
}

// What `git status` says of `tree`, a row a changed path, asked of the index at `index` where one is given.
fn status(tree: &Path, index: Option<&Path>) -> Result<Vec<u8>, String> {
    let status = [
        "status",
        "--porcelain",
        "-z",
        "--no-renames",
        "--untracked-files=normal",
    ];
    ran(tree, index, &status.map(OsStr::new))
}

// The rows of [`status`] of a tree whose work can be kept, for [`put`]; none where nothing changed, or a path stands unmerged.
pub(super) fn work(tree: &Path) -> Result<Option<Vec<u8>>, String> {
    let said = status(tree, None)?;
    let unmerged = |r: &[u8]| matches!(&r[..2], b"AA" | b"DD") || r[..2].contains(&b'U');
    let stands = said.split(|b| *b == 0).any(|r| r.len() > 3 && unmerged(r));
    Ok((!said.is_empty() && !stands).then_some(said))
}

// The paths `said` ([`status`]) names staged in the index at `index`, or in the tree's own.
pub(super) fn put(tree: &Path, index: Option<&Path>, said: &[u8]) -> Result<(), String> {
    let paths: Vec<&OsStr> = said.split(|b| *b == 0).filter_map(unstaged).collect();
    if paths.is_empty() {
        return Ok(());
    }
    let whole = ["add", "-A"].map(OsStr::new);
    let mut named = ["--literal-pathspecs", "add", "-A", "--"]
        .map(OsStr::new)
        .to_vec();
    named.extend(&paths);
    // git refuses by name what the walk takes: a tracked file under an ignored directory, a file whose directory is a link now, and one
    // gone since the status. The walk then stages it all.
    if paths.len() <= PATHS && ran(tree, index, &named).is_ok() {
        return Ok(());
    }
    ran(tree, index, &whole).map(drop)
}

// Every path of `tree` that its own index does not hold as the tree does, but for a file only edited: gone, new or left unmerged. One of them
// may be the other end of a file moved. A directory all new is one path here, `<dir>/`, and its files are asked for apart ([`new_below`]).
pub(super) fn come_or_gone(tree: &Path) -> Result<Vec<String>, String> {
    let status = [
        "--no-optional-locks",
        "status",
        "--porcelain",
        "-z",
        "--no-renames",
        "--untracked-files=normal",
    ];
    let said = ran(tree, None, &status.map(OsStr::new))?;
    let rows = said.split(|b| *b == 0).filter(|r| r.len() > 3);
    let rows = rows.filter(|r| !matches!(r[1], b' ' | b'M'));
    let paths = rows.map(|r| String::from_utf8_lossy(&r[3..]).into_owned());
    let (dirs, mut paths): (Vec<String>, Vec<String>) = paths.partition(|p| p.ends_with('/'));
    paths.extend(new_below(tree, &dirs)?);
    Ok(paths)
}

// The files at and below `places` of `tree` that its index does not hold and git does not ignore.
pub(super) fn new_below(tree: &Path, places: &[String]) -> Result<Vec<String>, String> {
    if places.is_empty() {
        return Ok(Vec::new());
    }
    let args = [
        "--literal-pathspecs",
        "ls-files",
        "-o",
        "--exclude-standard",
        "-z",
        "--",
    ];
    let mut args = args.map(OsStr::new).to_vec();
    args.extend(places.iter().map(OsStr::new));
    let said = ran(tree, None, &args)?;
    let said = String::from_utf8_lossy(&said);
    Ok(said.split_terminator('\0').map(str::to_owned).collect())
}

// How many files are read together: a read that goes to the disk is a wait, not work.
// PROCESS: GUESS
const TOGETHER: usize = 16;

// The files at `paths` of `tree` read, so that git finds them in memory. It reads one after another, and on a busy disk each waited its turn:
// some 380 files took 12 s, and 0.3 s where they stood in memory (observed 2026-12-26, method: the ask's git calls timed by trace2, S1924).
fn warmed(tree: &Path, paths: &[String]) {
    let part = paths.len().div_ceil(TOGETHER).max(1);
    let read = |some: &[String]| {
        let files = some.iter().map(|p| tree.join(p));
        let files = files.filter(|at| at.symlink_metadata().is_ok_and(|m| m.is_file()));
        files.for_each(|at| drop(std::fs::read(at)));
    };
    std::thread::scope(|s| {
        for some in paths.chunks(part) {
            s.spawn(move || read(some));
        }
    });
}

// `paths` of `tree` alone staged in the index at `index`, one gone from disk taken out of it; nothing else is read. They are git's input
// and not its arguments, which it holds each against every file of the index.
pub(super) fn only(tree: &Path, index: &Path, paths: &[String]) -> Result<(), String> {
    warmed(tree, paths);
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(tree)
        .args(["update-index", "-z", "--add", "--remove", "--stdin"])
        .env("GIT_INDEX_FILE", index);
    let named: String = paths.iter().map(|p| format!("{p}\0")).collect();
    let out = spawn::fed_bytes(&mut cmd, named.into_bytes()).map_err(|e| format!("git: {e}"))?;
    let why = String::from_utf8_lossy(&out.stderr);
    out.status
        .success()
        .then_some(())
        .ok_or(format!("git update-index: {}", why.trim()))
}

// The path of a `status` row the index does not hold as the tree does: its second letter says so. A row staged whole is left out, since
// `git add` refuses a path that neither the index nor the tree holds, as a staged deletion's is.
fn unstaged(row: &[u8]) -> Option<&OsStr> {
    let path = row.get(3..)?;
    (row[1] != b' ').then(|| OsStr::from_bytes(path))
}

// `git args` in `tree`, on the index at `index` where given: its output as it stands, since a name need not be UTF-8.
fn ran(tree: &Path, index: Option<&Path>, args: &[&OsStr]) -> Result<Vec<u8>, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(tree).args(args);
    if let Some(index) = index {
        cmd.env("GIT_INDEX_FILE", index);
    }
    let out = spawn::output(&mut cmd).map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "git {} failed in {}: {}",
            args.join(OsStr::new(" ")).to_string_lossy(),
            tree.display(),
            why.trim()
        ));
    }
    Ok(out.stdout)
}

#[cfg(test)]
mod tests;
