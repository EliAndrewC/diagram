// A landing of several features. The lane's batch is everything waiting, whatever its feature, so a landing is a list of groups:
// a feature's spec directory and the tasks of it that land. `make land F="461 462" T="461:T01 462:T01 461:T02"` names each task
// `<feature>:<task>` as `F=` names the feature; one feature is one group, its tasks plain (`F=461 T="T01 T02"`).
//
// The gate, the claims wait and the push run once, over the whole delta, which does not know features. A group has its own tick
// checks and their rows, its ledger rows, its carried claims findings and its hold. Inside, a group's tasks are plain ids. A task
// is qualified only where a line names it to a reader that must tell two features' `T01` apart: the first pass's rows and the
// hold's clause, which the lane's attribution reads (`lane_base/src/attribute.rs`), and the landing's own lines.
//
// The push names one feature in `SPECIFY_FEATURE` and `KARO_LAND_TICKS`, which can hold no more: the primary group's, the first
// the first pass ruled ready beside another started task ([`super::ready`]), else the first. The other groups' tasks need no
// naming there, since a box ticked by its hand-in holds nothing. The ready ruling is told for every group, or a second ready
// group would be held out of the push: `KARO_LAND_READY` names the primary group's tasks by their plain ids and each other group's
// as `<its spec directory's name>:<task>`, which the push's hold reads for that feature.
// PROCESS: LANDING_TAKES_FINISHED_WORK.ready_beside

use std::path::{Path, PathBuf};

// One feature's part of a landing: its spec directory, the tasks of it that land (plain ids), and what qualifies them in a line -
// `462:` in a landing of several features, nothing in a landing of one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub d: PathBuf,
    pub tasks: Vec<String>,
    pub prefix: String,
}

impl Group {
    // The one group of a one-feature landing.
    pub fn one(d: &Path, tasks: &[String]) -> Self {
        Self {
            d: d.to_path_buf(),
            tasks: tasks.to_vec(),
            prefix: String::new(),
        }
    }

    // A task of the group as a line names it.
    pub(super) fn token(&self, task: &str) -> String {
        format!("{}{task}", self.prefix)
    }

    // The group's tasks as a line names them.
    pub fn named(&self) -> Vec<String> {
        self.tasks.iter().map(|t| self.token(t)).collect()
    }
}

// Every task of the landing as its lines name it, in the groups' order.
pub fn named(groups: &[Group]) -> Vec<String> {
    groups.iter().flat_map(Group::named).collect()
}

// The tasks a landing is asked to land, as `landing_tasks` holds them: the first group's by plain id, every later group's as its
// lines name it.
pub fn asked(groups: &[Group]) -> Vec<String> {
    groups[0]
        .tasks
        .iter()
        .cloned()
        .chain(groups[1..].iter().flat_map(Group::named))
        .collect()
}

// Every task of the landing with its feature's directory name: what each group's tick checks are told, so that a round arbiter's
// fix pending on one group's task for another group's ruling is known to be carried for that other group too.
pub fn ticked(groups: &[Group]) -> Vec<karo_gate_reviews::reviews::closing::landing::Ticked> {
    groups
        .iter()
        .flat_map(|g| karo_gate_reviews::reviews::closing::landing::of(&g.d, &g.tasks))
        .collect()
}

// Every task of the landing by its plain id, in the groups' order: what a reader that knows no feature is told (an open handoff's
// task, [`super::writers`]).
pub fn plain(groups: &[Group]) -> Vec<String> {
    groups.iter().flat_map(|g| g.tasks.clone()).collect()
}

// `F=` and `T=` read as groups not yet found in the tree: each feature as `F=` names it with its tasks, in `F=`'s order. One
// feature takes every task as written. Several take `<feature>:<task>` tokens alone, each feature one `F=` names and each `F=`
// feature with a task; else the refusal.
pub fn parse(features: &str, tasks: &[String]) -> Result<Vec<(String, Vec<String>)>, String> {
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

// One feature's landing: every task as written, but a `<feature>:<task>` is that feature's own (`karo_text::names::own`): `F=`'s
// own is read as its plain id, and another feature's - a repair spanning features, `T="T621 464:T82" F=462` - makes a group of
// its own after `F=`'s, so it is looked for in its own tasks.md.
fn one(feature: &str, tasks: &[String]) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = vec![(feature.to_owned(), Vec::new())];
    for token in tasks {
        let (f, t) = karo_text::names::own(feature, token);
        let i = out.iter().position(|(n, _)| n == f).unwrap_or_else(|| {
            out.push((f.to_owned(), Vec::new()));
            out.len() - 1
        });
        out[i].1.push(t.to_owned());
    }
    // `F=`'s group with no task of its own is dropped where another feature's holds one: the landing is then that feature's
    if out.len() > 1 && out[0].1.is_empty() {
        out.remove(0);
    }
    out
}

// The groups of a parsed landing: `prefix` qualifies only where there are several.
pub fn of(parsed: Vec<(String, Vec<String>, PathBuf)>) -> Vec<Group> {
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
pub mod tests;
