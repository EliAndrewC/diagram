// GUARD_EDIT_OK: feature 496 T17 - adding an operation, the tooling home's one path function and its move by exchange
// THE TOOLING'S HOME, `.tooling/` (feature 496 T17, plan D7; spec FR-009, FR-010): where the mirror's shared state - the number ledgers
// and their locks, the source archive, the caches - stands once `make tooling-home` has moved it out of `.specify/`. Every reader and
// writer of one of those names asks [`path`] (or [`under`], where it holds the home's directory), so one build works on a mirror moved
// and on one not yet moved.
//
// ONE PATH, NEVER TWO (FR-010). The answer is the new path where that exists, else the old one - where neither exists too, for code
// from before the move creates a missing lock or ledger at the old path, and two takers of a number must meet at one file. A name
// first created so is moved by the next `make tooling-home`. 496 T20 ends the old path: [`OLD`], the fallback and [`relocate`] go.
//
// THE MOVE IS ONE STEP ([`relocate`]). At the new path it puts a link to `../.tooling/<name>`: read from there it names itself, does
// not resolve, and so counts as absent. Then the two names are swapped in one step (`renameat2` with `RENAME_EXCHANGE`): the file
// stands at the new path and the link at the old one now reaches it. At no moment is either name free to be created afresh, and a lock
// held or a file open across the swap is the same file after it. Nothing is copied or deleted.
//
// WHAT A TREE KEEPS THERE (496 T18): our templates, each a tracked link at its old path; `affects.json`, a second copy at its old path
// (the gate's `documents/affects_copy.rs` says why); and the tree's pointer, `feature.json`, which [`point`] writes. Their readers ask [`path`] too, so one build reads a tree on either side of T18.

use std::ffi::CString;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

pub const NEW: &str = ".tooling";
pub const OLD: &str = ".specify";

// Where `name` of `root`'s tooling state stands.
#[must_use]
pub fn path(root: &Path, name: &str) -> PathBuf {
    let new = root.join(NEW).join(name);
    if new.exists() {
        new
    } else {
        root.join(OLD).join(name)
    }
}

// [`path`], from the home's own directory (`consulted::home`'s answer): a directory that is neither home - one `L7R_SOURCES_HOME`
// names - holds its names itself.
#[must_use]
pub fn under(home: &Path, name: &str) -> PathBuf {
    match (home.parent(), home.file_name()) {
        (Some(root), Some(dir)) if dir == NEW || dir == OLD => path(root, name),
        _ => home.join(name),
    }
}

// The tree's pointer at its active feature.
const POINTER: &str = "feature.json";

// Where `root`'s pointer, `feature.json`, stands.
#[must_use]
pub fn pointer(root: &Path) -> PathBuf {
    path(root, POINTER)
}

// `text` written as `root`'s pointer: always at the new path, also where the name stands at neither, for no other tree shares it, and
// the old path made a link to it for code from before the move (until 496 T20). A pointer standing at the old path itself gives way
// to the link in one step: what it named is what this call replaces.
//
// # Errors
// A home or the pointer that cannot be written.
pub fn point(root: &Path, text: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(root.join(NEW))?;
    std::fs::write(root.join(NEW).join(POINTER), text)?;
    let old = root.join(OLD).join(POINTER);
    if std::fs::read_link(&old).is_ok_and(|to| to == link(POINTER)) {
        return Ok(());
    }
    std::fs::create_dir_all(root.join(OLD))?;
    let made = root
        .join(OLD)
        .join(format!("{POINTER}.{}", std::process::id()));
    std::os::unix::fs::symlink(link(POINTER), &made)?;
    std::fs::rename(&made, &old).inspect_err(|_| {
        let _ = std::fs::remove_file(&made);
    })
}

// What [`relocate`] found or did.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Moved {
    Now,
    Already,
}

// The link's text: from either home it names the new path.
fn link(name: &str) -> PathBuf {
    Path::new("..").join(NEW).join(name)
}

// Why `name` cannot be moved, "" where it can or already stands moved.
#[must_use]
pub fn conflict(root: &Path, name: &str) -> String {
    let (new, old) = (root.join(NEW).join(name), root.join(OLD).join(name));
    let points = |at: &Path| std::fs::read_link(at).ok();
    match points(&old) {
        Some(to) if to != link(name) => {
            format!("{} is a link to {}", old.display(), to.display())
        }
        Some(_) if !new.exists() => {
            format!("{} is a link to nothing", old.display())
        }
        None if new.symlink_metadata().is_ok() && points(&new) != Some(link(name)) => {
            format!("{} and {} both stand", old.display(), new.display())
        }
        _ => String::new(),
    }
}

// `name` moved from the old home to the new one, a link left at the old path; nothing done where it is moved already. One caller at a
// time (`make tooling-home` holds a lock): two swaps of one name would put it back.
//
// # Errors
// [`conflict`]'s reason, or the disk's.
pub fn relocate(root: &Path, name: &str) -> Result<Moved, String> {
    let why = conflict(root, name);
    if !why.is_empty() {
        return Err(why);
    }
    let (new, old) = (root.join(NEW).join(name), root.join(OLD).join(name));
    if old.is_symlink() {
        return Ok(Moved::Already);
    }
    let said = |e: std::io::Error| format!("{}: {e}", old.display());
    std::fs::create_dir_all(root.join(NEW)).map_err(said)?;
    // a link there already is this one, left by a run stopped before its swap
    if !new.is_symlink() {
        std::os::unix::fs::symlink(link(name), &new).map_err(said)?;
    }
    exchange(&old, &new).map_err(said)?;
    Ok(Moved::Now)
}

// The two names swapped in one step.
fn exchange(a: &Path, b: &Path) -> std::io::Result<()> {
    extern "C" {
        fn renameat2(
            from_dir: i32,
            from: *const std::ffi::c_char,
            to_dir: i32,
            to: *const std::ffi::c_char,
            flags: u32,
        ) -> i32;
    }
    // PROCESS: NONE - the kernel's own values (`fcntl.h`, `linux/fs.h`)
    const AT_FDCWD: i32 = -100;
    // PROCESS: NONE
    const RENAME_EXCHANGE: u32 = 2;
    let (a, b) = (
        CString::new(a.as_os_str().as_bytes())?,
        CString::new(b.as_os_str().as_bytes())?,
    );
    // SAFETY: both pointers are NUL-terminated strings alive over the call, which keeps neither
    let code = unsafe { renameat2(AT_FDCWD, a.as_ptr(), AT_FDCWD, b.as_ptr(), RENAME_EXCHANGE) };
    if code == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(test)]
mod tests;
