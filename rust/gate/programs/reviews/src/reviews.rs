// The command line `l7r-gate reviews <verb>`: each verb's arm. It is here and not in the `reviews` crate because it calls the
// `wait_reply`, `checkpoint`, `review_owed` and `review_ledger` crates, which are built on that one; and a verb added here rebuilds no crate of the lane.

use std::path::PathBuf;

use l7r_gate_checkpoint::checkpoint;
use l7r_gate_core::Reply;
use l7r_gate_review_ledger::reviews::{
    agent_sync, calibration, census, coverage, ledger, ledger_passes, note_marks,
};
use l7r_gate_review_owed::reviews::{owed, prereq, snapshot};
use l7r_gate_reviews::reviews::reply;
use l7r_gate_wait_reply::wait_reply;

// `l7r-gate reviews <verb> ...`, `args` the words after `reviews`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let rest = args.get(1..).unwrap_or_default();
    match args.first().map(String::as_str) {
        Some("owed") => owed::cli(rest),
        Some("deferred") => owed::deferred::cli(rest),
        Some("discharge") => owed::discharged::cli(rest),
        Some("prereq") => prereq::cli(rest),
        Some("checkpoint") => checkpoint::cli(rest),
        Some("snapshot") => snapshot::cli(rest),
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
        _ => reply(
            String::new(),
            "usage: l7r-gate reviews owed|deferred|discharge|prereq|checkpoint|snapshot|census|calibration|agent-sync|ledger-lint|ledger-rows|review-cost|ledger-owed|ledger-passes|wait-reply|coverage-bundle|coverage-checked|note-mark|note-marks ...\n".to_owned(),
            2,
        ),
    }
}

// The gate's own tree: `L7R_GATE_TREE`, which `l7r-gate.sh` sets; the working directory where unset.
fn gate_tree() -> PathBuf {
    std::env::var_os("L7R_GATE_TREE").map_or_else(|| PathBuf::from("."), PathBuf::from)
}

#[cfg(test)]
mod tests;
