// WHICH EARLIER ATTEMPTS AN ANSWER DOES NOT NAME, asked by `make decide` before a review is sent. WHY: the reviewer runs `make
// rule-history`, so a builder who left an entry out paid a whole round to be told of it: 32 of 90 first rounds on a rule judged alone were
// blocked for an attempt (S2095, 2026-12-26).
//
// Two parts, each entry a line: what is to be read first, and what is near in the rule's own decision. Those that are near by the files'
// citations alone are left to the command itself: up to 320 entries, most of them of other troubles.
//
// An entry is named by a task or a reviewer note of its heading, or, where its heading gives none, by its day. The task's own entry is none.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked

use std::collections::BTreeSet;
use std::path::Path;

use super::{notes, of_tree, parted, tasks, Entry, SAME};

// What is left out, a line an entry: of those to read first, and of those near.
#[derive(Debug, Default, PartialEq, Eq)]
pub(in crate::plan) struct Left {
    pub first: Vec<String>,
    pub near: Vec<String>,
}

// The answers of a task, and the tasks and notes they name, read once for every entry asked.
pub(super) struct Said<'a> {
    task: &'a str,
    text: &'a str,
    told: BTreeSet<String>,
}

impl<'a> Said<'a> {
    pub(super) fn new((task, text): (&'a str, &'a str)) -> Self {
        let mut told = tasks(text);
        told.extend(notes(text));
        Self { task, text, told }
    }

    // Is `e` neither the task's own nor named in its answers?
    pub(super) fn leaves_out(&self, e: &Entry) -> bool {
        let named = if e.sources.is_empty() {
            !e.day.is_empty() && self.text.contains(&e.day)
        } else {
            !e.sources.is_disjoint(&self.told)
        };
        !e.sources.contains(self.task) && !named
    }
}

// `e` as a line.
pub(super) fn line(e: &Entry) -> String {
    format!("{}: {} {}", e.ident, e.heading, e.at)
}

// What the answers `said` of `task` leave out of the earlier attempts at `rule`.
pub(in crate::plan) fn left_out(
    root: &Path,
    rule: (&str, &str),
    files: &[String],
    said: (&str, &str),
) -> Left {
    let said = Said::new(said);
    let entries = of_tree(root);
    let (first, near) = parted(root, &entries, rule, files);
    let missing = |of: Vec<(&Entry, String)>| -> Vec<String> {
        let open = of.into_iter().filter(|(e, _)| said.leaves_out(e));
        open.map(|(e, _)| line(e)).collect()
    };
    Left {
        first: missing(first),
        near: missing(near.into_iter().filter(|(_, why)| why == SAME).collect()),
    }
}

#[cfg(test)]
mod tests;
