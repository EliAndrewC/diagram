// PROCESS: `POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing`
// THE RUNNER PAUSES THE POOL AT THE WEEKLY SOFT CAP: work under way finishes, and no new task starts. Nothing else would hold the
// run list's builders to the cap, since they are headless and have no usage reading of their own.
//
// Each sweep of the run list's handouts (`super::handouts`) reads the account's 7-day figure from the newest live reading under the
// soft cap's directory (`~/.claude/usage-cap`, [`newest`]). Where it is at or above that account's cap in force, the runner writes
// the soft cap's pause ([`at_cap`]), as `make pool-pause SOFT_CAP=1` does, and the pause's record lifts it once the cap is raised
// above the figure or the week has reset. One `move` line [`PAUSED`] and one `owed` line say so, the second written [`INFO`]
// because the pause owes the session nothing. They are written once a week for a run list, account and cap, so a pause that the
// session lifted is not written again until a new week, list or cap stands.
//
// Under the pause the runner briefs no run-list task (in `crate::offer::free_verdict` the walk passes over every pick but a lane
// repair). What is running goes on: a builder at work, its resume in its held tree (`super::resume`), the lane repairs and batch
// fix-ups that promotion and validation owe (`super::super::builder`), and the batches themselves.
//
// The cap is the login's, so it does not hold builders that run on an API key. Where the knob `builder-account` names a key with
// budget left ([`keyed`]), the runner writes no pause at the cap, and a soft cap's pause already standing holds none of its
// builders (`crate::offer::runner_pause`). At `inherit`, or with every key past its budget, it pauses.
//
// A reading from any session of the container counts, the newest first. That is a decision no measurement backs: the container is
// logged in to one account, so every session's reading is of it.

use std::path::Path;

use karo_base::soft_cap::{self, SoftCap};
use karo_lane::lane_wake::INFO;
use karo_lane::pool_hold::{self, Pause};
use serde_json::{json, Value};

use super::WHY;
use crate::{log, moves};

// The move the runner's pause at the soft cap logs, once a week for a run list, account and cap.
pub const PAUSED: &str = "soft-cap-pause";

pub use karo_base::soft_cap::newest;

// The seconds of the week a 7-day figure covers.
// PROCESS: NONE
const WEEK_S: f64 = 7.0 * 86_400.0;

// Writes the soft cap's pause at `now`, and says it, where the runner works a run list or the stand-in for one, no pause stands,
// the newest reading is at its account's cap, the runner's builders run on no key with budget left, and the pause was not said
// before in the account's week for that run list, account and cap: said once for good, the second week to reach the cap would pause
// nothing. The cap's directory comes from `env` (`USAGE_CAP_DIR`, else the home's). Returns the lines written.
#[must_use]
pub fn at_cap(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str) -> Vec<Value> {
    let Some(run) = pool_hold::run::dispatching(common) else {
        return Vec::new();
    };
    let Some(dir) = soft_cap::cap_dir(env) else {
        return Vec::new();
    };
    let clock = karo_os::iso::parse(now).unwrap_or(0.0);
    if pool_hold::paused_at(common, Some(&dir), clock).is_some() {
        return Vec::new();
    }
    let Some(r) = newest(&dir, clock) else {
        return Vec::new();
    };
    let cap = soft_cap::cap_in_force(&dir, &r.account);
    let week = r.resets.unwrap_or(clock) - WEEK_S;
    let lapsed = |l: &Value| {
        let at = l["utc"].as_str().and_then(karo_os::iso::parse);
        at.is_some_and(|t| t < week)
    };
    let told = log::read(common).iter().any(|l| {
        !lapsed(l)
            && l["event"] == moves::MOVE
            && l["move"] == PAUSED
            && l["run"] == run.utc.as_str()
            && l["account"] == r.account.as_str()
            && l["cap"].as_f64() == Some(cap)
    });
    if r.usage < cap || told || keyed(common, env) {
        return Vec::new();
    }
    let reason = karo_gate_task_brief::pool_hold::soft_cap_reason(&r, cap);
    let z = Pause {
        reason: reason.clone(),
        utc: now.to_owned(),
        soft_cap: Some(SoftCap {
            account: r.account.clone(),
            usage: r.usage,
            cap,
            resets: r.resets,
        }),
    };
    if pool_hold::pause_as(common, &z).is_err() {
        return Vec::new();
    }
    let line = format!("lane: the runner paused the pool - {reason}; no run-list task is briefed while it stands, and what runs finishes: builders at work, their resumes, the lane's repairs and fix-ups");
    let owed = json!({"why": WHY, "line": line, INFO: true});
    let mv =
        json!({"move": PAUSED, "run": run.utc, "account": r.account, "usage": r.usage, "cap": cap});
    super::said(common, now, &owed, &mv)
}

// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.soft_cap_not_for_keys`
// Whether the runner's builders would run on an API key with budget left now: the account `builder-account` names is chosen as a
// dispatch chooses it (`super::super::account::at_dispatch`), and it is a key's and not refused.
#[must_use]
pub fn keyed(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> bool {
    super::super::account::at_dispatch(common, env).is_ok_and(|c| c.keyed())
}

// [`keyed`], but asked only where a soft cap's pause stands (the cap's directory comes from `env`), so that a sweep reads the
// keys' spending only then.
#[must_use]
pub fn passes(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> bool {
    let dir = soft_cap::cap_dir(env);
    pool_hold::paused_in(common, dir.as_deref()).is_some_and(|z| z.soft_cap.is_some())
        && keyed(common, env)
}

#[cfg(test)]
mod tests;
