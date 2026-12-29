// The runner's part of a spec cycle: each ask started as a process of its own, so that a runner that a landing moves ends no cycle, and
// each end said to the coordinating session.
// PROCESS: SPEC_AMENDMENT_ONE_CYCLE.one_agent_runs_loop

use std::path::Path;

use karo_lane_facts::agent::lives;
use serde_json::{json, Value};

use super::{ask, text, LINE};
use crate::dispatch::run::restart::At;
use crate::{dispatch, log, moves};

// The moves of a cycle started and ended, and the `why` of its end's `owed` line.
pub const STARTED: &str = "spec-cycle-started";
pub const ENDED: &str = "spec-cycle-ended";
// The program a test runs in the cycle's place.
pub const PROGRAM: &str = "KARO_SPEC_CYCLE";

// The marker of feature `feature`'s cycle and of the agents it starts.
#[must_use]
pub fn marker(feature: &str) -> String {
    format!("spec-cycle-{feature}")
}

// Whether a cycle lives: the runner does not count as idle while one does.
#[must_use]
pub fn in_flight(common: &Path, proc: &Path) -> bool {
    ask::all(common).iter().any(|v| alive(v, proc))
}

fn alive(v: &Value, proc: &Path) -> bool {
    v["pid"]
        .as_u64()
        .is_some_and(|pid| lives(proc, pid, &marker(&text(v, "feature"))))
}

// The sweep at `at`: the move and `owed` lines written.
#[must_use]
pub fn sweep(at: At<'_>, proc: &Path) -> Vec<Value> {
    let mut made = Vec::new();
    for v in ask::all(at.common) {
        if v["pid"].is_null() {
            made.extend(start(at, v));
        } else if !alive(&v, proc) {
            made.extend(end(at, &v));
        }
    }
    made
}

// Starts the cycle of the ask `v`; one that cannot start is asked again at the next sweep.
fn start(at: At<'_>, mut v: Value) -> Option<Value> {
    let tree = karo_text::layout::Layout::from_common(at.common).coordinator();
    let own = crate::gate::exe().map(|_| {
        karo_os::kept_build::launcher(&tree)
            .to_string_lossy()
            .into_owned()
    });
    let program = (at.env)(PROGRAM).or(own)?;
    let feature = text(&v, "feature");
    let cmd = [&program, "lane", "spec-cycle", "run", &feature].map(str::to_owned);
    let told = karo_os::kept_build::told(&tree).map(|(k, t)| (k, t.to_string_lossy().into_owned()));
    let vars: Vec<(&str, &str)> = told.iter().map(|(k, t)| (*k, t.as_str())).collect();
    let sent = dispatch::start_told(at.common, &tree, &marker(&feature), &cmd, &vars).ok()?;
    v["pid"] = json!(sent.pid);
    v["agent_log"] = json!(sent.log.to_string_lossy());
    ask::keep(at.common, &v).ok()?;
    let mv =
        json!({"move": STARTED, "feature": feature, "pid": sent.pid, "agent_log": v["agent_log"]});
    log::written(at.common, at.now, moves::MOVE, &mv)
}

// The end of the cycle of `v`: its line said to the session, or that it left none, and its ask taken up.
fn end(at: At<'_>, v: &Value) -> Vec<Value> {
    let (feature, out) = (text(v, "feature"), text(v, "agent_log"));
    let whole = std::fs::read_to_string(&out).unwrap_or_default();
    let said = whole.lines().rfind(|l| l.starts_with(LINE)).map_or_else(
        || format!("{LINE}{feature}: STOPPED - it ended with no line of report; read {out} and {out}.err, then ask again"),
        str::to_owned,
    );
    let owed = json!({"why": "spec-cycle", "feature": feature, "line": format!("lane: {said}")});
    let first = log::written(at.common, at.now, "owed", &owed);
    if first.is_none() {
        return Vec::new();
    }
    let _ = std::fs::remove_file(ask::file(at.common, &feature));
    let mv = json!({"move": ENDED, "feature": feature, "agent_log": out, "said": said});
    first
        .into_iter()
        .chain(log::written(at.common, at.now, moves::MOVE, &mv))
        .collect()
}
