// The map project's own measurements, `karo-maps-measures`: the reports of [`REPORTS`], which the gate's `measure` starts by the project's
// list (`.settings/project/measures.toml`), and the work budgets' two tools, `work-budget-bundle` and `budget-change`, which the recipes
// of `scripts/make/budgets.mk` run by themselves. The tools are built on none of it (F532 FR-017).

pub mod measure;

use std::path::Path;

#[cfg(test)]
use karo_gate_core::ci::layout_world;
#[cfg(test)]
use karo_gate_core::write_executable;
use karo_gate_core::{checks, codeid, cohort, plan, via_make, Reply};

// The record's tools the pop-ups' replay reads.
pub mod record {
    pub use karo_gate_core::record::*;
    pub use l7r_gate_owed::record::modals;
}

// Each report the project's list names.
pub const REPORTS: [&str; 9] = [
    "work-budget",
    "work-budget-review",
    "maps-moved",
    "fresh-tally",
    "popup-rounds",
    "depiction-replay",
    "spec",
    "stage-sources",
    "map-folder",
];

// The forms of `budget-change`, each of which writes or judges the budgets, and the make target that runs it.
const OPERATIONS: [(&str, &str); 5] = [
    ("set", "budget-set"),
    ("sheets", "budget-sheets"),
    ("change", "budget-change"),
    ("accept", "budget-accept"),
    ("program", "budget-program"),
];

// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_under_make
// The refusal of a form of `budget-change` that was not started by this project's make; None lets the command line run.
fn refused(args: &[String], procs: &dyn via_make::Procs, repo: &Path) -> Option<Reply> {
    let [verb, form, ..] = args else { return None };
    if verb != "budget-change" {
        return None;
    }
    let (_, target) = OPERATIONS.iter().find(|(f, _)| f == form)?;
    let said = via_make::refusal(procs, repo, &format!("budget-change {form}"), target)?;
    Some(measure::reply(String::new(), said, 2))
}

// The command line `args`, in the tree here.
#[must_use]
pub fn run(args: &[String]) -> Reply {
    let root = karo_gate_tree::top();
    let cwd = std::env::current_dir().unwrap_or_default();
    refused(args, &via_make::Live, &codeid::gate_tree(&root))
        .unwrap_or_else(|| cli(args, &root, &cwd))
}

// `stage-sources <stage>`: the modules a stage's code stands in, a path a line, which `make task-start` holds from the task that rebuilds it.
fn stage_sources(args: &[String], root: &Path) -> Reply {
    let phase = args.first().map_or("", String::as_str);
    match measure::work_budget_bundle::stage_sources(root, phase) {
        Ok(files) => measure::reply(
            files.iter().map(|f| format!("{f}\n")).collect(),
            String::new(),
            0,
        ),
        Err(why) => measure::reply(String::new(), format!("stage-sources: {why}\n"), 1),
    }
}

// `map-folder <checkout> <name>`: the folder of the first live map or sheet of that name in the checkout, from its top; nothing where it has
// none. A model trial asks it, to rebuild the renders that a recorded review read.
fn map_folder(args: &[String]) -> Reply {
    let [tree, name] = args else {
        let why = "map-folder: give a checkout and a map's name\n";
        return measure::reply(String::new(), why.to_owned(), 2);
    };
    let pool = l7r_gate_pool::walk(Path::new(tree));
    let map = pool
        .in_tree(l7r_gate_pool::LIVE)
        .find(|m| m.name == *name && m.kind.is_live());
    let said = map.map_or_else(String::new, |m| format!("{}\n", m.rel()));
    measure::reply(said, String::new(), 0)
}

// The command line `args`, answered for the tree at `root`.
#[must_use]
pub fn cli(args: &[String], root: &Path, cwd: &Path) -> Reply {
    let rest = args.get(1..).unwrap_or(&[]);
    match args.first().map(String::as_str) {
        Some("work-budget") => measure::work_budget::cli(rest, root),
        Some("work-budget-review") => measure::work_budget_review::cli(rest, root),
        Some("maps-moved") => measure::maps_moved::cli(rest, root),
        Some("fresh-tally") => measure::fresh_tally::cli(rest, root),
        Some("popup-rounds") => measure::popup_rounds::cli(rest),
        Some("depiction-replay") => measure::depiction_replay::cli(rest, root),
        Some("spec") => measure::spec::cli(rest, root, cwd),
        Some("stage-sources") => stage_sources(rest, root),
        Some("map-folder") => map_folder(rest),
        Some("work-budget-bundle") => measure::work_budget_bundle::cli(rest, root),
        Some("budget-change") => measure::budget_change::cli(rest, root),
        _ => measure::reply(
            String::new(),
            format!(
                "usage: karo-maps-measures {} | work-budget-bundle | budget-change\n",
                REPORTS.join(" | ")
            ),
            2,
        ),
    }
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
