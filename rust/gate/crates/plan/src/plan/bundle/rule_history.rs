// What was tried before at a rule a reviewed task names: what `make rule-history` prints, the entries to read first whole (S2544: a reviewer
// who had their headings alone opened the histories, 50 k tokens of them), put here once for the reviewer, whose judgment
// uses it, and not run by every builder at its start, who paid a minute each for it (529 T12). It stands in the bundle's file that is opened
// last ([`super::super::rule_first`]).
//
// In a tree that holds no decisions the file says so and names the command, since a reviewer told nothing would take a further attempt for
// a first.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed

use std::path::Path;

use super::super::rule::{split, HOME};
use super::super::rule_history::{self, report, Left};

// The earlier attempts at the rule `cited`, beside `files`, the decisions under `place` in place of the tree's.
pub(in crate::plan) fn printed(tree: &Path, place: &Path, cited: &str, files: &[String]) -> String {
    match split(cited).filter(|_| tree.join(HOME).is_dir()) {
        Some(rule) => report(tree, place, rule, files, true),
        None => format!("NOT READ: `make rule-history RULE={cited}` found no decisions here. Its earlier attempts are not known.\n"),
    }
}

// Those of them that the answers `said` of `task` do not name; None where they cannot be read.
pub(in crate::plan) fn left_out(
    tree: &Path,
    cited: &str,
    (task, said): (&str, &str),
    files: &[String],
) -> Option<Left> {
    let rule = split(cited).filter(|_| tree.join(HOME).is_dir())?;
    Some(rule_history::left_out(tree, rule, files, (task, said)))
}

#[cfg(test)]
mod tests;
