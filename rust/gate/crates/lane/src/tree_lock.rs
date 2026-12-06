//! THE LANE'S TREE HAS ONE LOCK (feature 461 T113): `land-alone.lock` of the git common directory, the lock `scripts/land-alone.sh`
//! took from 451 T88 until 461 T30 retired that script - the file's name kept, so a runner started before the retirement and one
//! after take the same lock. WHY: a hand landing ran land-alone in the lane's tree (`<clone>-land`, D1's) while the runner carried and
//! gated its batches in the same tree, with nothing between them. Observed 2026-11-28 ~13:30Z: the hand landing of 462 T563 exited 2
//! after 39 s with the tree's guard build stamped failed while batch 461-6 carried there; the session stopped the runner by hand
//! (`make lane-stop NOW=1`) three times overnight for the same. WHY NOT `lane.lock`: the runner holds that for its whole life, its
//! idle hour included, and `make lane-start` and `make lane-stop` read it as "a runner lives".
//!
//! Who takes it: the runner's batch step (a try each poll: held, the step is put off to the next poll, so the loop still reaches its
//! stop request), the runner's resume of an open batch (a wait: the batch is open and only the resume runs it) and a start's reset
//! and build of the tree (a try: held, both are left to the runner, which brings the tree itself once it holds the lock). The holder
//! writes what it is into the file, which a waiter names. The landing a holder runs as its child (`make land` with
//! `L7R_LAND_ALONE=1`) never takes it: it would wait on its parent.

use std::io::{Seek as _, Write as _};
use std::path::{Path, PathBuf};

use l7r_shared::tool::flock;

/// The lock's file, in the git common directory (named for the retired `land-alone.sh`, which took it too).
pub const LOCK: &str = "land-alone.lock";

/// The lock's path under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(LOCK)
}

/// The lock held: let go by `flock -u` when dropped (the runner's `release`, for its reason: a copy of the descriptor in a forked
/// child would otherwise keep it).
#[derive(Debug)]
pub struct Held(std::fs::File);

impl Held {
    /// What holds it, written over the file's text for a waiter to name.
    pub fn name(&mut self, who: &str) {
        let f = &mut self.0;
        let _ = f
            .set_len(0)
            .and_then(|()| f.rewind())
            .and_then(|()| f.write_all(format!("{who}\n").as_bytes()));
    }
}

impl Drop for Held {
    /// The holder's name cleared, still held, then the lock let go (470 T156): the status line's segment reads a standing name whose
    /// pid lives as a hold (`segment/tree_hold.rs`), never trying the lock itself.
    fn drop(&mut self) {
        let _ = self.0.set_len(0);
        let _ = flock(&self.0, "-u");
    }
}

/// What holds the lock now, as its holder wrote it; empty where the file is missing or blank.
#[must_use]
pub fn holder(common: &Path) -> String {
    std::fs::read_to_string(path(common))
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// The lock's file opened (made where missing, never truncated: its text names the holder).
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

/// `f` held by `who` where its `flock` (`got`) took it; else the `flock` that could not be run, naming the file.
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

/// The lock tried once: held by `who` where it was free, none where another holds it.
///
/// # Errors
///
/// The file that cannot be made or opened, naming it.
pub fn take(common: &Path, who: &str) -> Result<Option<Held>, String> {
    let f = open(common)?;
    if !flock(&f, "-n") {
        return Ok(None);
    }
    held_by(true, f, common, who).map(Some)
}

/// The lock waited for, as long as its holder keeps it (one blocking `flock`, never a poll), then held by `who`.
///
/// # Errors
///
/// The file that cannot be made or opened, or a `flock` that could not be run, naming it.
pub fn wait(common: &Path, who: &str) -> Result<Held, String> {
    let f = open(common)?;
    let got = flock(&f, "-x");
    held_by(got, f, common, who)
}

/// What `make lane` says of the lock (461 T116): its holder where one holds it now - asked by a try that names nothing and lets go at
/// once, so the file's text stays the holder's - and, where that is no runner's own name (`the lane's ...`), that the runner forms no
/// batch until it lets go; empty where it is free or its file cannot be opened. WHY: a hand-in showed `waiting` while a hand landing
/// held the tree, the batch step put off each poll, with no word of why.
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

/// How each of the runner's own holders' names opens (`runner/run.rs`'s step and resume, the start's reset): `make lane` names no wait
/// where the runner itself holds the tree.
pub const RUNNER: &str = "the lane's ";

#[cfg(test)]
mod tests;
