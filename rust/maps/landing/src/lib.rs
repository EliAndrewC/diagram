// What a landing asks of the map project: the program `karo-maps-landing`, whose verbs `.settings/project/landing.toml` lists. The landing,
// which is any project's, starts each at the top of the tree it lands and takes what it prints; an exit other than 0 is a failure, but for
// `cohort`, `claims` and `claims-rekey`, whose exit is their answer.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_plan::plan;
use karo_gate_tree::{checks, delta, stamp};
use serde_json::json;

pub mod claims;
pub mod cohort;
pub mod own_tree;
pub mod rolls;
pub mod work_budget_view;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "karo-maps-landing";

// The verbs, by their names in the list.
const VERBS: [&str; 15] = [
    "agent-copies",
    "cohort",
    "engine-files",
    "work-budget-view",
    "claims",
    "claims-carry",
    "claims-in-flight",
    "claims-judged",
    "claims-owed",
    "claims-rekey",
    "open-claims",
    "follow-ups",
    "roll-over",
    "roll-over-alone",
    "own-tree",
];

// The command line `landing <verb> <word>...`, asked about the tree it is started in; its usage for any other, by which the build that is
// kept is known to start.
#[must_use]
pub fn dispatch(args: &[String]) -> Option<Reply> {
    let root = std::env::current_dir().unwrap_or_default();
    Some(run(&root, args, &mut std::io::stdin()))
}

fn run(root: &Path, args: &[String], input: &mut dyn Read) -> Reply {
    let (verb, rest) = match args {
        [area, verb, rest @ ..] if area == "landing" => (verb.as_str(), rest),
        _ => ("", args),
    };
    let done = match verb {
        "cohort" => return cohort::cli(rest, root),
        "claims" => return l7r_gate_claims::claims::cli(rest),
        "claims-rekey" => match all(input) {
            Ok(files) => return claims::rekey(root, rest, &files),
            Err(why) => Err(why),
        },
        "agent-copies" => all(input).and_then(|of| agent_copies(root, &of)),
        "engine-files" => all(input).map(|files| engine_files(&files)),
        "work-budget-view" => work_budget_view::lines(root).map(|l| l.join("\n")),
        "claims-carry" => all(input).and_then(|of| claims::carry(&of)),
        "claims-in-flight" => claims::in_flight(root),
        "claims-judged" => Ok(claims::judged(root)),
        "claims-owed" => all(input).and_then(|files| claims::owed(root, &files)),
        "open-claims" => all(input).and_then(|of| claims::open(root, &of)),
        "follow-ups" => all(input).and_then(|of| claims::follow_ups(root, &of)),
        "roll-over" => all(input).and_then(|paths| rolls::over(root, &paths)),
        "roll-over-alone" => all(input).map(|paths| rolls::alone(root, &paths)),
        "own-tree" => own_tree::said(root),
        _ => {
            let usage = format!("usage: {NAME} landing {}\n", VERBS.join("|"));
            return reply(String::new(), usage, 2);
        }
    };
    match done {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => reply(String::new(), format!("{why}\n"), 1),
    }
}

// All that stands on the input.
fn all(input: &mut dyn Read) -> Result<String, String> {
    let mut text = String::new();
    let read = input.read_to_string(&mut text);
    read.map_err(|e| format!("its input cannot be read: {e}"))?;
    Ok(text)
}

// Those of the changed files, a path a line, that a landing counts as engine code.
fn engine_files(files: &str) -> String {
    let engine = files.lines().filter(|f| cohort::is_landing_engine(f));
    engine.collect::<Vec<_>>().join("\n")
}

// The agent files that repeat a page, stale at `staging`'s tip over `develop`, the input their two commits (`<develop> <staging>`): JSON,
// `files` the text of each by its path, `changed` what moved them.
fn agent_copies(root: &Path, input: &str) -> Result<String, String> {
    let [d, s] = input.split_whitespace().collect::<Vec<_>>()[..] else {
        return Err("agent-copies: its input is no two commits".to_owned());
    };
    let found = karo_maps_agent_sync::promoted(root, d, s, karo_maps_agent_sync::SYNC);
    let files: BTreeMap<String, String> = found.files.into_iter().collect();
    Ok(json!({"changed": found.changed, "files": files}).to_string())
}

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

#[cfg(test)]
use karo_gate_core::ci;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod fixture;
#[cfg(test)]
mod tests;
