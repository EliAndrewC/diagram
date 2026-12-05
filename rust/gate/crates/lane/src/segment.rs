//! `l7r-gate lane segment` (470 T124; the GM 2026-12-05: builders and the lane run as separate processes, so the session cannot see
//! at a glance what runs): ONE short line for the status line's project segment (`scripts/statusline-segment`, run by the user-level
//! `usage_cap.py` every 15 s in each tree), in the GM's words and shape (470 T127, T129; `docs/process-decisions.md`, "The two stages
//! are PROMOTION and VALIDATION") - e.g. `3 promoting since 11:55 (checking), 2 waiting · 6 validating since 11:50 (gate + review)`.
//! No batch id and no builder count (the GM sees builders as subagents), never "tier", a tier number or "b <n>"; `, <m> waiting`
//! only where m > 0 (the GM: no `0 waiting`):
//!
//! - PROMOTION (staging -> develop), the correctness runner's last snapshot: `<n> promoting since HH:MM (<state>), <m> waiting`, its
//!   state `checking`, `finding the bad commit` (a red's placing or bisection), `rechecking` (the snapshot after an ejection),
//!   `stuck` (a red no change can be ejected for, waiting for staging to move) or `stopped` (its runner's `stop` line, 470 T126)
//!   (`promoting`); once develop moved, or before any snapshot, `promotion queue empty` - or `promotion: <m> waiting` while
//!   staging holds changes no snapshot froze yet;
//! - VALIDATION (develop -> main), the last batch formed while it is open: `<k> validating since HH:MM (<state>), <j> waiting`, its
//!   state what runs - `gate`, `review`, `gate + review`, `fix-up`, `fix-up check`, `rechecking` (the re-run after a fix-up),
//!   `rechecking + fix-up check` - or its end stage, `pushing`, `ejecting` or `splitting` (`validating`); else `validation queue
//!   empty`, `validation: <j> waiting`, or `validation held[, <j> waiting]` under `make lane-hold`.
//!
//! EACH STATE IS READ FROM THE RUNNERS' OWN LOG LINES (the task line: `snapshot`, `run`, `attribute`, `eject`, `batch`, `fixup`,
//! `fixed`, `push`, and the review's `owed`, `beside` and `taken` - the log has no `reviewed` event), never `ps`.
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

/// The waiting count's tail: `, <m> waiting`, nothing where none waits (the GM, 470 T129: no `0 waiting`).
fn waiting(m: usize) -> String {
    if m == 0 {
        String::new()
    } else {
        format!(", {m} waiting")
    }
}

/// Whether `l` is a line of the promotion's: the correctness tier's own, or an `eject` of one of its snapshots (`batch` `check-<n>`,
/// written with no `tier`).
fn promotion_line(l: &str) -> bool {
    l.contains("\"tier\":\"check\"")
        || (l.contains("\"event\":\"eject\"") && l.contains("\"batch\":\"check-"))
}

/// An `eject` line of a correctness tier's snapshot.
fn tier_eject(v: &Value) -> bool {
    v["event"] == "eject" && v["batch"].as_str().is_some_and(|b| b.starts_with("check-"))
}

/// PROMOTION (staging -> develop) from the lane's log read from its end (`lines`, newest first).
fn promotion(lines: &[&str], cwd: &Path) -> String {
    let ours: Vec<Value> = lines
        .iter()
        .filter(|l| promotion_line(l))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect();
    if let Some(at) = ours.iter().position(|v| v["event"] == "snapshot") {
        let v = &ours[at];
        // the ejection a snapshot was cut after: between it and the snapshot before
        let after = ours[at + 1..]
            .iter()
            .take_while(|x| x["event"] != "snapshot")
            .any(tier_eject);
        if let Some(state) = promoting(v, &ours[..at], after) {
            let n = v["changes"].as_array().map_or(0, Vec::len);
            let m = staged_after(cwd, v["snapshot"].as_str().unwrap_or("develop"));
            return format!("{n} promoting{} ({state}){}", since(v), waiting(m));
        }
    }
    match staged_after(cwd, "develop") {
        0 => "promotion queue empty".to_owned(),
        m => format!("promotion: {m} waiting"),
    }
}

/// The state of snapshot `v` from the tier's lines after it (`newer`, newest first), `after` an ejection or not; none once it moved
/// `develop`. Its checks under way `checking` (`rechecking` after an ejection); a red of its own run, or any bisection line of its
/// (`attribute`, `probe`, a prefix's run or move), `finding the bad commit`; an ejection of its `rechecking`, the snapshot again
/// coming; its `owed` line with nothing ejected `stuck` (a red no change can be ejected for: the runner waits for staging to move);
/// and, but where stuck, the runner's own `stop` after the newest `start` `stopped` (470 T126; an arbiter's `stop`, which names the
/// snapshot, is none).
fn promoting(v: &Value, newer: &[Value], after: bool) -> Option<&'static str> {
    let id = &v["id"];
    let mut state = if after { "rechecking" } else { "checking" };
    let mut stopped = false;
    for x in newer.iter().rev() {
        let mine = x["id"] == *id;
        let event = x["event"].as_str().unwrap_or_default();
        match event {
            "moved" if mine && x["prefix"].is_null() => return None,
            "run" if mine && x["prefix"].is_null() && x["code"] != 0 => {
                state = "finding the bad commit"
            }
            "run" | "moved" if mine && x["prefix"].is_string() && state != "rechecking" => {
                state = "finding the bad commit";
            }
            "attribute" | "probe" if mine && state != "rechecking" => {
                state = "finding the bad commit"
            }
            "eject" if x["batch"] == *id => state = "rechecking",
            "owed" if mine && state == "finding the bad commit" => state = "stuck",
            "stop" if x["id"].is_null() && x["batch"].is_null() => stopped = true,
            "start" => stopped = false,
            _ => {}
        }
    }
    Some(if stopped && state != "stuck" {
        "stopped"
    } else {
        state
    })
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
        own.reverse();
        let Some(state) = validating(&own) else {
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
            "{} validating{} ({state}){}",
            changes.len(),
            since(&v),
            waiting(outside)
        );
    }
    match (held, developed.len()) {
        (true, 0) => "validation held".to_owned(),
        (true, j) => format!("validation held, {j} waiting"),
        (false, 0) => "validation queue empty".to_owned(),
        (false, j) => format!("validation: {j} waiting"),
    }
}

/// What of an open batch runs at once, read from its lines in order.
#[derive(Default)]
struct Running {
    gate: bool,
    recheck: bool,
    review: bool,
    fixup: bool,
    check: bool,
    /// An end stage that stands alone: `pushing`, `splitting` or `ejecting`.
    end: Option<&'static str>,
}

/// An open batch's state in the GM's words (470 T129) from its lines after its `batch` line (`own`, oldest first); none for one
/// ended (`landed`, `stop`). What runs at once joined by ` + ` in one order - `gate` or `rechecking`, `review`, `fix-up`,
/// `fix-up check` - else the end stage alone. Read from the runner's own lines (`run::snapshot::review`, `fixup`):
/// - the gate runs from the `batch` line (and `carry`, `again`, a `flaky` run again, and a `taken` line, the landing's gate after a
///   reply), beside an owed review until its `beside` line, and ends at a `run`;
/// - the review from its `owed` line with `review`, the fix-up check from one with `fixup` too, both to a `taken` `review`;
/// - the fix-up from its `fixup` line to its `fixed` line, then `rechecking` (468 T203's re-run after a fix-up, read as the
///   `fixed` line and the run after it) to the next `beside` or `run`;
/// - a green `run` or a `push` `pushing`; a red `run`, an `attribute` or a prefix's `run` (`halve.rs`) `splitting`; an `eject`
///   `ejecting`, each until a line of the others.
///
/// A batch whose lines say nothing runs (none of the above standing) reads `gate`: the runner is between its steps.
fn validating(own: &[Value]) -> Option<String> {
    let mut r = Running {
        gate: true,
        ..Running::default()
    };
    for x in own {
        let event = x["event"].as_str().unwrap_or_default();
        match event {
            "landed" | "stop" => return None,
            "carry" | "again" => (r.gate, r.end) = (true, None),
            "flaky" if x["again"] == true => (r.gate, r.end) = (true, None),
            "taken" if x["why"] == "fixup" => r.fixup = false,
            "taken" => (r.review, r.check, r.gate, r.end) = (false, false, !r.recheck, None),
            "owed" if x[l7r_shared::lane_log::REVIEW_FIELD].is_string() => {
                if x["fixup"].is_string() {
                    r.check = true;
                } else {
                    r.review = true;
                }
                r.end = None;
            }
            "beside" => (r.gate, r.recheck) = (false, false),
            "fixup" => (r.fixup, r.end) = (true, None),
            "fixed" => (r.fixup, r.recheck, r.gate) = (false, true, false),
            "run" if x["prefix"].is_string() => r.end = Some("splitting"),
            "run" => {
                (r.gate, r.recheck) = (false, false);
                r.end = Some(if x["code"] == 0 {
                    "pushing"
                } else {
                    "splitting"
                });
            }
            "push" => r.end = Some("pushing"),
            "attribute" => r.end = Some("splitting"),
            "eject" => r.end = Some("ejecting"),
            _ => {}
        }
    }
    let mut parts: Vec<&str> = Vec::new();
    if r.recheck {
        parts.push("rechecking");
    } else if r.gate {
        parts.push("gate");
    }
    for (on, word) in [
        (r.review, "review"),
        (r.fixup, "fix-up"),
        (r.check, "fix-up check"),
    ] {
        if on {
            parts.push(word);
        }
    }
    Some(match (r.end, parts.is_empty()) {
        (Some(end), _) => end.to_owned(),
        (None, true) => "gate".to_owned(),
        (None, false) => parts.join(" + "),
    })
}

#[cfg(test)]
mod tests;
