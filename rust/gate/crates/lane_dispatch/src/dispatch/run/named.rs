// `make builders-start TASKS=`: the tasks the coordinating session names, started now by the way the runner starts its own picks
// ([`several::fill`]), each pick made once the last one's brief holds its tree, but with no gap and no bound on how many are under
// way at once: twelve at once were measured (`docs/process/POOL_TREES_KEPT_BUSY/why.md`). Room in memory is asked for each.
//
// Each start writes the runner's own dispatch line, so the runner ends, resumes and reviews these builders as it does its own. A
// brief here holds its task's briefing lock, as the runner's does, so it is not ranked against the policy's pick: `REASON=` says why,
// and the move [`NAMED`] keeps it. Every other refusal of a brief stands, and is said.
// PROCESS: `BUILDER_SCHEDULING_POLICY.departure_refused`
// PROCESS: `POOL_TREES_KEPT_BUSY.named_started_together`

use std::cell::RefCell;
use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_lane_facts::agent;
use serde_json::{json, Value};

use super::{launch, several, CGROUP, DISPATCHED};
use crate::dispatch::account::ONE;
use crate::dispatch::{builder, PROGRAM};
use crate::{log, moves};

// The lane log's move of one ask: its tasks, its reason and its account.
pub const NAMED: &str = "run-named";

const USAGE: &str = "lane: make builders-start TASKS=\"standalone S1 S2 531 T03\" REASON=\"<why these, now>\" [ACCOUNT=inherit|julie|eli] [KIND=fix|measurement|build-half|closing-half]\n";
const KINDS: &[&str] = &["fix", "measurement", "build-half", "closing-half"];
// The knob of how many starts go on at once ([`several::STARTS`]): here as many as are named.
const STARTS: &str = "LANE_RUN_STARTS";
// What a start reads of its caller's environment, read once before the starts: they run on threads, which the caller's own reader
// may not cross. A knob missing here keeps its default.
const READS: &[&str] = &[
    PROGRAM,
    builder::SHELL,
    CGROUP,
    launch::BRIEFING_KNOB,
    "HOME",
    "CLAUDE_CONFIG_DIR",
];

// The command's reply: a line for each task named, started or why not. Exit 1 where any did not start, 2 on a wrong ask.
#[must_use]
pub fn cli(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str) -> Reply {
    let var = |k: &str| env(k).unwrap_or_default().trim().to_owned();
    let wrong = |why: &str| Reply {
        stdout: String::new(),
        stderr: format!("lane: {why}\n{USAGE}"),
        code: 2,
    };
    if agent::started_by(env(agent::ENV).as_deref()) {
        return wrong("the coordinating session alone starts builders by name");
    }
    let names: Vec<String> = match l7r_lane::pool_hold::run::parse(&var("TASKS")) {
        Ok(named) => named.into_iter().map(|(n, _)| n).collect(),
        Err(why) => return wrong(&why),
    };
    let kind = Some(var("KIND")).filter(|k| !k.is_empty());
    let kind = kind.unwrap_or_else(|| "fix".to_owned());
    if !KINDS.contains(&kind.as_str()) {
        return wrong(&format!("KIND={kind} is no kind of builder"));
    }
    let reason = var("REASON");
    if !l7r_base::escape::enough(&reason) {
        return wrong(
            "REASON= says in two words or more why these tasks start before the policy's pick",
        );
    }
    if l7r_lane::pool_hold::run::dispatching(common).is_none() {
        return wrong("no runner would follow these builders to their end: make tiers SET=run-dispatch=runner first");
    }
    let one = Some(var("ACCOUNT")).filter(|a| !a.is_empty());
    let asked = json!({"move": NAMED, "tasks": names, "reason": reason, "account": one});
    let _ = log::written(common, now, moves::MOVE, &asked);
    let read: Vec<(&str, Option<String>)> = READS
        .iter()
        .map(|k| (*k, env(k)))
        .chain([(ONE, one), (STARTS, Some(names.len().to_string()))])
        .collect();
    let env = |k: &str| read.iter().find(|(r, _)| *r == k)?.1.clone();
    let (made, why) = start(common, &env, now, (&names, &kind));
    said(&names, &made, &why)
}

// Starts each of `names` once as `kind`, and returns the lines written with why the last sweep began no more. A refusal ends a
// sweep of the runner's, whose next comes by itself; here the names not yet tried go on in another at once.
fn start(
    common: &Path,
    env: super::Env<'_>,
    now: &str,
    (names, kind): (&[String], &str),
) -> (Vec<Value>, String) {
    let left = RefCell::new(names.to_vec());
    let pick = |_: &[String]| {
        let mut left = left.borrow_mut();
        let name = (!left.is_empty()).then(|| left.remove(0))?;
        let (feature, task) = name.split_once(' ')?;
        let cmd = format!("make builder-brief T={task} F={feature} KIND={kind}");
        Some((name.clone(), cmd))
    };
    let mut made = Vec::new();
    loop {
        let before = left.borrow().len();
        let filled = several::fill(common, env, (now, 0.0), &pick, before);
        made.extend(filled.made);
        let after = left.borrow().len();
        if after == 0 || after == before {
            return (made, filled.why);
        }
    }
}

// The reply on `names` given the lines `made`, `why` said of a name with none.
fn said(names: &[String], made: &[Value], why: &str) -> Reply {
    let (mut out, mut code) = (String::new(), 0);
    for name in names {
        let line = made
            .iter()
            .find(|l| l["task"] == name.as_str() && !l["move"].is_null());
        let text = |key: &str| line.and_then(|l| l[key].as_str()).unwrap_or_default();
        let _ = if text("move") == DISPATCHED {
            writeln!(out, "{name}: started in {}", text("builder"))
        } else {
            code = 1;
            let why = Some(text("said")).filter(|s| !s.is_empty()).unwrap_or(why);
            writeln!(out, "{name}: not started - {why}")
        };
    }
    Reply {
        stdout: out,
        stderr: String::new(),
        code,
    }
}

#[cfg(test)]
mod tests;
