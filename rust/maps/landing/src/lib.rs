// What a landing asks of the map project: the program `l7r-maps-landing`, whose verbs `.settings/project/landing.toml` lists. The landing,
// which is any project's, starts each at the top of the tree it lands and takes what it prints; an exit other than 0 is a failure, but for
// `cohort`, whose exit is its answer.

use std::io::Read;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_plan::plan;
use l7r_gate_tree::{checks, delta, stamp};

pub mod cohort;
pub mod work_budget_view;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "l7r-maps-landing";

// The verbs, by their names in the list.
const VERBS: [&str; 3] = ["cohort", "engine-files", "work-budget-view"];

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
        "engine-files" => engine_files(input),
        "work-budget-view" => work_budget_view::lines(root).map(|l| l.join("\n")),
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

// Those of the changed files on the input, a path a line, that a landing counts as engine code.
fn engine_files(input: &mut dyn Read) -> Result<String, String> {
    let mut files = String::new();
    let read = input.read_to_string(&mut files);
    read.map_err(|e| format!("its input cannot be read: {e}"))?;
    let engine = files.lines().filter(|f| cohort::is_landing_engine(f));
    Ok(engine.collect::<Vec<_>>().join("\n"))
}

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

#[cfg(test)]
use l7r_gate_core::ci;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;

#[cfg(test)]
mod fixture;
#[cfg(test)]
mod tests;
