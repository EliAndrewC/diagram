//! THE LANE'S TREE HAS ONE LOCK (feature 461 T113): `land-alone.lock` of the git common directory, the lock `scripts/land-alone.sh`
//! has taken since 451 T88 - reused, not a second one. WHY: since T29 a hand landing outside the lane's tree runs land-alone in that
//! tree (`<clone>-land`, D1's), and the runner carries and gates its batches in the same tree, with nothing between them; the
//! script's step 4 resets the tree hard and the batch's carry and gate build from it. Observed 2026-11-28 ~13:30Z: the hand landing of
//! 462 T563 exited 2 after 39 s with the tree's guard build stamped failed while batch 461-6 carried there; the session stopped the
//! runner by hand (`make lane-stop NOW=1`) three times overnight for the same. WHY NOT `lane.lock`: the runner holds that for its whole
//! life, its idle hour included, and `make lane-start` and `make lane-stop` read it as "a runner lives".
//!
//! Who takes it: the runner's batch step (a try each poll: held, the step is put off to the next poll, so the loop still reaches its
//! stop request), the runner's resume of an open batch (a wait: the batch is open and only the resume runs it), a start's reset and
//! build of the tree (a try: held, both are left to the runner, which brings the tree itself once it holds the lock) and
//! `land-alone.sh` (a bounded wait, then a refusal naming the holder). The holder writes what it is into the file, which the waiter
//! names. The landing a holder runs as its child (`make land` with `L7R_LAND_ALONE=1`) never takes it: it would wait on its parent.

use std::io::{Seek as _, Write as _};
use std::path::{Path, PathBuf};

use l7r_shared::tool::flock;

/// The lock's file, in the git common directory: `scripts/land-alone.sh`'s step 1 opens the same (pinned by a test).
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
    fn drop(&mut self) {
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

#[cfg(test)]
mod tests;
