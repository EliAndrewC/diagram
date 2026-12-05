//! A LANDING OF SEVERAL FEATURES (feature 461 T101). WHY: the lane's batch is everything waiting, whatever its feature (the GM
//! 2026-11-28: "I would expect the second tier of the landing process to literally just run on everything that has been completed
//! since the last time we landed things"), and `make land` took one `F=`, so an interleaved queue landed in batches of one
//! (2026-11-28T06:17Z: 462, 461, 462 x7, 461 formed five batches). A landing is now a list of GROUPS, a feature's spec directory and
//! the tasks of it that land: `make land F="461 462" T="461:T01 462:T01 461:T02"`, each task named `<feature>:<task>` as `F=` names
//! the feature. One feature is one group, called and answered exactly as before (`F=461 T="T01 T02"`).
//!
//! WHAT IS ONE AND WHAT IS A GROUP'S (`land.rs`): the gate, the claims wait and the push run ONCE, over the whole delta, which is
//! feature-blind. A group's own are its tasks' tick checks and their rows, its ledger rows, its carried claims findings, its hold,
//! its arbiter fixes, its ticks and its tick commit - one commit a feature, in the subject every reader of a landing's commit parses
//! the feature from (`task`'s `closing_split.rs`, `measure`'s `task_time/sized.rs`). Inside, a group's tasks
//! are plain ids; a task is qualified only where a line names it to a reader that must tell two features' `T01` apart - the first
//! pass's rows and the hold's clause, which the lane's attribution reads (`lane/src/attribute.rs`), and the landing's own lines.
//!
//! THE PUSH NAMES ONE FEATURE in `SPECIFY_FEATURE` and `L7R_LAND_TICKS` (one feature's by design: 451 T479, T432,
//! `shared::speckit::holding_for`): the PRIMARY group, the first the first pass ruled ready beside another started task
//! ([`super::ready`]), else the first. By the push every landed task is ticked, and a ticked box holds nothing, so the ticks matter
//! there only to the ready ruling - and THE READY RULING IS TOLD FOR EVERY GROUP: `L7R_LAND_READY` names the primary group's tasks
//! by their plain ids and each other group's as `<its spec directory's name>:<task>`, which the push's hold reads for that
//! feature, so every group ruled ready lands in the one push. WHY (T101's plan review, round 1): a second ready group was first
//! held for the next landing because the variables held one feature's ruling, which left a completed change out of a landing of
//! "everything that has been completed" for the variables' sake alone.

use std::path::{Path, PathBuf};

/// One feature's part of a landing: its spec directory, the tasks of it that land (plain ids), and what qualifies them in a line -
/// `462:` in a landing of several features, nothing in a landing of one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Group {
    pub d: PathBuf,
    pub tasks: Vec<String>,
    pub prefix: String,
}

impl Group {
    /// The one group of a one-feature landing.
    pub(super) fn one(d: &Path, tasks: &[String]) -> Self {
        Self {
            d: d.to_path_buf(),
            tasks: tasks.to_vec(),
            prefix: String::new(),
        }
    }

    /// A task of the group as a line names it.
    pub(super) fn token(&self, task: &str) -> String {
        format!("{}{task}", self.prefix)
    }

    /// The group's tasks as a line names them.
    pub(super) fn named(&self) -> Vec<String> {
        self.tasks.iter().map(|t| self.token(t)).collect()
    }
}

/// Every task of the landing as its lines name it, in the groups' order.
pub(super) fn named(groups: &[Group]) -> Vec<String> {
    groups.iter().flat_map(Group::named).collect()
}

/// The tasks a landing is asked to land, as `landing_tasks` holds them: the first group's by plain id, every later group's as its
/// lines name it.
pub(super) fn asked(groups: &[Group]) -> Vec<String> {
    groups[0]
        .tasks
        .iter()
        .cloned()
        .chain(groups[1..].iter().flat_map(Group::named))
        .collect()
}

/// Every task of the landing qualified by its feature's directory name (468 T167): what each group's tick and fix hold are told, so a
/// round-arbiter tooling fix pending on one group's task for another group's ruling is carried for that other group too.
pub(super) fn ticked(groups: &[Group]) -> Vec<l7r_gate_reviews::reviews::closing::landing::Ticked> {
    groups
        .iter()
        .flat_map(|g| l7r_gate_reviews::reviews::closing::landing::of(&g.d, &g.tasks))
        .collect()
}

/// Every task of the landing by its plain id, in the groups' order: what a reader that knows no feature is told (an open handoff's
/// task, [`super::writers`]).
pub(super) fn plain(groups: &[Group]) -> Vec<String> {
    groups.iter().flat_map(|g| g.tasks.clone()).collect()
}

/// `F=` and `T=` read as groups not yet found in the tree: each feature as `F=` names it with its tasks, in `F=`'s order. One
/// feature takes every task as written. Several take `<feature>:<task>` tokens alone, each feature one `F=` names and each `F=`
/// feature with a task; else the refusal.
pub(super) fn parse(
    features: &str,
    tasks: &[String],
) -> Result<Vec<(String, Vec<String>)>, String> {
    let mut names: Vec<String> = Vec::new();
    for f in super::task_ids(features) {
        if !names.contains(&f) {
            names.push(f);
        }
    }
    if names.len() < 2 {
        return Ok(one(&names.pop().unwrap_or_default(), tasks));
    }
    let form = format!(
        "in a landing of several features each task is <feature>:<task>, the feature as F= names it (make land F=\"{}\" T=\"{}:T01 ...\")",
        names.join(" "),
        names[0]
    );
    let mut out: Vec<(String, Vec<String>)> =
        names.iter().map(|f| (f.clone(), Vec::new())).collect();
    for token in tasks {
        let found = token
            .split_once(':')
            .filter(|(_, t)| !t.is_empty())
            .and_then(|(f, t)| out.iter_mut().find(|(n, _)| n == f).map(|g| (g, t)));
        let Some((group, task)) = found else {
            return Err(format!("land: refused - T= names `{token}`: {form}"));
        };
        if !group.1.iter().any(|t| t == task) {
            group.1.push(task.to_owned());
        }
    }
    if let Some((idle, _)) = out.iter().find(|(_, ts)| ts.is_empty()) {
        return Err(format!(
            "land: refused - F= names {idle} and T= names no task of it: {form}"
        ));
    }
    Ok(out)
}

/// One feature's landing: every task as written, but a `<feature>:<task>` as ITS OWN feature's (464 T129;
/// `l7r_shared::lane_log::own`) - `F=`'s own qualified read as its plain id, another feature's (a repair spanning features, briefed
/// `T=T621,464:T82 F=462` by 464 T111) its own group after `F=`'s, so its tick looks in its own tasks.md. WHY: this took every task as
/// written, so `make land F=462 T="T621 464:T82"` looked for `464:T82` in 462's tasks.md.
fn one(feature: &str, tasks: &[String]) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = vec![(feature.to_owned(), Vec::new())];
    for token in tasks {
        let (f, t) = l7r_shared::lane_log::own(feature, token);
        let i = out.iter().position(|(n, _)| n == f).unwrap_or_else(|| {
            out.push((f.to_owned(), Vec::new()));
            out.len() - 1
        });
        out[i].1.push(t.to_owned());
    }
    // `F=`'s group with no task of its own is dropped where another feature's holds one: the landing is that feature's
    if out.len() > 1 && out[0].1.is_empty() {
        out.remove(0);
    }
    out
}

/// The groups of a parsed landing: `prefix` qualifies only where there are several.
pub(super) fn of(parsed: Vec<(String, Vec<String>, PathBuf)>) -> Vec<Group> {
    let mixed = parsed.len() > 1;
    parsed
        .into_iter()
        .map(|(f, tasks, d)| Group {
            d,
            tasks,
            prefix: if mixed {
                format!("{f}:")
            } else {
                String::new()
            },
        })
        .collect()
}

#[cfg(test)]
mod tests;
