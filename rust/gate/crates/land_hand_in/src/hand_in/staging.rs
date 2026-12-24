// The one way a hand-in stages its tree. `git add -A` opens every directory of the tree each time, thousands of them, and on a busy
// disk one took 4 to 7 s; a hand-in stages many times. `git status` answers the same question from the index's untracked cache,
// opening only what changed, so the paths it names are what is added.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::Command;

use l7r_gate_core::spawn;

// The most paths given to one `git add`; past it the whole tree is added, its walk by then the smaller cost.
// PROCESS: GUESS
const PATHS: usize = 1000;

// Everything `tree` holds staged in its own index, as `git add -A` stages it.
pub(super) fn all(tree: &Path) -> Result<(), String> {
    all_on(tree, None)
}

// [`all`], in the index at `index` where one is given, the tree's own untouched.
pub(super) fn all_on(tree: &Path, index: Option<&Path>) -> Result<(), String> {
    let status = [
        "status",
        "--porcelain",
        "-z",
        "--no-renames",
        "--untracked-files=normal",
    ];
    let said = ran(tree, index, &status.map(OsStr::new))?;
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

// `paths` of `tree` alone staged in the index at `index`, each a file or a directory that stands on disk; nothing else is read.
pub(super) fn only(tree: &Path, index: &Path, paths: &[String]) -> Result<(), String> {
    if paths.len() > PATHS {
        return Err(format!("{} paths to name in one command", paths.len()));
    }
    let mut args = ["--literal-pathspecs", "add", "-A", "--"]
        .map(OsStr::new)
        .to_vec();
    args.extend(paths.iter().map(OsStr::new));
    ran(tree, Some(index), &args).map(drop)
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
