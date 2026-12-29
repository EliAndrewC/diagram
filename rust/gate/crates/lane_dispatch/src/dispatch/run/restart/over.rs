// `make restart-override T= F= REASON=` AND `make restart-reviews`: the session's word over a restart review's verdict, and the
// count of both. A verdict of SPLIT, STOP or NONE leaves the task's tree held and wakes the session. Where the session judges
// that the task should go on, the override records its reason as an [`OVERRIDE`] move, and the lane's runner briefs the task
// again at its next sweep (`super::grants`); the session starts no builder itself. The reason is kept so that the count shows how
// often the reviewer was overruled, and why.
//
// Refused, with nothing written:
//
// - With exit 2: no task, no feature, or no reason of two words.
// - With exit 1: a session the runner started (no builder overrules a review of its own task), no review of the task, a review
//   still running, a restart the runner is about to carry out, a task restarted since, a tree no longer its own, or no run list
//   the runner would serve.

use std::path::Path;

use karo_gate_core::Reply;
use karo_lane_facts::agent;
use serde_json::{json, Value};

use super::{
    feature_ids, is, open, owed_briefs, text, ASKED, BRIEFED, CONTINUE, NONE, OVERRIDE, SPLIT,
    STOP, VERDICT,
};
use crate::dispatch::run::{repair_of, resume, DISPATCHED};
use crate::{log, moves};

const USAGE: &str = "lane: make restart-override T=<task, or its repair's r<n>> F=<feature> REASON=\"<why it should go on, two words or more>\"\n";

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// `make restart-override` in the clone of `common` at `now`, its `T=`, `F=` and `REASON=` read from `env`.
#[must_use]
pub fn overrule(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str) -> Reply {
    let var = |k: &str| env(k).unwrap_or_default().trim().to_owned();
    let (task, feature, reason) = (var("T"), var("F"), var("REASON"));
    if task.is_empty() || feature.is_empty() || !karo_base::escape::enough(&reason) {
        return reply(String::new(), USAGE.to_owned(), 2);
    }
    match overruled(common, env, now, (&feature, &task, &reason)) {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => {
            let line = format!("lane: {feature} {task} not restarted - {why}\n");
            reply(String::new(), line, 1)
        }
    }
}

// Records the override; the line saying so.
//
// # Errors
//
// Why none is recorded: one of the refusals of the module's comment, or a log that cannot be written.
fn overruled(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    (feature, task, reason): (&str, &str, &str),
) -> Result<String, String> {
    if agent::started_by(env(agent::ENV).as_deref()) {
        return Err("the coordinating session alone overrules a restart review".to_owned());
    }
    let lines = log::read(common);
    let ours = |l: &Value| {
        let name = text(l, "task");
        let (f, ids) = feature_ids(&name);
        f == feature && (ids == task || repair_of(&name) == Some(task))
    };
    let (i, v) = lines
        .iter()
        .enumerate()
        .rfind(|(_, l)| (is(l, ASKED) || is(l, VERDICT)) && ours(l))
        .ok_or("no restart review of it is recorded (make restart-reviews lists them)")?;
    if is(v, ASKED) {
        return Err(
            "its review is still running: its verdict restarts it or wakes this session".to_owned(),
        );
    }
    if owed_briefs(&lines).iter().any(|g| g["of"] == v["of"]) {
        return Err("its restart is recorded already, for the runner's next sweep".to_owned());
    }
    let again = |l: &Value| is(l, DISPATCHED) && l["task"] == v["task"];
    if lines[i + 1..].iter().any(again) {
        return Err("it was restarted since that review".to_owned());
    }
    let stopped = |d: &Value| is(d, DISPATCHED) && d["agent_log"] == v["of"];
    let tree = text(v, "tree");
    if !lines.iter().any(|d| stopped(d) && resume::holds(common, d)) {
        return Err(format!(
            "its tree {tree} is no longer its task's: brief it afresh"
        ));
    }
    if !karo_lane::tiers::run_dispatches(common)
        || karo_lane::pool_hold::run::dispatching(common).is_none()
    {
        return Err(
            "the runner serves no run list now (make pool-run lists it): brief it by hand"
                .to_owned(),
        );
    }
    let verdict = text(v, "verdict");
    let mv = json!({"move": OVERRIDE, "task": v["task"], "of": v["of"], "n": v["n"], "tree": tree, "verdict": verdict, "why": v["why"], "reason": reason});
    log::append(common, now, moves::MOVE, &mv)?;
    let dead = if karo_lane::lane_wake::dispatcher_lives(common) {
        ""
    } else {
        " - no runner lives now: make lane-start"
    };
    Ok(format!("lane: the restart review's {verdict} of {feature} {task} overruled, its reason recorded: the lane's runner briefs it again in {tree} at its next sweep{dead}\n"))
}

// One verdict or override, as `make restart-reviews` and the reviewer's bundle list it.
#[must_use]
pub fn row(l: &Value) -> String {
    let verdict = text(l, "verdict");
    let (what, why) = if is(l, OVERRIDE) {
        (format!("{verdict} OVERRIDDEN"), text(l, "reason"))
    } else {
        (verdict, text(l, "why"))
    };
    format!(
        "- {} {} after {} builders: {what} - {why}\n",
        text(l, "utc"),
        text(l, "task"),
        l["n"]
    )
}

// `make restart-reviews`: how many restart reviews gave each verdict and how many were overridden, then each, oldest first.
#[must_use]
pub fn count(common: &Path) -> Reply {
    let lines = log::read(common);
    let gave = |v: &str| {
        lines
            .iter()
            .filter(|l| is(l, VERDICT) && l["verdict"] == v)
            .count()
    };
    let [go, split, stop, none] = [CONTINUE, SPLIT, STOP, NONE].map(gave);
    let all = go + split + stop + none;
    let over = lines.iter().filter(|l| is(l, OVERRIDE)).count();
    let unstarted = |l: &&Value| is(l, BRIEFED) && l["started"] == false;
    let failed = lines.iter().filter(unstarted).count();
    let mut out = format!(
        "{all} review{}: {go} CONTINUE, {split} SPLIT, {stop} STOP, {none} with no verdict; {over} overridden; {failed} granted but not started; {} running\n",
        if all == 1 { "" } else { "s" },
        open(&lines).len()
    );
    out.extend(
        lines
            .iter()
            .filter(|l| is(l, VERDICT) || is(l, OVERRIDE))
            .map(row),
    );
    reply(out, String::new(), 0)
}
