// PROCESS: `POOL_TREES_KEPT_BUSY.designated_short_said`, `POOL_TREES_KEPT_BUSY.designated_for_a_goal`
// THE DESIGNATED WORK RUNNING SHORT, AND A LATER TASK THAT SERVES ITS GOAL, each said once in an `owed` line that wakes the session.
//
// SHORT: fewer of the designated tasks could be started than there are builders, so that places will stand empty as those at work end. It is
// said before one does, once for each set of names (`make designate WORK=`, `ADD=`, `DROP=`, `LAST=`): what comes in by itself, a follow-up or a
// wait, or goes by being done, is no new set, or each end would wake. The line names the tasks that serve the goal and are neither taken nor
// left out. On 2026-12-28 two places of four stood empty with nothing but a `run-places` line on the log.
//
// A LATER TASK: one that serves the goal (`policy::goal`) and was in no list the session was shown. A follow-up of a designated task is in the
// set already and is not named.
//
// Both are read after the sweep's briefs, and only where the sweep wrote a line or a tree stands free ([`said_once::ranking`]).

use std::path::Path;

use karo_lane::pool_hold::designated;
use karo_queue::builder_queue::policy::goal::{open_to, serving, Serving};
use karo_queue::builder_queue::{builders, policy};
use serde_json::{json, Value};

use super::{dry, said_once, WHY};
use crate::{log, moves};

// The moves the two log.
pub const SHORT: &str = "run-short";
pub const SERVES: &str = "run-serves";

// Both lines at `now`, each with its move; `lights` the light count, `keyed` as `crate::offer::runner_pause` takes it, `moved` whether the sweep
// wrote a line. None under a pause that holds the runner.
#[must_use]
pub fn said(common: &Path, now: &str, (lights, keyed): (usize, bool), moved: bool) -> Vec<Value> {
    let Some(d) = designated::read(common) else {
        return Vec::new();
    };
    if crate::offer::runner_pause(common, keyed).is_some() {
        return Vec::new();
    }
    let clone = crate::git::pool_tree(common);
    let Some(r) = said_once::ranking(common, &clone, moved) else {
        return Vec::new();
    };
    let set = policy::designated::standing(&clone).unwrap_or_default();
    let open = d.goal.as_ref().map_or_else(Vec::new, |g| {
        open_to(serving(&clone, &r, &g.words), &set, g)
    });
    let names = d.names.iter().chain(&d.last).cloned();
    let names = names.collect::<Vec<_>>().join(", ");
    let told = log::read(common).iter().any(|l| {
        l["event"] == moves::MOVE && l["move"] == SHORT && l["run"] == *d.utc && l["set"] == *names
    });
    let startable = dry::startable(&r, &clone, common, lights);
    let slots = builders(Some(&clone));
    let mut made = Vec::new();
    // the end of the whole set is said by `super::landing`
    if !told && startable < slots && !set.members.is_empty() {
        let line = format!(
            "lane: the designated work runs short - {startable} task(s) of it can start for {slots} builders, so places will stand empty; {}",
            offered(d.goal.as_ref(), &open)
        );
        let mv = json!({"move": SHORT, "run": d.utc, "set": names, "startable": startable, "builders": slots, "open": open.len()});
        made = super::said(common, now, &json!({"why": WHY, "line": line}), &mv);
    }
    let Some(g) = &d.goal else { return made };
    let later: Vec<&Serving> = open.iter().filter(|s| !g.said.contains(&s.name)).collect();
    if later.is_empty() {
        return made;
    }
    let ids: Vec<String> = later.iter().map(|s| s.name.clone()).collect();
    // written down first: one that cannot be would be named at every sweep
    if designated::said_of_goal(common, &ids).is_ok() && made.is_empty() {
        let each: Vec<String> = later.iter().map(|s| s.said()).collect();
        let line = format!(
            "lane: {} task(s) filed since the goal of the designated work, \"{}\", was listed serve it: {} - make designate ADD=\"<task>\" takes one, LEAVE=\"<task>: <why>\" leaves it out",
            later.len(), g.words, each.join("; ")
        );
        let mv = json!({"move": SERVES, "run": d.utc, "tasks": ids});
        made = super::said(common, now, &json!({"why": WHY, "line": line}), &mv);
    }
    made
}

// What the session could take: the tasks `open` that serve the goal, those that can start first.
fn offered(goal: Option<&designated::Goal>, open: &[Serving]) -> String {
    let Some(g) = goal else {
        return "no goal is named to find more by: make designate GOAL=\"<words>\" prints the open tasks that serve it".to_owned();
    };
    if open.is_empty() {
        return format!(
            "every open task that serves its goal, \"{}\", is taken or left out: make designate lists them, ADD= takes one",
            g.words
        );
    }
    let of = |waits: bool| -> String {
        let names = open.iter().filter(|s| s.waits.is_some() == waits);
        let names: Vec<&str> = names.map(|s| s.name.as_str()).collect();
        if names.is_empty() {
            "none".to_owned()
        } else {
            names.join(", ")
        }
    };
    format!(
        "serving its goal, \"{}\", and not taken: {} can start; {} cannot yet - make designate lists them, ADD=\"<task> ...\" takes, LEAVE=\"<task> ...: <why>\" leaves out",
        g.words, of(false), of(true)
    )
}

#[cfg(test)]
mod tests;
