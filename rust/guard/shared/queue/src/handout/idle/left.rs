// A tree that nobody is left to finish: its run-list builder ended in it, briefed on the task itself. A repair of that task takes the tree up
// with its work (`rust/gate/crates/task_tree/src/builder_tree/rehand.rs`).

use std::path::Path;

use l7r_text::builder_pool::Tree;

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
    let record = l7r_lane_facts::launched::path(common);
    last.is_some_and(|l| l["repair"].as_str().is_none_or(str::is_empty))
        && by_run_list(&lines, t)
        && last_end(&lines, t).is_some()
        && l7r_lane_facts::launched::working(&record, proc, &t.tree).is_none()
        && !at_work::dirs(proc).iter().any(|d| d.starts_with(&t.tree))
}

#[cfg(test)]
mod tests;
