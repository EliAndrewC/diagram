// A scratch directory removed when it goes out of scope: `karo-{tag}-p{pid}-{seq}` under the temp directory's [`SUBDIR`], gone on a
// return, a `?`, a failed assertion or a panic, since its `Drop` runs on each. Checks and tests that make a bare path of their own and
// leave it fill `/tmp`, so `make rust-test` and `make hooks-test` run each crate or suite with its own `TMPDIR` and fail on anything
// left in it.
//
// An INT or a TERM removes them too ([`signals`]). Any other end that runs no `Drop` (a SIGKILL, which no process can catch, another
// signal, a `std::process::exit`) leaves them: the next process's first `TempDir` removes those, whatever their tag ([`sweep_dead`]),
// and the runners remove the whole `TMPDIR` of a run.

mod signals;

use std::ffi::OsStr;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Once;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// INT and TERM caught for the rest of the process, `then` run with the signal's number first - before every held directory is removed
// and the process exits as the signal would (128 + its number). A process has one handler, so a caller's step and the `TempDir`s'
// removal share it.
pub fn before_exit(then: fn(i32)) {
    signals::before_exit(then);
}

// How many times this process has listed [`SUBDIR`] for dead processes' leftovers ([`sweep_dead`]): what a test counts.
pub(crate) static SWEEPS: AtomicUsize = AtomicUsize::new(0);

// The one subdirectory of the temp directory that every `TempDir` is made in and that the sweep lists, so that no sweep reads the rest
// of `/tmp`: listing a `/tmp` of thousands of entries took 14 to 16 ms, listing a directory that had stayed small 0.06 ms. This module
// never removes it, even empty: another thread's `create_dir_all` beneath it would fail unseen. A runner's leak check passes over it
// while it is empty and names what is inside it otherwise (`rust/gate/crates/rustc/src/rustc/run.rs`, `tests/hooks/hookrun.sh`).
pub const SUBDIR: &str = "karo-tmp";

// A directory of this process, removed on drop.
#[derive(Debug)]
#[must_use = "the directory is removed as soon as this value is dropped"]
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    // A new empty directory `karo-{tag}-p{pid}-{seq}` under `std::env::temp_dir()` (which honors `TMPDIR`) joined with [`SUBDIR`].
    //
    // The process's first call also removes every directory there of a process that is gone and that has not changed for three hours
    // ([`sweep_dead`]). That is done once, since a process may make hundreds of directories and a listing at each would be wasted time,
    // and for every tag, since a tag no later process uses would otherwise be left for good.
    pub fn new(tag: &str) -> Self {
        static SEQ: AtomicUsize = AtomicUsize::new(0);
        static SWEPT: Once = Once::new();
        let parent = std::env::temp_dir().join(SUBDIR);
        SWEPT.call_once(|| {
            let hours_ago = SystemTime::now()
                .checked_sub(Duration::from_secs(3 * 3600))
                .unwrap_or(UNIX_EPOCH);
            SWEEPS.fetch_add(1, Ordering::Relaxed);
            sweep_dead(&parent, Path::new("/proc"), hours_ago);
        });
        let path = parent.join(format!(
            "karo-{tag}-p{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&path);
        let _ = std::fs::create_dir_all(&path);
        signals::hold(&path);
        Self { path }
    }

    // The directory.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    // The directory, no longer removed on drop: for the rare one that must outlive this value.
    #[must_use]
    pub fn keep(self) -> PathBuf {
        let path = self.path.clone();
        signals::release(&path);
        std::mem::forget(self);
        path
    }
}

// A value made inside a [`TempDir`] that keeps it - a path within it, its name as text, a fixture over it: what a helper returns when its
// caller wants that value rather than the directory, which goes when the value does.
#[derive(Debug)]
#[must_use = "the directory is removed as soon as this value is dropped"]
pub struct Held<T> {
    value: T,
    dir: TempDir,
}

impl TempDir {
    // `value`, keeping this directory for as long as it is held.
    pub fn hold<T>(self, value: T) -> Held<T> {
        Held { value, dir: self }
    }
}

impl<T> Held<T> {
    // The value made into another, the directory still kept: a fixture changed by a struct update.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Held<U> {
        Held {
            value: f(self.value),
            dir: self.dir,
        }
    }
}

impl<T> Deref for Held<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> std::ops::DerefMut for Held<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

impl<T: AsRef<Path>> AsRef<Path> for Held<T> {
    fn as_ref(&self) -> &Path {
        self.value.as_ref()
    }
}

impl<T: std::fmt::Display> std::fmt::Display for Held<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.value.fmt(f)
    }
}

impl AsRef<OsStr> for TempDir {
    fn as_ref(&self) -> &OsStr {
        self.path.as_os_str()
    }
}

impl<T: AsRef<OsStr>> AsRef<OsStr> for Held<T> {
    fn as_ref(&self) -> &OsStr {
        self.value.as_ref()
    }
}

impl serde::Serialize for TempDir {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        self.path.serialize(to)
    }
}

impl<T: serde::Serialize> serde::Serialize for Held<T> {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        self.value.serialize(to)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        signals::release(&self.path);
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

impl Deref for TempDir {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.path
    }
}

impl AsRef<Path> for TempDir {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}

// Removes what processes that died without running their `Drop` or their signal handler ([`signals`]) left in `parent`: every
// `karo-{tag}-p{pid}-{seq}`, of any tag, whose pid has no `/proc` entry and which has not changed since `before`. The name is read from
// its end, so a tag may hold hyphens.
//
// The callers pass three hours ago, since a killed process's children can still be working in its directory. Only names of the form
// `TempDir` writes (the `p` before the pid) are touched. A pid reused by a live process keeps its directory, which is the safe way to be
// wrong; every process sharing this `/tmp` is in the container's one pid namespace.
pub(crate) fn sweep_dead(parent: &Path, proc: &Path, before: SystemTime) {
    let Ok(entries) = std::fs::read_dir(parent) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some((pid, seq)) = name
            .strip_prefix("karo-")
            .and_then(|r| r.rsplit_once('-'))
            .and_then(|(r, seq)| Some((r.rsplit_once("-p")?.1, seq)))
        else {
            continue;
        };
        let numbered = pid.parse::<u32>().is_ok() && seq.parse::<u64>().is_ok();
        let a_dir = entry.file_type().is_ok_and(|t| t.is_dir());
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|t| t < before);
        if numbered && a_dir && old && !proc.join(pid).exists() {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

// The name of the directory under the temp directory holding what a whole test process shares (`beside_binary`).
pub const SHARED: &str = "karo-test-scratch";

// A directory for what a whole test process shares (a fixture its tests make once, their log), which no value outlives to remove: `<temp
// dir>/karo-test-scratch/karo-<name>-p<pid>-0`, emptied each time it is asked for. Under `make rust-test` the temp directory is the run's
// own, and the runner removes it whole when the crate's run ends; its leak check passes over this one name only for that reason. It is
// not in the build's `deps/`, because the coverage report reads every file there as an object file.
//
// The pid makes the directory this process's own: with `<name>` alone, two test processes under one temp directory would share it, and
// the second to start would empty the first's while its tests read it. The name has `TempDir`'s form, so what a dead process left in a
// shared `/tmp` goes with a later process's [`sweep_dead`] of this directory.
#[must_use]
pub fn beside_binary(name: &str) -> PathBuf {
    static SWEPT: Once = Once::new();
    let parent = std::env::temp_dir().join(SHARED);
    SWEPT.call_once(|| {
        let hours_ago = SystemTime::now()
            .checked_sub(Duration::from_secs(3 * 3600))
            .unwrap_or(UNIX_EPOCH);
        sweep_dead(&parent, Path::new("/proc"), hours_ago);
    });
    let dir = parent.join(format!("karo-{name}-p{}-0", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    dir
}

#[cfg(test)]
mod tests;
