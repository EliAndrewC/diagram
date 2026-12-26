// What was tried before at a rule a reviewed task names: what `make rule-history` prints, run once here for the reviewer, whose judgment
// uses it, and not by every builder at its start, who paid a minute each for it (529 T12). It stands in the bundle's file that is opened
// last ([`super::super::rule_first`]).
//
// The gate of the reviewed tree is asked, by its launcher: the command stands in a crate that reads this one. Where it fails the file says
// so and names the command, since a reviewer told nothing would take a further attempt for a first.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed

use std::path::Path;
use std::process::Command;

// What the gate of `tree` prints of the earlier attempts at the rule `cited`, beside `files`, from the histories under `place`.
pub(in crate::plan) fn printed(tree: &Path, place: &Path, cited: &str, files: &[String]) -> String {
    let mut gate = Command::new(tree.join("scripts/gates/l7r-gate.sh"));
    // as the make target runs it: a binary that stands is not built anew to be read from
    gate.env("L7R_GATE_TOOLS", "1")
        .env("L7R_GATE_STALE_OK", "1")
        .args(["check", "process-idents", "--rule-history"]);
    if place != tree {
        gate.arg("--histories").arg(place);
    }
    gate.arg(cited).arg(tree).args(files);
    match l7r_os::spawn::output(&mut gate) {
        Ok(done) if done.status.success() => String::from_utf8_lossy(&done.stdout).into_owned(),
        _ => format!("NOT READ: `make rule-history RULE={cited}` failed. Its earlier attempts are not known here.\n"),
    }
}

#[cfg(test)]
pub(in crate::plan) mod tests;
