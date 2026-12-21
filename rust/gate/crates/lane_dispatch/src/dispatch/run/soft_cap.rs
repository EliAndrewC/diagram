// THE RUNNER PAUSES THE POOL AT THE WEEKLY SOFT CAP (499 T10; the GM 2026-12-20: "I want existing promotions and validations and
// builders to complete, but no new tasks to start"): each sweep of the run list's handouts (`super::handouts`) reads the account's
// 7-day figure - the newest live reading under the soft cap's directory (`~/.claude/usage-cap`, [`newest`]: the `latest-<session>.json`
// last written whose week has not reset and that names its account, as `l7r_base::soft_cap::reading` reads one) - and where it is at
// or above that account's cap in force, writes the soft cap's pause itself ([`at_cap`]), as `make pool-pause SOFT_CAP=1` writes it
// (477 T401): its record lifts it once the cap is raised above the figure. One `move` line [`PAUSED`] and one `owed` line, written
// [`INFO`] (the pause owes the session nothing; it is summed up at its next wake), say so, ONCE for a run list, account and cap: a
// session's `make pool-resume` ends the run list too, and a new list set at the same cap is paused again once.
//
// UNDER THE PAUSE the runner briefs no run-list task (`crate::offer::free_verdict`, the walk passing every pick but a lane repair),
// while what is running finishes: a builder at work, its resume in its held tree (`super::resume`), the lane repairs and the batch
// fix-ups that promotion and validation owe (`super::super::builder`), and the batches themselves. WHY: until now only a session
// that typed `make pool-pause SOFT_CAP=1` paused the run list; the runner briefed it past the cap, and its builders, headless with
// no usage reading of their own, were never refused by the user's `usage_cap.py`.
//
// ON AN API KEY NO PAUSE (499 T40, the GM 2026-12-20, of builders on API keys while Julie's weekly subscription usage stood at 95%):
// the cap is the login's, so where the knob `builder-account` (499 T26) names a key with budget left ([`keyed`]) the runner writes no
// pause at the cap, and one already standing - a session's `make pool-pause SOFT_CAP=1`, or the runner's own at `inherit` - holds
// none of its builders (`crate::offer::runner_pause`): it dispatches on the key. At `inherit`, or with every key past its budget, it
// pauses as above.
//
// LABELS: the cap's reading is the user's hook's own (`l7r_base::soft_cap`); a reading from any session of the container counts,
// the newest first - a decision (unmeasured): the container is logged in to one account, and every session's reading is of it.

use std::path::Path;

use l7r_base::soft_cap::{self, Reading, SoftCap};
use l7r_lane::lane_wake::INFO;
use l7r_lane::pool_hold::{self, Pause};
use serde_json::{json, Value};

use super::WHY;
use crate::{log, moves};

// The move the runner's pause at the soft cap logs, once a run list, account and cap.
pub const PAUSED: &str = "soft-cap-pause";

// The newest live reading under the cap's directory `dir` at `now` (epoch seconds): of its `latest-<session>.json` files, the one
// last written that names an account and whose week has not reset; none where none does.
#[must_use]
pub fn newest(dir: &Path, now: f64) -> Option<Reading> {
    let mut files: Vec<(std::time::SystemTime, String)> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let sid = name
                .strip_prefix("latest-")?
                .strip_suffix(".json")?
                .to_owned();
            Some((e.metadata().ok()?.modified().ok()?, sid))
        })
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files
        .iter()
        .find_map(|(_, sid)| soft_cap::reading(dir, sid, now))
}

// THE PAUSE AT THE CAP (the module's doc) at `now`, the cap's directory from `env` (`USAGE_CAP_DIR`, else the home's): where a run
// list stands, no pause does, and the newest reading is at its account's cap, the soft cap's pause written and said once for that
// run list, account and cap; the lines written.
#[must_use]
pub fn at_cap(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str) -> Vec<Value> {
    let Some(run) = pool_hold::run::read(common) else {
        return Vec::new();
    };
    let Some(dir) = soft_cap::cap_dir(env) else {
        return Vec::new();
    };
    if pool_hold::paused_in(common, Some(&dir)).is_some() {
        return Vec::new();
    }
    let Some(r) = newest(&dir, l7r_base::iso::parse(now).unwrap_or(0.0)) else {
        return Vec::new();
    };
    let cap = soft_cap::cap_in_force(&dir, &r.account);
    let told = log::read(common).iter().any(|l| {
        l["event"] == moves::MOVE
            && l["move"] == PAUSED
            && l["run"] == run.utc.as_str()
            && l["account"] == r.account.as_str()
            && l["cap"].as_f64() == Some(cap)
    });
    if r.usage < cap || told || keyed(common, env) {
        return Vec::new();
    }
    let reason = l7r_gate_task_brief::pool_hold::soft_cap_reason(&r, cap);
    let z = Pause {
        reason: reason.clone(),
        utc: now.to_owned(),
        soft_cap: Some(SoftCap {
            account: r.account.clone(),
            usage: r.usage,
            cap,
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

// Whether the runner's builders would run on an API key with budget left now (499 T40): the account `builder-account` names chosen
// as a dispatch chooses it (`super::super::account::at_dispatch`), keyed and not refused.
#[must_use]
pub fn keyed(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> bool {
    super::super::account::at_dispatch(common, env).is_ok_and(|c| c.keyed())
}

// [`keyed`], asked only where a soft cap's pause stands (the cap's directory from `env`), so a sweep reads the keys' spend only then.
#[must_use]
pub fn passes(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> bool {
    let dir = soft_cap::cap_dir(env);
    pool_hold::paused_in(common, dir.as_deref()).is_some_and(|z| z.soft_cap.is_some())
        && keyed(common, env)
}

#[cfg(test)]
mod tests;
