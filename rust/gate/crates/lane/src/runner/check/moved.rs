//! THE CORRECTNESS TIER'S RUNNER IS THE BUILD OF THE LANE'S TREE (461 T184; the lane runner's rule, 461 T153, `runner.rs`'s doc):
//! the tier's runner is spawned through the lane's tree's launcher, and a landing that changes the lane's own code moves that tree
//! and rebuilds its tool while the runner goes on as the binary before it. WHY: the runner started 2026-11-29T03:06Z ran that build
//! for two hours - 461 T137's ejection, T180's tripwire and T182's hook-suite selection, all on main by 05:15Z, never ran in it, and
//! check-20 to check-22 went red with nothing ejected until it was stopped and started by hand at ~05:20Z.
//!
//! So before each step ([`outrun`]) the runner compares its build's id (`L7R_GATE_BUILD`) with the lane tree's tool, through the
//! lane runner's own comparison ([`crate::runner::tool_moved`]: the launcher run to build where stale, waited for, the ids compared,
//! between its `rebuild` and `rebuilt` lines, 470 T134, [`crate::runner::tool_moved_said`]); where they differ it writes its `stop`
//! line saying so and replaces itself, `exec(3)`, with the tree's launcher as the tier's runner ([`exec_live`]), its pid, process group and lock kept - the lock's descriptor handed down (`runner::LOCK_FD`).
//!
//! It asks only where it costs nothing to the lane and reads landed code: never while the lane's tree is held (`tree_lock`: a batch
//! or a start writing it - the tree then holds carried, unlanded code - the ask put off to the next poll), never under a standing
//! hold (a hand landing writes the tree), never where origin/main does not hold the tree's HEAD (an open batch's carry, its lock let
//! go while the batch waits for its review or its fix-up: the ask put off, the HEAD not marked seen; lane-22's review, f31), and
//! once a HEAD of the tree: the launcher rewrites the id only when it rebuilds, which a
//! move of the tree's HEAD comes before. A build that FAILS leaves the runner on its own build (the lane's runner, which serves
//! the tree, refuses its batch and says why): this tier writes neither main nor the lane's tree, so its snapshots go on.

use std::path::{Path, PathBuf};

use crate::runner::{tool_moved_said, Moved};

/// The lane's tree, the pool's lane entry: the tree whose launcher spawned this runner (`runner::runner_exe`).
pub(super) fn lane_tree(common: &Path) -> Option<PathBuf> {
    l7r_shared::builder_pool::read_all(common)
        .into_iter()
        .find(l7r_shared::builder_pool::Tree::lane)
        .map(|t| t.tree)
}

/// BEFORE A STEP, IS THIS RUNNER STILL THE LANE TREE'S BUILD (the module's doc)? `own` is its build's id, `seen` the tree's HEAD
/// it last asked at (set here once asked). `Some` where the tree's tool moved.
pub(super) fn outrun(
    common: &Path,
    tree: Option<&Path>,
    own: Option<&str>,
    seen: &mut Option<String>,
) -> Option<Moved> {
    let tree = tree?;
    // THE TOOLS FROM DEVELOP (464 T62): under the staged tiers the runner is develop's tools build, which moves with develop and
    // never with the lane's tree - so it is asked once a tip of develop, and no landed-code check applies (the build is not the tree's)
    let develop =
        l7r_shared::tiers::hand_in_base(common) == Ok(l7r_shared::builder_pool::Base::Staged);
    let head = crate::lane::git(
        tree,
        &[
            "rev-parse",
            if develop {
                "refs/heads/develop"
            } else {
                "HEAD"
            },
        ],
    )?
    .trim()
    .to_owned();
    if seen.as_deref() == Some(head.as_str()) || crate::hold::standing(common).is_some() {
        return None;
    }
    let who = format!(
        "the correctness tier's runner (pid {}), comparing its build with the lane's tree's tool",
        std::process::id()
    );
    let _held = crate::tree_lock::take(common, &who).ok().flatten()?;
    // a HEAD origin/main does not hold is unlanded code (an open batch's carry, its lock let go): put off, not marked seen
    if !develop {
        crate::lane::git(
            tree,
            &[
                "merge-base",
                "--is-ancestor",
                &head,
                "refs/remotes/origin/main",
            ],
        )?;
    }
    *seen = Some(head);
    tool_moved_said(common, tree, own, Some(crate::snapshot::TIER))
        .ok()
        .flatten()
}

/// This process replaced by the tier's runner of `launcher` (`check::argv`'s words), the lock's descriptor `fd` handed down: it
/// returns only where that failed.
pub(super) fn exec_live(launcher: &Path, common: &Path, fd: i32) -> std::io::Error {
    crate::runner::exec_words(&super::argv(launcher, common), fd)
}

/// The runner replaced by the tier's runner of `launcher` through `exec`, the lock's descriptor left open across it and named to
/// the new image; an `exec` that fails is a second `stop` line saying so, the lock let go, and the runner's end (exit 1).
pub(super) fn go_on(
    common: &Path,
    pid: u32,
    launcher: &Path,
    lock: std::fs::File,
    exec: crate::runner::Exec,
) -> l7r_gate_core::Reply {
    use std::os::fd::AsRawFd as _;
    let fd = lock.as_raw_fd();
    crate::runner::cloexec(fd, false);
    let said = format!(
        "lane: {}: {}",
        launcher.display(),
        exec(launcher, common, fd)
    );
    let why = serde_json::json!({"pid": pid, "why": format!("error: {said}")});
    let _ = super::append(common, "stop", &why);
    crate::runner::release(lock);
    l7r_gate_core::Reply {
        stdout: String::new(),
        stderr: said + "\n",
        code: 1,
    }
}

#[cfg(test)]
mod tests;
