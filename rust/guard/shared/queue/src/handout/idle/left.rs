// A tree that nobody is left to finish: its run-list builder ended in it, briefed on the task itself. A repair of that task takes the tree up
// with its work (`rust/gate/crates/task_tree/src/builder_tree/rehand.rs`).

use std::path::Path;

use serde_json::Value;

use karo_lane::repair_type::Repair;
use karo_lane_facts::launched::Launch;
use karo_text::builder_pool::Tree;

use super::{at_work, by_run_list, last_end, logs, Lines};

// Whether the held tree `t` stands as its last builder left it: that builder the run list's, briefed there on the task itself, and ended.
// The runner has logged its end, no brief of the tree was made since, its last brief is no hand's and names no repair, and no builder is
// alive in it by `proc`. Then nobody is left to hand in or let go what the tree holds. An end whose restart is under review counts here: a
// restart's brief names no repair, so it is refused while a repair of the task is open, and only such a repair asks this.
// PROCESS: REPAIR_TREE_AT_ITS_REF.taken_up_in_place
#[must_use]
pub fn left_by_run_list(common: &Path, proc: &Path, t: &Tree) -> bool {
    let (lane, pool) = logs(common);
    let lines = Lines::of(&lane, &pool);
    let on = lines.on(&t.tree.display().to_string()).1;
    let last = on.iter().rev().find(|l| l["event"] == "brief");
    let record = karo_lane_facts::launched::path(common);
    last.is_some_and(|l| l["repair"].as_str().is_none_or(str::is_empty))
        && by_run_list(&lines, t)
        && last_end(&lines, t).is_some()
        && karo_lane_facts::launched::working(&record, proc, &t.tree).is_none()
        && !at_work::dirs(proc).iter().any(|d| d.starts_with(&t.tree))
}

// The tree held for one of repair `r`'s tasks whose last brief is for something other than `r`: the builder there works on the task itself,
// or on another repair of it, and `r` waits until it is taken up. None where no tree is held, or its last brief names `r`.
#[must_use]
pub fn waits_behind(common: &Path, r: &Repair) -> Option<Tree> {
    let t = held_for(common, r)?;
    let (_, pool) = logs(common);
    let last = last_brief(&pool, &t)?;
    (last["repair"] != r.id.as_str()).then_some(t)
}

// The run list's builder at work by `proc` in the tree held for one of repair `r`'s tasks, briefed there on the task itself: the one builder
// that can take `r` up in place while it works. With that tree.
// PROCESS: REPAIR_TREE_AT_ITS_REF.told_at_next_call
#[must_use]
pub fn can_take_up(common: &Path, proc: &Path, r: &Repair) -> Option<(Tree, Launch)> {
    let t = held_for(common, r)?;
    let (lane, pool) = logs(common);
    let last = last_brief(&pool, &t)?;
    let plain = last["repair"].as_str().is_none_or(str::is_empty);
    let theirs = plain && by_run_list(&Lines::of(&lane, &pool), &t);
    let record = karo_lane_facts::launched::path(common);
    let at_work = karo_lane_facts::launched::working(&record, proc, &t.tree);
    at_work.filter(|_| theirs).map(|l| (t, l))
}

// The pool tree held for one of repair `r`'s tasks.
fn held_for(common: &Path, r: &Repair) -> Option<Tree> {
    let ours = |t: &Tree| t.feature == r.key && t.tasks.iter().any(|x| r.tasks.contains(x));
    let pool = karo_text::builder_pool::read(common);
    pool.into_iter().find(|t| !t.free() && ours(t))
}

// The last brief of the tree `t` in the pool's log `pool`.
fn last_brief<'a>(pool: &'a [Value], t: &Tree) -> Option<&'a Value> {
    let tree = t.tree.display().to_string();
    let of = |l: &&Value| l["event"] == "brief" && l["tree"] == tree.as_str();
    pool.iter().rfind(of)
}

#[cfg(test)]
mod tests;
