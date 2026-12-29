// WHAT IS ASKED OF AN AGENT AFTER A PROCESS CHANGE HAS LANDED, started and ended here (529 T07): `make process-looks` lays an asking down
// (`process_checks`' `looks/asking.rs`), a step starts one headless agent on it ([`agent`]), and notes the agent's end for the next `make
// process-looks` to read. It wakes nobody: an asking that comes to nothing is filed there.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.unmeasured_asked_daily

use std::path::Path;

use karo_gate_process_checks::checks::process_idents::looks::kept::{
    self, moved, ALL, ASKED, ENDED, HAND, READ, RUNNING,
};
use karo_lane_facts::agent::lives;
use karo_os::signal::{send, Target, SIGTERM};
use karo_records::features::review_record::RULE_CHECK;
use serde_json::{json, Value};

use crate::dispatch::Sent;

// The agent that judges a plan's fidelity: a landed speed-up's sum is its to judge, and the day's question needs no more.
pub const AGENT: &str = "spec-fidelity";
// The agent that reads the figures no command prints: it measures and edits nothing.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at
pub const READER: &str = "measure-reader";
// How long an agent may work before it is ended.
// PROCESS: GUESS
pub const BOUND_S: f64 = 1_800.0;
// How long an asking may wait for an agent that cannot start, before it is noted as come to nothing.
// PROCESS: GUESS
pub const WAIT_S: f64 = 7_200.0;

// The agent that the asking `name` is for: a landed change's process rule is judged by the agent that judges any other's, on its own tier.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look
fn agent(name: &str) -> &'static str {
    match name {
        READ => READER,
        HAND => RULE_CHECK,
        _ => AGENT,
    }
}

// The asking `v` of `agent` at `now`, moved on by what `proc` shows and `start` does; none where it stands as it was.
fn next(agent: &str, v: &Value, proc: &Path, now: f64, start: Start) -> Option<Value> {
    let gone = now - v["t"].as_f64().unwrap_or(0.0);
    let end = |why: &str| Some(moved(v, ENDED, now, &[("why", json!(why))]));
    if v["state"] == ASKED {
        return match start(agent, v["prompt"].as_str().unwrap_or_default()) {
            Ok(s) => {
                let log = json!(s.log.to_string_lossy());
                let more = [("pid", json!(s.pid)), ("log", log), ("began", json!(now))];
                Some(moved(v, RUNNING, now, &more))
            }
            // the output file named is the last agent's, and is not this one's
            Err(why) if gone > WAIT_S => {
                let more = [("log", json!("")), ("why", json!(why))];
                Some(moved(v, ENDED, now, &more))
            }
            Err(_) => None,
        };
    }
    if v["state"] != RUNNING {
        return None;
    }
    let pid = v["pid"].as_u64().unwrap_or(0);
    if !lives(proc, pid, agent) {
        return end("");
    }
    if gone <= BOUND_S {
        return None;
    }
    let _ = u32::try_from(pid).map(|p| send(Target::Group(p), SIGTERM));
    end("it worked past its bound and was ended")
}

// How the agent named first is started on a prompt.
pub type Start<'a> = &'a dyn Fn(&str, &str) -> Result<Sent, String>;

// One step at `now` over the askings under `common`. One that cannot be written stands as it was, and is met again at the next check.
pub fn step(common: &Path, proc: &Path, now: f64, start: Start) {
    for name in ALL {
        if let Some(v) = next(agent(name), &kept::read(common, name), proc, now, start) {
            let _ = kept::write(common, name, &v);
        }
    }
}

#[cfg(test)]
mod tests;
