// THE LANE'S TREE BROUGHT TO `origin/main` (461 T13's `builder-tree lane`, T54's build at the reset) and, before a batch is formed or
// resumed, the runner compared with the tree's tool (461 T153, [`outrun`]). Out of `run.rs` for its size (461 T153).

use std::path::{Path, PathBuf};

use serde_json::json;

use super::Lane;

// The seconds between two readings of the lane's tree's gate lock while a killed runner's gate still holds it (a GUESS knob: a gate
// runs for minutes, and one reading of the lock and of `/proc` costs nothing).
// PROCESS: GUESS
const GATE_POLL_S: f64 = 1.0;

// THE GATE OF A KILLED RUNNER WAITED OUT (464 T82) before the lane's tree is brought: while a live `make done` holds the tree's gate
// lock (`l7r_gate_tree::lock::holder`, the lock the Makefile's `done` takes), one `gate-wait` line for batch `id`, naming its pid,
// and the reset put off until it ends. Only the runner gates in the lane's tree, and a hand landing there holds the tree's lock,
// which a resume waits for first, so such a gate is a runner's that was killed while its child ran on (a plain `kill` of the
// runner's pid leaves its process group). WHY: batch lane-26 (2026-11-30): the session killed the live runner at 01:27Z mid-way
// through attempt 2, whose `make land` gate ran on to 01:32Z; the restarted runner reset the tree under it, its own `make land` was
// refused (`GATE REFUSED: a make done is already running`), the refusal read as a red placed on no change and bisected, and the old
// gate's lint of a tree moved under it was read as the prefixes' reds. Waited, not killed: the gate ends by itself and no output of
// it is read; the wait is minutes, the cost of a restart mid-attempt.
pub(super) fn gate_left(l: &Lane, id: &str, wait_s: f64) -> Result<(), String> {
    let Some((t, dir)) = lane_tree(l, id, wait_s)? else {
        return Ok(());
    };
    let holder = || l7r_gate_tree::lock::holder(&dir, Path::new("/proc"));
    left(l, id, &t, (&holder, GATE_POLL_S))
}

// [`gate_left`] in the tree `t`, its gate lock's `holder` asked every `poll` seconds.
fn left(
    l: &Lane,
    id: &str,
    t: &Path,
    (holder, poll): (&dyn Fn() -> Option<u64>, f64),
) -> Result<(), String> {
    if let Some(pid) = holder() {
        let tree = t.to_string_lossy();
        l.append("gate-wait", &json!({"batch": id, "pid": pid, "tree": tree}))?;
        // said once, then waited out
        super::gate_lock::gone(holder, poll);
    }
    Ok(())
}

// The lane's tree of the pool and its git directory (asked within `wait_s`), for batch `id`; none where the pool holds no lane tree.
//
// # Errors
//
// The tree's git directory that git could not name.
pub(super) fn lane_tree(
    l: &Lane,
    id: &str,
    wait_s: f64,
) -> Result<Option<(PathBuf, PathBuf)>, String> {
    let Some(t) = l7r_base::builder_pool::read_all(l.common)
        .into_iter()
        .find(l7r_base::builder_pool::Tree::lane)
    else {
        return Ok(None);
    };
    let dir = super::gate_lock::git_dir(&t.tree, wait_s, &|| {
        super::git(&t.tree, &["rev-parse", "--absolute-git-dir"])
    })
    .map_err(|e| {
        format!("lane: batch {id}: {e} - the tree is not brought while a gate may hold it")
    })?;
    Ok(Some((t.tree, dir)))
}

// The tree brought to `origin/main` for batch `id` (T13's `builder-tree lane`), nothing built - once no killed runner's gate holds
// it ([`gate_left`]).
pub(super) fn reset(l: &Lane, id: &str) -> Result<PathBuf, String> {
    gate_left(l, id, super::gate_lock::GIT_DIR_WAIT_S)?;
    let brought =
        l7r_gate_task_tree::builder_tree::cli(&["lane".to_owned()], &l.coordinator_tree());
    if brought.code != 0 {
        return Err(format!("lane: batch {id}: {}", brought.stderr.trim()));
    }
    Ok(PathBuf::from(brought.stdout.trim()))
}

// BEFORE A BATCH IS FORMED OR RESUMED, IS THIS RUNNER STILL ITS TREE'S BUILD (461 T153; `super`'s doc, [`crate::built::tool_moved`])?
// The tree brought to `origin/main` for batch `id`, its tool built and waited for, and that build compared with the runner's own
// (`L7R_GATE_BUILD` of [`Lane::env`]); true where they differ, [`Lane::moved`] set - the caller forms and runs nothing, so the
// batch's rule and its run are the next runner's, the tree's build. Asked once a batch, before its `batch` line or its resumed
// attempt, never at a later attempt's reset: a halving's state lives in the runner, and a batch is served whole by one build.
//
// `current` is [`current`]'s reading as the step began: true asks nothing - the batch is served by the build that was the tools'
// ref's tip when its step began, as a batch already running is served by the build it began on while develop moves under it.
//
// # Errors
//
// The tree could not be brought, or its tool did not build.
pub(super) fn outrun(l: &Lane, id: &str, current: bool) -> Result<bool, String> {
    if current {
        return Ok(false);
    }
    let tree = reset(l, id)?;
    let ask = |own: Option<&str>| crate::built::tool_moved_said(l.common, &tree, own, None);
    moved(l, &ask)
}

// [`moved`]'s call: the tool's compare given the runner's own build id, its move or none.
type Ask<'a> = dyn Fn(Option<&str>) -> Result<Option<crate::built::Moved>, String> + 'a;

// [`outrun`]'s compare, its call `ask` given the runner's own build id (`L7R_GATE_BUILD` of [`Lane::env`]): its answer kept in
// [`Lane::moved`], true where the tool moved (491 T15: the compare is the actor's call, tested on its answers).
fn moved(l: &Lane, ask: &Ask) -> Result<bool, String> {
    let own = (l.env)(l7r_gate_core::build::ENV);
    let moved = ask(own.as_deref())?;
    let is = moved.is_some();
    *l.moved.borrow_mut() = moved;
    Ok(is)
}

// THE RUNNER IS THE TOOLS' REF'S BUILD AS ITS STEP BEGINS (477 T314): the commit of the runner's build id (`L7R_GATE_BUILD`,
// built from no uncommitted source) is the tip of the ref the tools follow ([`crate::built::tools_ref`]: `develop` under the staged
// tiers) - one `rev-parse`, no tree brought and nothing built. Read once, at the step's start, and handed to [`outrun`], which then
// asks no compare. A runner handed no id reads current, as [`outrun`]'s compare reads it unmoved. WHY: on 2026-12-09 from 15:15Z
// to 15:53Z the lane runner (pid 1747620, then 3876584) formed no batch with 18 hand-ins waiting: each step spent 2.9 to 6.5
// minutes before it reached [`outrun`], the correctness tier promoted develop in that time (check-2133 to check-2146), so each
// compare found the tool moved and the runner started again, its step's reading thrown away - six restarts in a row, until
// lane-369 formed at 15:56:17Z in a stretch with no promotion. Asked at the step's start, the window is the seconds between a
// restart and its first step, not a step's minutes.
pub(super) fn current(l: &Lane) -> bool {
    let own = (l.env)(l7r_gate_core::build::ENV);
    let tip = || {
        let (_, rev) = crate::built::tools_ref(l.common);
        super::git(&l.coordinator_tree(), &["rev-parse", "-q", "--verify", rev]).1
    };
    is_tip(own.as_deref(), &tip)
}

// [`current`], `own` the runner's build id and `tip` the tools' ref's commit, read only for a runner handed one.
fn is_tip(own: Option<&str>, tip: &dyn Fn() -> String) -> bool {
    let Some(own) = own.filter(|o| !o.trim().is_empty()) else {
        return true;
    };
    let id: serde_json::Value = serde_json::from_str(own).unwrap_or_default();
    let clean = id["dirty"]
        .as_object()
        .is_some_and(serde_json::Map::is_empty);
    let commit = crate::built::built_from(own);
    clean && !commit.is_empty() && tip().trim() == commit
}

// The tree brought to `origin/main` for batch `id` ([`reset`]) and its tool built.
pub(super) fn bring(l: &Lane, id: &str) -> Result<PathBuf, String> {
    let tree = reset(l, id)?;
    // THE BUILD AT THE RESET (461 T54): the reset moved the tree's sources; where nothing is carried after it, no `make` of the
    // batch runs the launcher, and the next start's build (T51) waited out the whole move in a hand-in's foreground - up to 112 s
    // measured 2026-11-27 (T51's scratch timing). With a carry it is the build `make carry`'s launcher would make; a failure stops
    // nothing here: the carry's launcher, or the next start, says why. Every reset of a batch builds (461 T15: a red attempt's
    // rest runs again on the tree reset anew).
    built_at_reset(&tree, &crate::built::prebuild);
    Ok(tree)
}

// [`bring`]'s build at the reset, its call `prebuild` given (491 T15): the tree's launcher built where it stands, a failure said by
// no one here.
fn built_at_reset(tree: &Path, prebuild: &dyn Fn(&Path) -> Result<(), String>) {
    let launcher = tree.join("scripts/gates").join(crate::locks::LAUNCHER);
    if launcher.is_file() {
        let _ = prebuild(&launcher);
    }
}

#[cfg(test)]
mod tests;
