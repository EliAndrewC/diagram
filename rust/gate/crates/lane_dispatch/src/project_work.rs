// WHAT THE PROJECT RUNS BESIDE THE POOL'S BUILDERS, sessions of its own in trees of its own: the programs `sweep` and `idle` of its list
// `.settings/project/lane.toml`, whose first lines say what each is told and prints. The runner asks the first about once a minute
// (`dispatch::run::tells`), the watchdog the second at each look, so each is started as a hook starts one, which compiles nothing. A project
// that lists neither runs nothing beside the builders.
//
// Whether one may start at all is the lane's to say, as of a builder: none under a wind-down, as the runner stops, or without room in memory
// (`dispatch::run::room`). The sweep is then given no shell, and only reads the ends.

use std::path::Path;

use karo_os::listed::told_within;
use karo_project::listed::LANE;
use serde_json::{json, Value};

use crate::dispatch::builder::SHELL;
use crate::dispatch::run::room;

// GUESS: the seconds a sweep may take, a session's start among them. Past them the program is ended and has given no answer: one that hung
// would hold its asker's thread for good.
// PROCESS: GUESS
const SWEEP_S: u32 = 600;
// GUESS: the same of a look, which holds the watchdog.
// PROCESS: GUESS
const LOOK_S: u32 = 60;

// What stands idle with work waiting for it.
#[derive(Debug, Clone, PartialEq)]
pub struct Idle {
    // What it is known by, one look after another.
    pub name: String,
    // What is said of it, `{minutes}` where the time it has stood goes.
    pub line: String,
    pub evidence: Value,
}

// The program's sweep at `now`; the lines it wrote on the lane's log. One that gave no answer is said on the runner's stderr, and the
// watchdog says the same of the list ([`idle`]).
#[must_use]
pub fn sweep(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    stopping: &dyn Fn() -> bool,
) -> Vec<Value> {
    // a test that names no shell starts nothing
    let shell = env(SHELL).or_else(|| crate::gate::exe().map(|_| "sh".to_owned()));
    let held =
        || karo_lane::lane_hold::winding(common).is_some() || stopping() || !room(common, env);
    let shell = shell.filter(|_| !held());
    let told = json!({"shell": shell, "now": now});
    asked(common, ("sweep", SWEEP_S), told, &crate::dispatch::proc()).unwrap_or_else(|why| {
        eprintln!("lane: what the project runs beside the builders was not swept: {why}");
        Vec::new()
    })
}

// What stands idle by the processes under `proc` (`/proc`); a program that gave no answer is itself such a thing, since what it would start
// or say is then seen by nobody.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
#[must_use]
pub fn idle(common: &Path, proc: &Path) -> Vec<Idle> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let one = |v: &Value| Idle {
        name: text(&v["name"]),
        line: text(&v["line"]),
        evidence: v["evidence"].clone(),
    };
    match asked(common, ("idle", LOOK_S), json!({}), proc) {
        Ok(lines) => lines.iter().map(one).collect(),
        Err(why) => vec![Idle {
            name: "unanswered".to_owned(),
            line: format!("what the project runs beside the builders has given no answer for {{minutes}} minutes, so none of it is started: {why}"),
            evidence: json!({}),
        }],
    }
}

// What the program `name` of the list prints, a JSON object a line, told `more` beside the common directory and the processes; nothing
// where the project lists none.
fn asked(
    common: &Path,
    (name, limit): (&str, u32),
    more: Value,
    proc: &Path,
) -> Result<Vec<Value>, String> {
    let mut told = more;
    told["common"] = json!(common);
    told["proc"] = json!(proc);
    let clone = crate::git::pool_tree(common);
    let said = told_within(&clone, (LANE, name), &told.to_string(), limit)?;
    let read = |l: &str| serde_json::from_str(l).map_err(|e| format!("`{l}` is no JSON: {e}"));
    said.unwrap_or_default().lines().map(read).collect()
}

#[cfg(test)]
mod tests;
