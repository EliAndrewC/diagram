// What was tried before at each rule the reviewed tasks change or add, the bundle's `rule-history.md`: what `make rule-history` prints,
// run once here for the reviewer, whose judgment uses it, and not by every builder at its start, who paid a minute each for it (529 T12).
//
// A task that only serves a rule gives none, nor one that names none: nothing of the rule is decided there.
//
// The gate of the reviewed tree is asked, by its launcher: the command stands in a crate that reads this one. Where it fails the file says
// so and names the command, since a reviewer told nothing would take a further attempt for a first.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed

use std::path::Path;
use std::process::Command;

use l7r_records::features::task_view::touches_of;

use super::super::rule::{of_line, read, Said, Way};

// The rules that `lines` of tasks change or add, each once as it is cited, with the files its first task names.
fn asked(lines: &str) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for line in lines.lines() {
        let Some(Ok(Said::Rules(named))) = of_line(line).map(read) else {
            continue;
        };
        let files = touches_of(line).unwrap_or_default();
        let files: Vec<String> = files
            .split([',', ' '])
            .filter(|f| !f.is_empty())
            .map(str::to_owned)
            .collect();
        for n in named.iter().filter(|n| n.way != Way::Serves) {
            if out.iter().all(|(cited, _)| *cited != n.cited()) {
                out.push((n.cited(), files.clone()));
            }
        }
    }
    out
}

// What the gate of `tree` prints of the earlier attempts at the rule `cited`, beside `files`.
fn printed(tree: &Path, cited: &str, files: &[String]) -> String {
    let mut gate = Command::new(tree.join("scripts/gates/l7r-gate.sh"));
    // as the make target runs it: a binary that stands is not built anew to be read from
    gate.env("L7R_GATE_TOOLS", "1")
        .env("L7R_GATE_STALE_OK", "1")
        .args(["check", "process-idents", "--rule-history", cited])
        .arg(tree)
        .args(files);
    match l7r_os::spawn::output(&mut gate) {
        Ok(done) if done.status.success() => String::from_utf8_lossy(&done.stdout).into_owned(),
        _ => format!("NOT READ: `make rule-history RULE={cited}` failed. Its earlier attempts are not known here.\n"),
    }
}

// The bundle's `rule-history.md` for the reviewed tasks' `lines`; none where no task changes or adds a rule.
pub(super) fn rule_history(tree: &Path, lines: &str) -> Option<String> {
    let all: Vec<String> = asked(lines)
        .iter()
        .map(|(cited, files)| printed(tree, cited, files))
        .collect();
    (!all.is_empty()).then(|| {
        format!(
            "# What was tried before at each rule the reviewed tasks change or add\n\n{}",
            all.join("\n")
        )
    })
}

#[cfg(test)]
mod tests;
