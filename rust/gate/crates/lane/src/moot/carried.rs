//! `make repair-moot R=<id> REASON= BY=<a hand-in's commit>` (477 T166): a round arbiter's repair whose ruling's ROUTE a named
//! hand-in already carried out, closed moot on that hand-in.
//!
//! WHY: the arbiter's continue on ask:lane-484-T09 asked the change's work done another way - 633f54c48c re-applied under 477, not
//! 484 - and 477 T165 (1d5aef458b) did it and was handed in at 06:51:59Z; the lane filed the ruling as repair r359 at 06:54:25Z, after.
//! `make repair-moot` refused it (a continue asking work of the change, [`super::moot`]'s 468 T52 rule) and `make builder-brief`
//! refused it too (fix-up r355 had removed 484 T09 from its tasks.md), so it headed every pick unclosable (ask:r359-unbriefable).
//! A DECISION: the hand-in is named, never searched for - which hand-in carried out a ruling's words is the session's reading, which
//! no rule of the code can make; the arbiter ruled "repair-moot takes a repair whose route a named hand-in on staging carried out,
//! and records that commit".
//!
//! WHAT IT ASKS of `BY`, each refused naming what is missing, nothing written:
//! 1. the entry is the round arbiter's (`why` `arbiter`): any other repair's change is its own evidence ([`super::moot`]);
//! 2. ONE `done` line of the pool's log, a hand-in's (`handed_in`), names a commit `BY` begins (7 characters or more);
//! 3. it is not one of the entry's ejected changes - those were reverted, the ruling's route is the work after;
//! 4. it was handed in after the change's first `eject` line - a hand-in before the eject cannot have carried out a ruling on it;
//! 5. it, or a commit of its patch, stands on `origin/main` or else `staging` (`super::copy_on`).
//!
//! The moot line is [`super::moot`]'s, its `on_main` evidence the hand-in's (`by` `hand-in`), and `carried_by` its commit.

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_shared::builder_queue::repairs;
use serde_json::{json, Value};

use super::{append, copy_on, handed, refuse, short, MAIN, ON_MAIN, ON_STAGING, STAGING};

const USAGE: &str = "repair-moot: make repair-moot R=<repair id, r<n>> REASON=\"<why it is moot, two words or more>\" BY=<the hand-in's commit, 7 characters or more>\n";
/// The shortest commit prefix `BY` may give: git's own default abbreviation, so a short hash a log prints is taken as it stands.
/// PROCESS: NONE
const PREFIX: usize = 7;

/// The `done` lines of `pool` a hand-in wrote whose commit begins `by`.
fn hand_ins<'a>(pool: &'a [Value], by: &str) -> Vec<&'a Value> {
    pool.iter()
        .filter(|l| l["event"] == "done" && l["handed_in"] == true)
        .filter(|l| l["commit"].as_str().is_some_and(|c| c.starts_with(by)))
        .collect()
}

/// The first `eject` line's time of any of `changes` in the lane's log under `common`, empty where none.
fn ejected_at(common: &Path, changes: &[String]) -> String {
    l7r_shared::lane_log::lines_of(
        &common
            .join(l7r_shared::lane_wake::DIR)
            .join(l7r_shared::lane_wake::FILE),
    )
    .iter()
    .filter(|l| l["event"] == "eject")
    .filter(|l| {
        l["change"]
            .as_str()
            .is_some_and(|c| changes.iter().any(|x| x == c))
    })
    .filter_map(|l| l["utc"].as_str())
    .min()
    .unwrap_or_default()
    .to_owned()
}

/// `make repair-moot BY=`: the arbiter's repair `id` of the lane under `common` answered moot on `reason` at `now`, its ruling's
/// route carried out by the hand-in `by` (the module's doc).
#[must_use]
pub fn moot_by(
    common: &Path,
    id: Option<&str>,
    reason: Option<&str>,
    by: &str,
    now: &str,
) -> Reply {
    let id = id.map(str::trim).unwrap_or_default();
    let reason = reason.map(str::trim).unwrap_or_default();
    let by = by.trim();
    if id.is_empty() || !l7r_shared::escape::enough(reason) || by.len() < PREFIX {
        return refuse(USAGE.to_owned(), 2);
    }
    let Some(entry) = crate::repairs::read(common)
        .into_iter()
        .find(|e| e["repair"] == id)
    else {
        return refuse(
            format!(
                "repair-moot: no repair entry {id} in {} - make lane lists the open ones\n",
                crate::repairs::path(common).display()
            ),
            1,
        );
    };
    if entry["why"] != "arbiter" {
        return refuse(format!("repair-moot: BY= closes only the round arbiter's repair, and {id} is not one - make repair-moot R={id} REASON= alone asks its change's own evidence\n"), 1);
    }
    let Some(r) = repairs::open(common).into_iter().find(|r| r.id == id) else {
        return refuse(format!("repair-moot: {id} is not open (answered, superseded, landed, or not yet ejected) - nothing to close\n"), 1);
    };
    let pool = l7r_shared::lane_log::lines_of(&common.join(l7r_shared::builder_queue::LOG));
    let found = hand_ins(&pool, by);
    let [done] = found.as_slice() else {
        return refuse(format!("repair-moot: {} hand-in done lines of {} name a commit beginning {by} - BY= names the one commit make builder-done printed\n", found.len(), common.join(l7r_shared::builder_queue::LOG).display()), 1);
    };
    let commit = done["commit"].as_str().unwrap_or_default();
    let detail = done["detail"].as_str().unwrap_or_default();
    if r.changes.iter().any(|c| c == commit) {
        return refuse(format!("repair-moot: {} is {id}'s ejected change itself - BY= names the later hand-in that carried out the ruling's route\n", short(commit)), 1);
    }
    let handed_at = done["utc"].as_str().unwrap_or_default();
    let ejected = ejected_at(common, &r.changes);
    if handed_at <= ejected.as_str() {
        return refuse(format!("repair-moot: {} ({detail}) was handed in at {handed_at}, not after {id}'s change was ejected at {ejected} - it cannot have carried out a ruling on it\n", short(commit)), 1);
    }
    let Some((copy, on)) = [(MAIN, ON_MAIN), (STAGING, ON_STAGING)]
        .into_iter()
        .find_map(|(rev, name)| copy_on(common, commit, rev).map(|c| (c, name)))
    else {
        return refuse(format!("repair-moot: {} ({detail}) is not on {ON_MAIN} nor {ON_STAGING} as the repository last fetched it - its landing first\n", short(commit)), 1);
    };
    let tasks = handed(common, &r);
    let evidence =
        json!({"change": commit, "copy": copy, "on": on, "by": "hand-in", "detail": detail});
    let line = json!({"utc": now, "event": l7r_shared::lane_log::MOOT, "repair_of": id, "moot": reason, "detail": format!("{} {}", r.key, r.tasks.join(",")), "changes": r.changes, "on_main": [evidence], "carried_by": commit, "handed": tasks});
    let file = match append(common, &line) {
        Ok(f) => f,
        Err(e) => return refuse(e, 1),
    };
    let ticks = if tasks.is_empty() {
        String::new()
    } else {
        format!(" - make tick now takes its tasks: {}", tasks.join("; "))
    };
    Reply {
        stdout: format!(
            "repair-moot: {id} answered moot, its ruling's route carried out by {detail} ({} on {on}), a moot line of {}{ticks}\n",
            short(commit),
            file.display()
        ),
        stderr: String::new(),
        code: 0,
    }
}

#[cfg(test)]
mod tests;
