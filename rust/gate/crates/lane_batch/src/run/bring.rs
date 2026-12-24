// The lane's tree brought to `origin/main` and its tool built there and, before a batch is formed or resumed, the runner compared
// with that tool ([`outrun`]).

use std::path::{Path, PathBuf};

use serde_json::json;

use super::Lane;

// The seconds between two readings of the lane's tree's gate lock while a killed runner's gate still holds it (a GUESS knob: a gate
// runs for minutes, and one reading of the lock and of `/proc` costs nothing).
// PROCESS: GUESS
const GATE_POLL_S: f64 = 1.0;

// The gate of a killed runner is waited out before the lane's tree is brought. A plain `kill` of a runner's pid leaves the rest of
// its process group, so its gate runs on. While a live `make done` holds the tree's gate lock (`l7r_gate_tree::lock::holder`, the
// lock the Makefile's `done` takes), one `gate-wait` line for batch `id` names its pid, and the reset is put off until it ends.
// Such a gate can only be a killed runner's: only the runner gates in the lane's tree, and a landing by hand there holds the tree's
// lock, which a resume waits for first.
//
// Were the tree reset under it, that gate would judge a tree that moves, and the lock would refuse the new runner's own `make
// land`. The gate is waited for and not killed, because it ends by itself within minutes and no output of it is read.
pub fn gate_left(l: &Lane, id: &str, wait_s: f64) -> Result<(), String> {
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
pub fn lane_tree(l: &Lane, id: &str, wait_s: f64) -> Result<Option<(PathBuf, PathBuf)>, String> {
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

// The tree brought to `origin/main` for batch `id` (`builder-tree lane`), nothing built, once no killed runner's gate holds it
// ([`gate_left`]).
pub fn reset(l: &Lane, id: &str) -> Result<PathBuf, String> {
    gate_left(l, id, super::gate_lock::GIT_DIR_WAIT_S)?;
    let brought =
        l7r_gate_task_tree::builder_tree::cli(&["lane".to_owned()], &l.coordinator_tree());
    if brought.code != 0 {
        return Err(format!("lane: batch {id}: {}", brought.stderr.trim()));
    }
    Ok(PathBuf::from(brought.stdout.trim()))
}

// Whether this runner is no longer its tree's build, asked before a batch is formed or resumed. The tree is brought to
// `origin/main` for batch `id`, its tool built and waited for, and that build compared with the runner's own (`L7R_GATE_BUILD` of
// [`Lane::env`]; [`crate::built::tool_moved`]). True where they differ, with [`Lane::moved`] set: the caller forms and runs
// nothing, so that the batch is the next runner's, which is the tree's build. It is asked once a batch, before its `batch` line or
// its resumed attempt, and never at a later attempt's reset, because a halving's state lives in the runner and a batch is served
// whole by one build.
//
// `current` is [`current`]'s reading as the step began. Where it is true nothing is asked: the batch is served by the build that
// was the tools' ref's tip when its step began, as a batch already running is served by the build it began on while that ref moves.
//
// # Errors
//
// The tree could not be brought, or its tool did not build.
pub fn outrun(l: &Lane, id: &str, current: bool) -> Result<bool, String> {
    if current {
        return Ok(false);
    }
    let brought = reset(l, id)?;
    // at the `staged` base the launcher asked is not this tree's, which stands at `origin/main`
    let tree = crate::built::launcher_tree(l.common).unwrap_or(brought);
    let ask = |own: Option<&str>| crate::built::tool_moved_said(l.common, &tree, own, None);
    moved(l, &ask)
}

// [`moved`]'s call: the tool's compare given the runner's own build id, its move or none.
type Ask<'a> = dyn Fn(Option<&str>) -> Result<Option<crate::built::Moved>, String> + 'a;

// [`outrun`]'s comparison, made by `ask` on the runner's own build id (`L7R_GATE_BUILD` of [`Lane::env`]): its answer is kept in
// [`Lane::moved`], and true is returned where the tool moved. A test gives its own `ask`.
fn moved(l: &Lane, ask: &Ask) -> Result<bool, String> {
    let own = (l.env)(l7r_gate_core::build::ENV);
    let moved = ask(own.as_deref())?;
    let is = moved.is_some();
    *l.moved.borrow_mut() = moved;
    Ok(is)
}

// Whether the runner is the tools' ref's build as its step begins: the commit of its build id (`L7R_GATE_BUILD`, built from no
// uncommitted source) is the tip of the ref the tools follow ([`crate::built::tools_ref`]). It is one `rev-parse`, with no tree
// brought and nothing built. The id is the one the runner took last ([`crate::built::own_id`]). A runner handed no id reads as
// current, as [`outrun`]'s comparison reads it as unmoved.
//
// It is read once, at the step's start, and handed to [`outrun`]. A step can take minutes before it reaches [`outrun`], and the
// correctness tier may move `develop` in that time. Compared only there, a runner could find its tool moved at step after step,
// start again each time and never form a batch.
#[must_use]
pub fn current(l: &Lane) -> bool {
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
    let own = &crate::built::own_id(own);
    let id: serde_json::Value = serde_json::from_str(own).unwrap_or_default();
    let clean = id["dirty"]
        .as_object()
        .is_some_and(serde_json::Map::is_empty);
    let commit = crate::built::built_from(own);
    clean && !commit.is_empty() && tip().trim() == commit
}

// The tree brought to `origin/main` for batch `id` ([`reset`]) and its tool built.
pub fn bring(l: &Lane, id: &str) -> Result<PathBuf, String> {
    let tree = reset(l, id)?;
    // The reset moved the tree's sources, so its tool is built here. Where nothing is carried after it, no `make` of the batch runs
    // the launcher, and the next start would wait out the whole build in a hand-in's foreground. With a carry it is the build that
    // `make carry`'s launcher would make. A failure stops nothing here: the carry's launcher, or the next start, says why.
    built_at_reset(&tree, &crate::built::prebuild);
    Ok(tree)
}

// [`bring`]'s build at the reset, made by `prebuild`: the tree's launcher built where it stands. A failure is left to the
// launcher's next caller to say.
fn built_at_reset(tree: &Path, prebuild: &dyn Fn(&Path) -> Result<(), String>) {
    let launcher = tree.join("scripts/gates").join(crate::locks::LAUNCHER);
    if launcher.is_file() {
        let _ = prebuild(&launcher);
    }
}

#[cfg(test)]
mod tests;
