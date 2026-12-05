//! `l7r-gate lane segment` (470 T124; the GM 2026-12-05: builders and the lane run as separate processes, so the session cannot see
//! at a glance what runs): ONE short line for the status line's project segment (`scripts/statusline-segment`, run by the user-level
//! `usage_cap.py` every 15 s in each tree), in the GM's words and shape (470 T127, `docs/process-decisions.md`, "The two stages are
//! PROMOTION and VALIDATION") - e.g. `3 promoting since 11:55, 2 waiting · lane-201 validating 6 since 11:50, 1 waiting`. No builder
//! count (the GM sees builders as subagents), never "tier", a tier number or "b <n>":
//!
//! - PROMOTION (staging -> develop), the correctness runner's last snapshot: `<n> promoting since HH:MM, <m> waiting` while it runs,
//!   `red` or `stopped` in its word's place on its red run or where its runner's `stop` line came after a snapshot with none of these
//!   and no `start` since (470 T126); once develop moved, or before any snapshot, `promotion queue empty` - or
//!   `promotion: <m> waiting` while staging holds changes no snapshot froze yet;
//! - VALIDATION (develop -> main), the last batch formed while it is open: `lane-<n> validating <k> since HH:MM, <j> waiting`, its
//!   stage word in `validating`'s place in review, fix-up or push (`review`, `fix-up`, `pushing`; carrying, gating and halving are
//!   all `validating`), from the lane log's one mapping (`l7r_shared::lane_log::state_of`); else `validation queue empty`,
//!   `validation: <j> waiting`, or `validation held[, <j> waiting]` under `make lane-hold`.
//!
//! HH:MM is the snapshot's or the batch line's `utc` in the machine's local time (`date`; the GM: "11:55 should be obvious"), no
//! date, no am/pm, left out where the line has none; so the line changes only when a count or a start changes, never with a clock.
//!
//! THE COUNTS ARE EACH STAGE'S OWN "CHANGES" (the task line): PROMOTION counts as the correctness runner does (`snapshot.rs`'s
//! `chain`), the first-parent chain - `<n>` the snapshot line's `changes` (`develop`..S), `<m>` `git rev-list --first-parent S..staging`
//! (`develop..staging` once develop moved or before any snapshot): a builder's hand-in is one commit, and a `make file-staged` filing,
//! a merge that took main into staging (its side's commits none) and an ejection's revert are one change each, as the snapshot
//! counts them. VALIDATION counts hand-ins alone, as the batch does (`runner/run/snapshot.rs`, step 1): `<k>` the batch line's
//! `changes`, `<j>` the hand-ins on `develop` not on `origin/main` outside it - filings, take-main merges, ejection reverts and the
//! batch's review-only integrate repairs are none. A HAND-IN here is a task branch or done ref (`make lane`'s own refs) whose tip
//! develop holds and `origin/main` does not - a builder in flight's task branch, still at its registry `base`, is none.
//! DELIBERATE DEVIATION from `make lane`'s reading of the pool's log (1.4 s, too slow for a line refreshed every 15 s): `<j>` is the
//! refs', so a hand-in `make lane` reads superseded still counts here while its ref stands.
//!
//! FROM FILES AND REFS ALONE (no make, no cargo, no network; the coordinator: never `ps`): the registry, the lane's log read from its
//! end, one `git for-each-ref` and one `git rev-list --count`, and `date` for each start shown. Outside any repository it prints
//! nothing. Neither runner's liveness is read (it is `/proc`'s; `make lane-wait` says a dead runner).

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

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
    let developed = hand_ins(
        cwd,
        "develop",
        "refs/remotes/origin/main",
        &in_flight(common),
    );
    [
        promotion(&lines, cwd),
        validation(&lines, &developed, hold::standing(common).is_some()),
    ]
    .join(SEP)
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

/// Staging's changes after `from`, as the correctness runner counts them: its first-parent chain; none where either is missing.
fn staged_after(cwd: &Path, from: &str) -> usize {
    crate::lane::git(
        cwd,
        &[
            "rev-list",
            "--first-parent",
            "--count",
            &format!("{from}..staging"),
        ],
    )
    .and_then(|n| n.trim().parse().ok())
    .unwrap_or(0)
}

/// ` since HH:MM`: a log line's `utc` in local time ([`clock`]), or nothing where it has none `date` reads.
fn since(v: &Value) -> String {
    v["utc"]
        .as_str()
        .and_then(|t| clock(t, None))
        .map(|t| format!(" since {t}"))
        .unwrap_or_default()
}

/// `utc`'s HH:MM in the machine's local time (the standard library reads no time zone, so `date` answers, as `reviews::local_time`
/// asks it), or in `zone` where one is given (a test's `TZ`); none where `date` did not read it.
fn clock(utc: &str, zone: Option<&str>) -> Option<String> {
    let mut c = Command::new("date");
    c.args(["-d", utc, "+%H:%M"]);
    if let Some(z) = zone {
        c.env("TZ", z);
    }
    let done = l7r_shared::spawn::output(&mut c).ok()?;
    let said = String::from_utf8_lossy(&done.stdout).trim().to_owned();
    (done.status.success() && !said.is_empty()).then_some(said)
}

/// PROMOTION (staging -> develop) from the lane's log read from its end (`lines`, newest first).
fn promotion(lines: &[&str], cwd: &Path) -> String {
    let mut own: Vec<Value> = Vec::new();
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
        let word = match (of("moved"), of("run")) {
            (Some(_), _) => break,
            (None, Some(r)) if r["code"] != 0 => "red",
            _ if stopped => "stopped",
            _ => "promoting",
        };
        let n = v["changes"].as_array().map_or(0, Vec::len);
        let waiting = staged_after(cwd, v["snapshot"].as_str().unwrap_or("develop"));
        return format!("{n} {word}{}, {waiting} waiting", since(&v));
    }
    match staged_after(cwd, "develop") {
        0 => "promotion queue empty".to_owned(),
        m => format!("promotion: {m} waiting"),
    }
}

/// VALIDATION (develop -> main): the last batch formed, from the lane's log read from its end (`lines`, newest first), and
/// `developed`, the hand-ins on `develop` not on `origin/main`.
fn validation(lines: &[&str], developed: &BTreeSet<String>, held: bool) -> String {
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
        return format!(
            "{id} {word} {}{}, {outside} waiting",
            changes.len(),
            since(&v)
        );
    }
    match (held, developed.len()) {
        (true, 0) => "validation held".to_owned(),
        (true, j) => format!("validation held, {j} waiting"),
        (false, 0) => "validation queue empty".to_owned(),
        (false, j) => format!("validation: {j} waiting"),
    }
}

/// An open batch's stage in the GM's word (`validating`, or the stage that replaces it); none for one ended.
fn word(state: &BatchState) -> Option<&'static str> {
    Some(match state {
        BatchState::Carrying | BatchState::Gating(_) | BatchState::Halving => "validating",
        BatchState::Fixing => "fix-up",
        BatchState::Reviewing => "review",
        BatchState::Pushing => "pushing",
        BatchState::Landed | BatchState::Stopped => return None,
    })
}

#[cfg(test)]
mod tests;
