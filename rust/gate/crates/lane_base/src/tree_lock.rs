// The lane's tree has one lock, `land-alone.lock` of the git common directory. Without it a start, of the lane's runner or the
// correctness tier's, could reset and build the tree while a runner carries and gates a batch in it. The runner's own `lane.lock`
// cannot serve: a runner holds that for its whole life, idle or not, and `make lane-start` and `make lane-stop` read it as "a
// runner lives".
//
// The runner's batch step tries it at each poll, and where it is held puts the step off to the next, so the loop still sees a
// stop request. The runner's resume of an open batch waits for it, since only the resume can run that batch. A start's reset and
// build of the tree try it, and where it is held leave both to the runner, which brings the tree itself once it has the lock.
//
// The holder writes what it is into the file, for a waiter to name. The landing a holder runs as its child (`make land` with
// `L7R_LAND_ALONE=1`) never takes it: it would wait on its own parent.

use std::io::{Seek as _, Write as _};
use std::path::{Path, PathBuf};

use l7r_base::tool::flock;

// The lock's file, in the git common directory. Its name is that of a script since retired, `land-alone.sh`; nothing else is
// meant by it.
pub const LOCK: &str = "land-alone.lock";

// The lock's path under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(LOCK)
}

// The lock held. It is let go by `flock -u` when dropped, not by the file's close, which a copy of the descriptor in a forked
// child would outlast.
#[derive(Debug)]
pub struct Held(std::fs::File);

impl Held {
    // What holds it, written over the file's text for a waiter to name.
    pub fn name(&mut self, who: &str) {
        let f = &mut self.0;
        let _ = f
            .set_len(0)
            .and_then(|()| f.rewind())
            .and_then(|()| f.write_all(format!("{who}\n").as_bytes()));
    }
}

impl Drop for Held {
    // The holder's name is cleared while the lock is still held, then the lock is let go. The status line's segment reads a
    // standing name whose pid lives as a hold (`rust/gate/crates/lane/src/segment/tree_hold.rs`) and never tries the lock itself.
    fn drop(&mut self) {
        let _ = self.0.set_len(0);
        let _ = flock(&self.0, "-u");
    }
}

// What holds the lock now, as its holder wrote it; empty where the file is missing or blank.
#[must_use]
pub fn holder(common: &Path) -> String {
    std::fs::read_to_string(path(common))
        .unwrap_or_default()
        .trim()
        .to_owned()
}

// The lock's file opened (made where missing, never truncated: its text names the holder).
fn open(common: &Path) -> Result<std::fs::File, String> {
    use std::os::unix::fs::OpenOptionsExt as _;
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o644)
        .open(path(common))
        .map_err(|e| format!("lane: {}: {e}", path(common).display()))
}

// `f` held by `who` where its `flock` (`got`) took it; else the `flock` that could not be run, naming the file.
fn held_by(got: bool, f: std::fs::File, common: &Path, who: &str) -> Result<Held, String> {
    if !got {
        return Err(format!(
            "lane: {}: flock could not be run",
            path(common).display()
        ));
    }
    let mut held = Held(f);
    held.name(who);
    Ok(held)
}

// The lock tried once: held by `who` where it was free, none where another holds it.
//
// # Errors
//
// The file that cannot be made or opened, naming it.
pub fn take(common: &Path, who: &str) -> Result<Option<Held>, String> {
    let f = open(common)?;
    if !flock(&f, "-n") {
        return Ok(None);
    }
    held_by(true, f, common, who).map(Some)
}

// The lock waited for, as long as its holder keeps it (one blocking `flock`, never a poll), then held by `who`.
//
// # Errors
//
// The file that cannot be made or opened, or a `flock` that could not be run, naming it.
pub fn wait(common: &Path, who: &str) -> Result<Held, String> {
    let f = open(common)?;
    let got = flock(&f, "-x");
    held_by(got, f, common, who)
}

// What `make lane` says of the lock: its holder, where one holds it now, and, where that is not the lane's own runner or start,
// that the runner forms no batch until it lets go; otherwise a hand-in would show `waiting` with no word of why. It asks by a try
// that names nothing and lets go at once, so the file's text stays the holder's. Empty where the lock is free or its file cannot
// be opened.
#[must_use]
pub fn status_line(common: &Path) -> String {
    let Ok(f) = open(common) else {
        return String::new();
    };
    if flock(&f, "-n") {
        let _ = flock(&f, "-u");
        return String::new();
    }
    let who = holder(common);
    let wait = if who.starts_with(RUNNER) {
        ""
    } else {
        " - the runner forms no batch until it lets go"
    };
    format!("lane: the lane's tree is held by {who}{wait}\n")
}

// How the name of a holder that is the lane's own runner, or its start, opens. `make lane` says no wait for these.
pub const RUNNER: &str = "the lane's ";

#[cfg(test)]
mod tests;
