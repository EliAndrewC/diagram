// The command line `l7r-gate reviews <verb>`: each verb's arm. It is here and not in the `reviews` crate because it calls the
// `wait_reply`, `checkpoint` and `review_ledger` crates, which are built on that one; and a verb added here rebuilds no crate of the lane.
//
// A verb that is none of these is the project's own, by its name in `.settings/project/reviews.toml`: which reviews its work owes, and what
// each is given and answered. Its program is started with the words given and its answer handed on whole ([`the_projects`]).

use std::path::{Path, PathBuf};

use l7r_gate_checkpoint::checkpoint;
use l7r_gate_core::Reply;
use l7r_gate_review_ledger::reviews::{
    agent_sync, calibration, census, coverage, ledger, ledger_passes, note_marks,
};
use l7r_gate_reviews::reviews::reply;
use l7r_gate_wait_reply::wait_reply;
use l7r_os::listed::asked;
use l7r_project::listed::{read, REVIEWS};

// `l7r-gate reviews <verb> ...`, `args` the words after `reviews`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let rest = args.get(1..).unwrap_or_default();
    match args.first().map(String::as_str) {
        Some("checkpoint") => checkpoint::cli(rest),
        Some("census") => census::cli(rest, &gate_tree()),
        Some("calibration") => calibration::cli(rest, &gate_tree()),
        Some("agent-sync") => agent_sync::cli(rest, &gate_tree(), agent_sync::SYNC),
        Some("ledger-lint") => ledger::lint_cli(rest, &gate_tree()),
        Some("ledger-rows") => ledger::rows_cli(rest, &mut std::io::stdin()),
        Some("review-cost") => ledger::cost_cli(rest, &std::env::var("HOME").unwrap_or_default()),
        Some("ledger-owed") => ledger_passes::cli(rest, &ledger_passes::Env::of_process()),
        Some("ledger-passes") => ledger_passes::passes_cli(rest, &ledger_passes::Env::of_process()),
        Some("wait-reply") => wait_reply::cli(rest),
        Some("coverage-bundle") => coverage::bundle_cli(rest, &gate_tree()),
        Some("coverage-checked") => coverage::checked_cli(rest, &gate_tree()),
        Some("note-mark") => note_marks::set::cli(rest, &gate_tree()),
        Some("note-marks") => note_marks::show::cli(rest, &gate_tree()),
        verb => the_projects(&gate_tree(), verb, rest),
    }
}

// The usage's verbs that are any project's; those of the project's own list follow them.
const OWN: &str = "checkpoint|census|calibration|agent-sync|ledger-lint|ledger-rows|review-cost|ledger-owed|ledger-passes|wait-reply|coverage-bundle|coverage-checked|note-mark|note-marks";

// `verb` answered by the program that the project of the tree at `root` lists under that name, started where this one was. One that gave no
// answer, or a list that cannot be read, is an error said, and never a review not owed.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
fn the_projects(root: &Path, verb: Option<&str>, rest: &[String]) -> Reply {
    let refused = |why: &str| reply(String::new(), format!("{why}\n"), 2);
    let all = match read(root, REVIEWS) {
        Ok(all) => all,
        Err(why) => return refused(&why),
    };
    if let Some(one) = all.iter().find(|l| Some(l.name.as_str()) == verb) {
        let words: Vec<&str> = rest.iter().map(String::as_str).collect();
        return match asked(Path::new("."), one, &words, "") {
            Ok(said) => reply(said.out, said.err, said.code),
            Err(why) => refused(&why),
        };
    }
    let names = all.iter().map(|l| format!("|{}", l.name));
    let names: String = names.collect();
    refused(&format!("usage: l7r-gate reviews {OWN}{names} ..."))
}

// The gate's own tree: `L7R_GATE_TREE`, which `l7r-gate.sh` sets; the working directory where unset.
fn gate_tree() -> PathBuf {
    std::env::var_os("L7R_GATE_TREE").map_or_else(|| PathBuf::from("."), PathBuf::from)
}

#[cfg(test)]
mod tests;
