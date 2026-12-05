//! `l7r-gate lane segment` (470 T124; the GM 2026-12-05: builders and the lane run as separate processes, so the session cannot see
//! at a glance what runs): ONE short line for the status line's project segment (`scripts/statusline-segment`, run by the user-level
//! `usage_cap.py` every 15 s in each tree) - e.g. `b 2 · tier promoting 3 · lane lane-198 review 6 +2`:
//!
//! - `b <n>`: the builders' trees held in the pool's registry (the reserved trees apart), the session's and the lane runner's alike;
//! - `tier <state> [<n>]`: the correctness tier's last snapshot - `promoting` while it runs, `red` on its red run, `idle` once develop
//!   moved or before any, `stopped` where its runner's `stop` line came after a snapshot with none of these and no `start` since
//!   (470 T126) - and the hand-ins on `staging` not yet on `develop`;
//! - `lane <batch> <state> <size> [+<n>]` while a batch is open, its state the lane log's one mapping (`l7r_shared::lane_log::state_of`)
//!   in a word (`review` while its tier review is owed) - and `+<n>` the hand-ins on `develop`, not yet on
//!   `origin/main`, outside it; else `lane idle [<n>]`, or `lane held [<n>]` under `make lane-hold`.
//!
//! FROM FILES AND REFS ALONE (the task line: no make, no cargo, no network; the coordinator: never `ps`): the registry, the lane's log
//! read from its end, and two `git for-each-ref`. A HAND-IN is a task branch or done ref (`make lane`'s own refs) whose
//! tip a tier holds and the next does not - a builder in flight's task branch, still at its registry `base`, is none. DELIBERATE
//! DEVIATION from `make lane`'s reading of the pool's log (1.4 s, too slow for a line refreshed every 15 s): the counts are the refs',
//! so a hand-in `make lane` reads superseded still counts here while its ref stands. Outside any repository it prints nothing.
//! Neither runner's liveness is read (it is `/proc`'s; `make lane-wait` says a dead runner).

use std::collections::BTreeSet;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_shared::builder_pool;
use l7r_shared::builder_queue::task_refs::{branch_of, TASK_BRANCHES};
use l7r_shared::lane_log::{state_of, BatchState};
use serde_json::Value;

use crate::{hold, log};

/// What joins the line's parts.
pub const SEP: &str = " · ";

/// `l7r-gate lane segment` from `cwd`: the line, or nothing where `cwd` is in no repository git answers for.
#[must_use]
pub fn cli(cwd: &Path) -> Reply {
    let stdout = match crate::lane::common_dir(cwd) {
        Ok(Some(common)) => format!("{}\n", line(&common, cwd)),
        _ => String::new(),
    };
    Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    }
}

/// The line under `common`, its refs read from `cwd`.
#[must_use]
pub fn line(common: &Path, cwd: &Path) -> String {
    let text = std::fs::read_to_string(log::path(common)).unwrap_or_default();
    let lines: Vec<&str> = text.lines().rev().collect();
    let flight = in_flight(common);
    let staged = hand_ins(cwd, "staging", "develop", &flight);
    let developed = hand_ins(cwd, "develop", "refs/remotes/origin/main", &flight);
    [
        builders(common),
        tier(&lines, staged.len()),
        lane(&lines, &developed, hold::standing(common).is_some()),
    ]
    .join(SEP)
}

/// `b <n>`: the builders' trees held.
fn builders(common: &Path) -> String {
    let held = builder_pool::read(common)
        .iter()
        .filter(|t| !t.free())
        .count();
    format!("b {held}")
}

/// Each held tree's task branch at its base: `refs/heads/task/...` and the base, a builder's in flight, never a hand-in.
fn in_flight(common: &Path) -> BTreeSet<(String, String)> {
    builder_pool::read(common)
        .into_iter()
        .filter(|t| !t.free())
        .filter_map(|t| {
            let base = builder_pool::started(common, &t.tree)?.base;
            let tasks: Vec<&str> = t.tasks.iter().map(String::as_str).collect();
            Some((
                format!("refs/heads/{}", branch_of(&t.feature, &tasks)),
                base,
            ))
        })
        .collect()
}

/// The hand-ins `on` holds and `not` does not, by commit: the task branches and done refs so placed, a builder's in flight left out.
fn hand_ins(
    cwd: &Path,
    on: &str,
    not: &str,
    flight: &BTreeSet<(String, String)>,
) -> BTreeSet<String> {
    let merged = format!("--merged={on}");
    let no = format!("--no-merged={not}");
    let said = crate::lane::git(
        cwd,
        &[
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            &merged,
            &no,
            TASK_BRANCHES.trim_end_matches('/'),
            l7r_shared::builder_queue::DONE_REFS.trim_end_matches('/'),
        ],
    )
    .unwrap_or_default();
    said.lines()
        .filter_map(|l| l.split_once(' '))
        .filter(|(r, c)| !flight.contains(&((*r).to_owned(), (*c).to_owned())))
        .map(|(_, c)| c.to_owned())
        .collect()
}

/// `tier <state>[ <n>]` from the lane's log read from its end (`lines`, newest first).
fn tier(lines: &[&str], waiting: usize) -> String {
    let mut own: Vec<Value> = Vec::new();
    let mut state = "idle";
    for l in lines.iter().filter(|l| l.contains("\"tier\":\"check\"")) {
        let Ok(v) = serde_json::from_str::<Value>(l) else {
            continue;
        };
        if v["event"] != "snapshot" {
            own.push(v);
            continue;
        }
        // a prefix's run or move (461 T137's bisection) is not the snapshot's own
        let of = |e: &str| {
            own.iter()
                .find(|x| x["event"] == e && x["id"] == v["id"] && x["prefix"].is_null())
        };
        // f257 (470 T126): the runner's newest `start` or `stop` after the snapshot - a `stop` (`make lane-stop NOW=1`, a tool-moved
        // restart's end) leaves nothing running until the next `start`
        let stopped = own
            .iter()
            .find(|x| x["event"] == "start" || x["event"] == "stop")
            .is_some_and(|x| x["event"] == "stop");
        state = match (of("moved"), of("run")) {
            (Some(_), _) => "idle",
            (None, Some(r)) if r["code"] != 0 => "red",
            _ if stopped => "stopped",
            _ => "promoting",
        };
        break;
    }
    counted(format!("tier {state}"), waiting)
}

/// `lane ...`: the last batch formed, from the lane's log read from its end (`lines`, newest first), and `developed`, the hand-ins
/// on `develop` not on `origin/main`.
fn lane(lines: &[&str], developed: &BTreeSet<String>, held: bool) -> String {
    let mut seen: Vec<Value> = Vec::new();
    for l in lines.iter().filter(|l| l.contains("\"batch\":")) {
        let Ok(v) = serde_json::from_str::<Value>(l) else {
            continue;
        };
        if v["event"] != "batch" || !v["tier"].is_null() {
            seen.push(v);
            continue;
        }
        let id = v["batch"].as_str().unwrap_or_default();
        let mut own: Vec<Value> = seen.into_iter().filter(|x| x["batch"] == id).collect();
        own.push(v.clone());
        own.reverse();
        let Some(word) = word(&state_of(&own)) else {
            break;
        };
        let changes: Vec<&str> = v["changes"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let outside = developed
            .iter()
            .filter(|c| !changes.contains(&c.as_str()))
            .count();
        let open = format!("lane {id} {word} {}", changes.len());
        return if outside == 0 {
            open
        } else {
            format!("{open} +{outside}")
        };
    }
    let state = if held { "held" } else { "idle" };
    counted(format!("lane {state}"), developed.len())
}

/// An open batch's state in a word; none for one ended.
fn word(state: &BatchState) -> Option<&'static str> {
    Some(match state {
        BatchState::Carrying => "carrying",
        BatchState::Gating(_) => "gating",
        BatchState::Halving => "halving",
        BatchState::Fixing => "fix-up",
        BatchState::Reviewing => "review",
        BatchState::Pushing => "pushing",
        BatchState::Landed | BatchState::Stopped => return None,
    })
}

/// `part` with `n` after it, where any.
fn counted(part: String, n: usize) -> String {
    if n == 0 {
        part
    } else {
        format!("{part} {n}")
    }
}

#[cfg(test)]
mod tests;
