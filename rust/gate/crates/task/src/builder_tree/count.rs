//! THE STEPPED COUNT BOUNDS THE TREES HELD (470 T66): a handout that would give a tree to tasks holding none is refused while the
//! builders' trees held (the reserved ones not counted) are at or past the builder count the handout reads (`env.builders`:
//! `l7r_shared::builder_queue::builders`, the recorded count lowered to the sampler's stepped one, `L7R_BUILDERS` over both) -
//! unless the tasks are a repair or fix-up the lane owes ([`owed`]: `repairs::offer`'s ready entries, as 470 T28's yield reads
//! them, and those the lane's runner owns), which takes the next tree past the count. A tree the tasks already hold is handed back
//! as ever, and a builder already in flight keeps its tree: a step down is a builder fewer from the next handout, never a builder
//! stopped.
//!
//! WHAT IT BOUNDS, AND WHY TREES HELD: every reading that steps the count (memory, process slots, host io, another container, the
//! build-slot waits) is caused by builders at work, and a builder at work is a tree held - a held tree's builder compiles when it
//! will, and only the handout is a place to say no without stopping work. Builds running are bounded already where they start, by
//! the build slots and the memory line (470 T25, T38). So the count is a count of trees held, as `make builder-next`'s "N of M
//! builders in flight" and the Stop guard's idle rule (`builder_queue::idle`) read it; until 470 T66 the handout alone did not:
//! it refused only a NEW tree past the pool's cap (the recorded count, unlowered), so a free warm tree went out whatever the
//! step. MEASURED (2026-12-01..02, 478 takes, `dev/measurements/2026-12-02/470-t66-held-vs-count/`): 325 takes (68%) found the
//! trees held at or past the count the handout read - 150 ordinary, 137 on `SCHED_OK`, 34 repairs or fix-ups - and at a count
//! of 2 the pool held 3.90 trees time-weighted; no tree stayed held past its hand-in.
//!
//! THE LANE'S RUNNERS' OWN BUILDERS STAND OUTSIDE THE COUNT (468 T219; the GM 2026-12-05: the builder's start and non-compile work
//! are light, its CPU and RAM go to compiles and tests that are already rationed): a fix-up or repair builder the lane's runner or
//! the correctness tier's runner starts (its brief run under `L7R_LANE_AGENT`, `env.lane_agent`) is never refused for the count,
//! and the tree it then holds ([`held`] passes over `repairs::runner_held`'s) is no builder's place of the count's. It still meets
//! the memory line like any handout (`memuse.rs`), and its compiles and tests take the build slots, so a busy machine holds it at
//! its first compile, not at its start. WHY: a fix-up the runner briefs on a full pool waited for an ordinary builder's hand-in,
//! and the lane with it.
//!
//! No escape: the count steps back up by itself as its readings allow (`make sampler` shows them), a hand-in frees a tree, and
//! `make builders-set` is the recorded count's own door. Each refusal is a `count-refused` line of the pool's log.

use std::fmt::Write as _;
use std::path::Path;

use l7r_shared::builder_pool::Tree;
use l7r_shared::builder_queue::repairs::{self, Repair};
use serde_json::json;

use super::{log_in, refused, Env};
use crate::Reply;

/// The builders' trees held in `trees` under `common`: not free, not reserved, not a tree the lane's runners' own builders hold
/// (`repairs::runner_held`, 468 T219) - the trees the handout's bound counts (and `make builder-next`'s at-the-count line, 470 T67).
pub(crate) fn held<'a>(common: &Path, trees: &'a [Tree]) -> Vec<&'a Tree> {
    let theirs = repairs::runner_held(common, trees);
    trees
        .iter()
        .filter(|t| !t.free() && !t.reserved() && !theirs.iter().any(|r| r.tree == t.tree))
        .collect()
}

/// THE REPAIRS THE LANE OWES A TREE NOW under `common`, `held` the trees not free: `repairs::offer`'s ready entries, then each
/// entry it passes over only as the lane's runner's (`repairs::runner_owned`, 468 T141) that no tree in `held` holds - the runner
/// briefs it, at its gate's end for a fix-up filed early, and that brief takes its tree here (468 T155). WHY: a fix-up filed early
/// is written `owed` moved and deferred, so the queue passed it over and the count read it as no repair: at lane-168's gate's end
/// (2026-12-05 01:54:11Z, 2 trees held, 2 builders) the runner's own brief of r218 was count-refused, its owed line fell to the
/// session, and the fix-up was briefed only at 02:00:52Z, once a tree freed. The memory line's yield reads the same (470 T28).
/// A repair the offer passes over as held (`make pool-hold TASKS=r<n>`), set aside by a remembered `SCHED_OK` or waiting on a
/// tooling fix (468 T163, `repairs::set_aside`) is owed nothing here: on 2026-12-05 the room kept for r224, which could not be worked,
/// refused every other tree.
pub(super) fn owed(common: &Path, held: &[Tree]) -> Vec<Repair> {
    let offer = repairs::offer(common, held);
    let runners = repairs::runner_owned(common);
    let holds = |r: &Repair| {
        held.iter()
            .any(|t| t.feature == r.key && t.tasks.iter().any(|x| r.tasks.contains(x)))
    };
    let mut owed = offer.ready;
    owed.extend(
        offer
            .passed
            .into_iter()
            .map(|(r, _)| r)
            .filter(|r| runners.contains(&r.id) && !holds(r)),
    );
    owed
}

/// The refusal of a new tree for `tasks` of `feature` while the builders' trees held in `trees` are at `env.builders` or past it
/// and the tasks are no repair the lane owes (the module's note); none otherwise, and none for the lane's runner's own brief
/// (`env.lane_agent`, 468 T219). `common` is the pool's git common directory.
pub(super) fn refusal(
    env: &Env,
    common: &Path,
    trees: &[Tree],
    tasks: &[String],
    feature: &str,
) -> Option<Reply> {
    if env.lane_agent {
        return None;
    }
    let held = held(common, trees);
    if held.len() < env.builders {
        return None;
    }
    let holding: Vec<Tree> = held.iter().map(|t| (*t).clone()).collect();
    if owed(common, &holding)
        .iter()
        .any(|r| r.key == feature && tasks.iter().any(|t| r.tasks.contains(t)))
    {
        return None;
    }
    let holder = format!("{feature} {}", tasks.join(","));
    log_in(
        common,
        &json!({"utc": env.now, "event": "count-refused", "detail": holder.trim(), "held": held.len(), "builders": env.builders}),
    );
    let mut why = format!(
        "builder-tree: refused - no tree handed out: {} builders' trees are held, at or past the builder count of {} (the recorded count lowered to the sampler's stepped one while its readings hold it down; 470 T66):\n",
        held.len(),
        env.builders
    );
    for t in &held {
        let _ = writeln!(
            why,
            "  {}  held by {} since {}",
            t.tree.display(),
            t.holder(),
            t.since
        );
    }
    why.push_str("builder-tree: ask again once a builder hands in (make builder-done frees its tree); a repair or fix-up the lane owes takes a tree past the count (470 T28) - make builder-next names it, and make sampler shows the readings that step the count back up\n");
    Some(refused(why))
}
