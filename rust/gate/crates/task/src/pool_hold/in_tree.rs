// A TASK HELD WHILE IT HOLDS A TREE (494 T76): a hold passes the task over for a pick and a resume, and stops no builder already at
// work. 491 T09 was held a minute after its builder took it, and nothing said so or named a command that ends one. So the hold's
// reply names each tree a task just held still holds, and the command: `make run-stop` where the lane's log shows a run-list builder
// of it whose end is unread, what that command stops, else the tree's release, its builder the session's own to stop first.

use std::fmt::Write as _;

use l7r_base::builder_pool::{self, Tree};

use crate::builder_brief::run_held;
use crate::builder_done::briefs;
use crate::builder_tree::Pool;

// The names a hold takes the work in `t` by: the lane repair its last brief names, else each of its tasks.
fn held_by(p: &Pool, t: &Tree) -> Vec<String> {
    let last = briefs(p, &t.tree, &t.holder()).pop();
    if let Some(r) = last.as_ref().and_then(|l| l["repair"].as_str()) {
        return vec![r.to_owned()];
    }
    let tasks = t.tasks.iter();
    tasks.map(|id| format!("{} {id}", t.feature)).collect()
}

// The lines of the hold of `names` just written: one for each tree one of them holds.
pub(super) fn said(p: &Pool, names: &[String]) -> String {
    let mut out = String::new();
    for t in builder_pool::read(&p.common).iter().filter(|t| !t.free()) {
        let Some(name) = held_by(p, t).into_iter().find(|n| names.contains(n)) else {
            continue;
        };
        let tree = t.tree.display().to_string();
        let run = run_held::unended(&p.common, &t.feature, &t.tasks);
        let id = name.split_whitespace().next_back().unwrap_or_default();
        let _ = if run.iter().any(|d| d["builder"] == tree.as_str()) {
            writeln!(out, "pool-hold: {name} holds the tree {tree}, and the hold does not stop its builder: the lane runner's works on to its end and is then not briefed again. To stop it now: make run-stop T={id} F={} REASON=\"<why it is stopped>\"", t.feature)
        } else {
            writeln!(out, "pool-hold: {name} holds the tree {tree}, with no run-list builder of it at work by the lane's log: stop the builder you briefed there, if it still works, then free the tree: make builder-tree-release T={} F={}", t.tasks.join(","), t.feature)
        };
    }
    out
}
