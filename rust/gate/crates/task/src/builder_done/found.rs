// THE HAND-IN'S DOOR IN (moved out of `builder_done.rs` by feature 463 T101, which brought that file past its scale bar):
// `make builder-done`'s arguments checked and the pool tree its tasks hold found.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;

use l7r_base::builder_pool;
use l7r_gate_core::Reply;

use super::{dones, Done, Found, USAGE};
use crate::builder_tree::{self, feature_key, refused, task_list};

// `make builder-done`'s arguments checked and the pool tree its tasks hold found ([`Found`]); the refusal where either fails.
//
// # Errors
// The command's refusal, nothing done: no tasks, feature or subject, a guard reason too short, no repository, no tree held by
// exactly these tasks (a subset of a repair's hold, 468 T202), a task handed in from that tree already, or that tree gone from disk.
pub fn found(args: &[String], cwd: &Path, msg: &str, guard: &str) -> Result<Found, Reply> {
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let tasks = task_list(arg(0));
    let feature = feature_key(arg(1));
    if tasks.is_empty() {
        return Err(refused(USAGE.to_owned()));
    }
    if feature.is_empty() {
        return Err(refused(format!(
            "builder-done: refused - F=<feature> (or SPECIFY_FEATURE) names the feature whose tasks hold the tree\n{USAGE}"
        )));
    }
    // MSG's first line is the subject; a body after a blank line is kept - the Decisions list a review tier past the builder's asks
    // for (461 T171, `land/hand_in/decisions.rs`)
    let (subject, body) = match msg.trim().split_once('\n') {
        Some((subject, rest)) => (subject.trim(), Some(rest)),
        None => (msg.trim(), None),
    };
    let body = match body.map(|b| b.strip_prefix('\n').or_else(|| b.strip_prefix("\r\n"))) {
        None => "",
        Some(Some(body)) => body.trim(),
        Some(None) => "\n",
    };
    if subject.is_empty() || body == "\n" {
        return Err(refused(format!(
            "builder-done: refused - MSG is the commit's subject, one line, then (a body, the Decisions list) a blank line and the body\n{USAGE}"
        )));
    }
    let guard = guard.trim();
    if !guard.is_empty() && !l7r_base::escape::enough(guard) {
        return Err(refused("builder-done: refused - GUARD needs a reason of two words or more: it is the commit's GUARD_EDIT_OK: line\n".to_owned()));
    }
    let p = builder_tree::pool(cwd).map_err(|no| refused(format!("builder-done: {no}\n")))?;
    let trees = trees(&p, &tasks, &feature)?;
    let Some(held) = trees
        .iter()
        .find(|t| builder_tree::holds(t, &tasks, &feature))
    else {
        return Err(refused(format!(
            "builder-done: refused - {feature} {} holds no pool tree (make builder-trees lists them){}\n",
            tasks.join(","),
            super::repair_held::said(&p, &trees, &tasks)
        )));
    };
    let all = |a: &[String]| a.iter().cloned().collect::<BTreeSet<String>>();
    // 468 T202: a repair's builder hands in a subset of its hold, the tree kept for the rest (`Found::rest`)
    let repair = || {
        super::briefs(&p, &held.tree, &held.holder())
            .iter()
            .any(|e| e["repair"].is_string())
    };
    let subset = all(&tasks).is_subset(&all(&held.tasks)) && repair();
    if all(&held.tasks) != all(&tasks) && !subset {
        return Err(refused(format!(
            "builder-done: refused - {} is held by {}: make builder-done T={} F={feature} MSG=...\n",
            held.tree.display(),
            held.holder(),
            held.tasks.join(",")
        )));
    }
    if !held.tree.is_dir() {
        return Err(refused(format!(
            "builder-done: refused - {} is gone from disk: make builder-tree-release T={} F={feature}, then make builder-tree-drop\n",
            held.tree.display(),
            held.tasks.join(",")
        )));
    }
    let handed = handed_in(&p, &held.tree);
    let rest: Vec<String> = held
        .tasks
        .iter()
        .filter(|t| !handed.contains(t))
        .cloned()
        .collect();
    let again: Vec<&String> = tasks.iter().filter(|t| handed.contains(t)).collect();
    if !again.is_empty() {
        return Err(refused(format!(
            "builder-done: refused - {feature} {} was handed in from {} already: hand in the rest, make builder-done T={} F={feature} MSG=...\n",
            again.iter().map(|t| t.as_str()).collect::<Vec<_>>().join(","),
            held.tree.display(),
            rest.join(",")
        )));
    }
    let dones = dones_or_refused(dones(&p.clone))?;
    Ok(Found {
        tree: held.tree.clone(),
        // the asked tasks in the hold's order: the first names a hand-in's own files
        tasks: held
            .tasks
            .iter()
            .filter(|t| tasks.contains(t))
            .cloned()
            .collect(),
        held: held.tasks.clone(),
        rest: rest.into_iter().filter(|t| !tasks.contains(t)).collect(),
        feature,
        subject: subject.to_owned(),
        body: body.to_owned(),
        guard: guard.to_owned(),
        also: super::also::of(body, &held.tasks),
        dones,
        trailer: super::trailer(),
        p,
        spans: RefCell::default(),
    })
}

// The pool's trees, or the refusal of a fix-up's command run in a tree its batch's next fix-up moved on from (497 T48).
fn trees(
    p: &builder_tree::Pool,
    tasks: &[String],
    feature: &str,
) -> Result<Vec<builder_pool::Tree>, Reply> {
    let all = builder_pool::read(&p.common);
    match builder_tree::stopped_merge::moved_on(&p.top, &all, (tasks, feature)) {
        Some(no) => Err(no),
        None => Ok(all),
    }
}

// The tasks handed in from `tree` already, none where a fix-up's merge into `staging` is owed there (497 T48): its `done` line is
// written, and the same command finishes the merge.
fn handed_in(p: &builder_tree::Pool, tree: &Path) -> Vec<String> {
    if builder_tree::stopped_merge::of(tree).is_some() {
        return Vec::new();
    }
    super::pool_log::handed(p, tree)
}

// The done refs' read for [`found`], a failed one the hand-in's refusal (462 T650: never read as no done commit).
pub(super) fn dones_or_refused(read: Result<Vec<Done>, String>) -> Result<Vec<Done>, Reply> {
    read.map_err(|why| refused(format!("builder-done: refused - {why}\n")))
}
