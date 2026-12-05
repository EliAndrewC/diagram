//! THE LANE'S TREE BROUGHT TO `origin/main` (461 T13's `builder-tree lane`, T54's build at the reset) and, before a batch is formed or
//! resumed, the runner compared with the tree's tool (461 T153, [`outrun`]). Out of `run.rs` for its size (461 T153).

use std::path::{Path, PathBuf};

use serde_json::json;

use super::Lane;

/// The seconds between two readings of the lane's tree's gate lock while a killed runner's gate still holds it (a GUESS knob: a gate
/// runs for minutes, and one reading of the lock and of `/proc` costs nothing).
const GATE_POLL_S: u64 = 1;

/// THE GATE OF A KILLED RUNNER WAITED OUT (464 T82) before the lane's tree is brought: while a live `make done` holds the tree's gate
/// lock (`l7r_gate_tree::lock::holder`, the lock the Makefile's `done` takes), one `gate-wait` line for batch `id`, naming its pid,
/// and the reset put off until it ends. Only the runner gates in the lane's tree, and a hand landing there holds the tree's lock,
/// which a resume waits for first, so such a gate is a runner's that was killed while its child ran on (a plain `kill` of the
/// runner's pid leaves its process group). WHY: batch lane-26 (2026-11-30): the session killed the live runner at 01:27Z mid-way
/// through attempt 2, whose `make land` gate ran on to 01:32Z; the restarted runner reset the tree under it, its own `make land` was
/// refused (`GATE REFUSED: a make done is already running`), the refusal read as a red placed on no change and bisected, and the old
/// gate's lint of a tree moved under it was read as the prefixes' reds. Waited, not killed: the gate ends by itself and no output of
/// it is read; the wait is minutes, the cost of a restart mid-attempt.
pub(super) fn gate_left(l: &Lane, id: &str, wait_s: f64) -> Result<(), String> {
    let Some(t) = l7r_shared::builder_pool::read_all(l.common)
        .into_iter()
        .find(l7r_shared::builder_pool::Tree::lane)
    else {
        return Ok(());
    };
    let dir = super::gate_lock::git_dir(&t.tree, wait_s, &|| {
        super::git(&t.tree, &["rev-parse", "--absolute-git-dir"])
    })
    .map_err(|e| {
        format!("lane: batch {id}: {e} - the tree is not brought while a gate may hold it")
    })?;
    if let Some(pid) = l7r_gate_tree::lock::holder(&dir, Path::new("/proc")) {
        let tree = t.tree.to_string_lossy();
        l.append("gate-wait", &json!({"batch": id, "pid": pid, "tree": tree}))?;
        // said once, then waited out: a poll every GATE_POLL_S until no gate holds the tree
        let _ = std::iter::repeat_with(|| {
            std::thread::sleep(std::time::Duration::from_secs(GATE_POLL_S));
            l7r_gate_tree::lock::holder(&dir, Path::new("/proc"))
        })
        .find(Option::is_none);
    }
    Ok(())
}

/// The tree brought to `origin/main` for batch `id` (T13's `builder-tree lane`), nothing built - once no killed runner's gate holds
/// it ([`gate_left`]).
pub(super) fn reset(l: &Lane, id: &str) -> Result<PathBuf, String> {
    gate_left(l, id, super::gate_lock::GIT_DIR_WAIT_S)?;
    let brought = l7r_gate_task::builder_tree::cli(&["lane".to_owned()], &l.coordinator_tree());
    if brought.code != 0 {
        return Err(format!("lane: batch {id}: {}", brought.stderr.trim()));
    }
    Ok(PathBuf::from(brought.stdout.trim()))
}

/// BEFORE A BATCH IS FORMED OR RESUMED, IS THIS RUNNER STILL ITS TREE'S BUILD (461 T153; `super`'s doc, [`crate::runner::tool_moved`])?
/// The tree brought to `origin/main` for batch `id`, its tool built and waited for, and that build compared with the runner's own
/// (`L7R_GATE_BUILD` of [`Lane::env`]); true where they differ, [`Lane::moved`] set - the caller forms and runs nothing, so the
/// batch's rule and its run are the next runner's, the tree's build. Asked once a batch, before its `batch` line or its resumed
/// attempt, never at a later attempt's reset: a halving's state lives in the runner, and a batch is served whole by one build.
///
/// # Errors
///
/// The tree could not be brought, or its tool did not build.
pub(super) fn outrun(l: &Lane, id: &str) -> Result<bool, String> {
    let tree = reset(l, id)?;
    let own = (l.env)(l7r_gate_core::build::ENV);
    let moved = crate::runner::tool_moved_said(l.common, &tree, own.as_deref(), None)?;
    let is = moved.is_some();
    *l.moved.borrow_mut() = moved;
    Ok(is)
}

/// The tree brought to `origin/main` for batch `id` ([`reset`]) and its tool built.
pub(super) fn bring(l: &Lane, id: &str) -> Result<PathBuf, String> {
    let tree = reset(l, id)?;
    // THE BUILD AT THE RESET (461 T54): the reset moved the tree's sources; where nothing is carried after it, no `make` of the
    // batch runs the launcher, and the next start's build (T51) waited out the whole move in a hand-in's foreground - up to 112 s
    // measured 2026-11-27 (T51's scratch timing). With a carry it is the build `make carry`'s launcher would make; a failure stops
    // nothing here: the carry's launcher, or the next start, says why. Every reset of a batch builds (461 T15: a red attempt's
    // rest runs again on the tree reset anew).
    let launcher = tree.join("scripts/gates").join(crate::runner::LAUNCHER);
    if launcher.is_file() {
        let _ = crate::runner::prebuild(&launcher);
    }
    Ok(tree)
}
