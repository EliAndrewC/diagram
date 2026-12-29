// The builder count bounds the trees held: a handout that would give a tree to tasks holding none is refused while the builders' trees
// held are at or past the count (`env.builders`: the recorded count lowered to the one the sampler stepped to). A repair or fix-up the
// lane owes ([`owed`]), or a task that builds its feature's open tooling fix, takes the next tree past it
// (`handout::passes`). A tree the tasks already hold is handed back whatever the count, so a step down is a builder fewer from the next
// handout, never a builder stopped.
//
// Why trees held: every reading that steps the count (memory, process slots, host io, another container, the build-slot waits) is of a
// load that builders at work add to, and a builder at work is a tree held. It compiles when it will, so the handout is the one place to
// say no without stopping work. The pool's cap does not do this: it reads the recorded count and refuses only a new tree, so a free
// warm tree would go out whatever the step.
//
// The builders the lane's runners start stand outside the count: such a brief (`env.lane_agent`) is never refused for it, and the tree
// it then holds is not counted. A builder's start and its work between compiles are light, and its compiles and tests take the build
// slots, so a busy machine holds it at its first compile; held at its start instead, a fix-up would wait for an ordinary builder's
// hand-in, and the lane with it. A close-out's fix round (`env.close_out`) passes the count too.
//
// There is no escape word: the count steps back up by itself as its readings allow (`make sampler` shows them), a hand-in frees a tree,
// and `make builders-set` changes the recorded count. Each refusal at this count is a `count-refused` line of the pool's log; one at the
// light trees' own count ([`light_refusal`]) is not logged.

use std::fmt::Write as _;
use std::path::Path;

use karo_queue::builder_queue::{light, repairs};
use karo_queue::handout;
use karo_text::builder_pool::Tree;
use serde_json::json;

use super::{log_in, refused, Env};
use crate::Reply;

// The trees the count bounds, of `trees` under `common`: not free, not reserved, not light, not held by a builder the lane's runners
// started (`repairs::runner_held`), and not held idle (`handout::idle`: its run-list builder ended, no brief since, no launched builder
// alive under `proc`). `make builder-next` counts them too.
// PROCESS: MEASURED_MAX_BUILDERS.light_counted_apart
// PROCESS: MEASURED_MAX_BUILDERS.idle_hold_uncounted
// PROCESS: MEASURED_MAX_BUILDERS.repair_tree_uncounted
#[must_use]
pub fn held<'a>(common: &Path, proc: &Path, trees: &'a [Tree]) -> Vec<&'a Tree> {
    let theirs = repairs::runner_held(common, trees);
    let idle = handout::idle::held_idle_in(common, proc, trees);
    let left = handout::idle::outside::trees(common, proc);
    trees
        .iter()
        .filter(|t| !t.light()) // a light builder's is no place of the Rust count's
        .filter(|t| !t.free() && !t.reserved() && !theirs.iter().any(|r| r.tree == t.tree))
        .filter(|t| !idle.iter().any(|(i, _)| i.tree == t.tree))
        .filter(|t| !left.contains(&t.tree)) // left by work outside the designated set
        .collect()
}

// The repairs the lane owes a tree now. It stands in the queue crate so the pool-idle Stop reads the same list as the count.
pub use karo_queue::handout::owed;

// The refusal of a light tree while the light trees at work in `trees` reach their own count, the setting `builders-light`: asked of every light
// handout, the lane's runner's too, since nothing else bounds the set. What passes the Rust count by `handout::passes` passes this one,
// and so does a close-out's fix round.
// PROCESS: MEASURED_MAX_BUILDERS.light_counted_apart
pub(super) fn light_refusal(
    env: &Env,
    common: &Path,
    trees: &[Tree],
    tasks: &[String],
    feature: &str,
) -> Option<Reply> {
    let held = light::held(common, &env.proc, trees);
    let lights = env.lights;
    let own = || {
        let holding: Vec<Tree> = held.iter().map(|t| (*t).clone()).collect();
        env.close_out || handout::passes(common, || owed(common, &holding), feature, tasks)
    };
    if !handout::counted(held.len(), lights, own) {
        return None;
    }
    let holders: Vec<String> = held.iter().map(|t| t.holder()).collect();
    Some(refused(format!(
        "builder-tree: refused - no light tree handed out: {} light builders' trees are held ({}), at or past their count of {lights} (builders-light, make tiers): ask again once one hands in (make builder-done frees its tree)\n",
        held.len(),
        holders.join("; ")
    )))
}

// The refusal of a new tree for `tasks` of `feature` while the builders' trees held in `trees` are at `env.builders` or past it and the
// tasks do not pass the count (`handout::passes`); none otherwise, and none for the lane's runner's own brief or a close-out's.
// `common` is the pool's git common directory.
// PROCESS: MEASURED_MAX_BUILDERS.refused_at_count
#[must_use]
pub fn refusal(
    env: &Env,
    common: &Path,
    trees: &[Tree],
    tasks: &[String],
    feature: &str,
) -> Option<Reply> {
    if env.lane_agent || env.close_out {
        return None;
    }
    let held = held(common, &env.proc, trees);
    // the handout's one decision, the pool-idle Stop's too
    let own = || {
        let holding: Vec<Tree> = held.iter().map(|t| (*t).clone()).collect();
        handout::passes(common, || owed(common, &holding), feature, tasks)
    };
    if !handout::counted(held.len(), env.builders, own) {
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
    why.push_str("builder-tree: ask again once a builder hands in (make builder-done frees its tree); a repair or fix-up the lane owes takes a tree past the count (470 T28) - make builder-next names it, and make sampler shows the readings that step the count back up; no variable raises the count\n");
    if !tasks.is_empty() {
        let _ = writeln!(
            why,
            "To put {holder} first of all for the next free place: make prioritize T={} F={feature}",
            tasks.join(",")
        );
    }
    Some(refused(why))
}
