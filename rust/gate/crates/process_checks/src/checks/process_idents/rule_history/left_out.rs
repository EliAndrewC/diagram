// WHICH EARLIER ATTEMPTS AN ANSWER DOES NOT NAME: `--rule-history --left-out TASK ANSWERS <IDENT>.<rule> ROOT [FILE ...]`, asked by `make
// decide` before a review is sent. WHY: the reviewer runs the same command, so a builder who left an entry out paid a whole round to be told
// of it: 32 of 90 first rounds on a rule judged alone were blocked for an attempt (S2095, 2026-12-26).
//
// Two parts, each entry on a line of its own and with nothing said where a part is empty: what is to be read first, and what is near in the
// rule's own decision. Those that are near by the files' citations alone are left to
// the command itself: up to 320 entries, most of them of other troubles.
//
// An entry is named by a task or a reviewer note of its heading, or, where its heading gives none, by its day. The task's own entry is none.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{all, parted, tasks, Entry, NOTE, SAME};

pub(super) const FLAG: &str = "--left-out";

// A feature's task as a file's field gives it, `F529.T05`, where an entry's heading says `529 T05`.
static DOTTED: LazyLock<Regex> = LazyLock::new(|| {
    l7r_text::regex::build(r"\bF(\d{3})\.(?=T\d)").unwrap_or_else(|e| unreachable!("{e}"))
});

// Does `said` name `e`?
fn named(e: &Entry, said: &str) -> bool {
    let from = e.sources();
    if from.is_empty() {
        return !e.day().is_empty() && said.contains(e.day());
    }
    let mut told = tasks(said);
    let notes = NOTE.find_iter(said).map_while(Result::ok);
    told.extend(notes.map(|m| m.as_str().to_owned()));
    !from.is_disjoint(&told)
}

// The entries of `of` that neither are `task`'s own nor are named in `said`, a line each.
fn missing(of: &[(&Entry, String)], task: &str, said: &str) -> Vec<String> {
    of.iter()
        .filter(|(e, _)| !e.sources().contains(task) && !named(e, said))
        .map(|(e, _)| format!("- {}: {} {}\n", e.ident, e.heading, e.at))
        .collect()
}

pub(super) fn report(
    root: &Path,
    rule: (&str, &str),
    files: &[String],
    (task, said): (&str, &str),
) -> String {
    let said = DOTTED.replace_all(said, "$1 ");
    let entries = all(root);
    let (first, near) = parted(root, &entries, rule, files);
    let near = near.into_iter().filter(|(_, why)| why == SAME).collect();
    let mut md = String::new();
    for (title, of) in [("FIRST", first), ("NEAR", near)] {
        let lines = missing(&of, task, &said);
        if !lines.is_empty() {
            md += &format!("{title}: {}\n{}", lines.len(), lines.concat());
        }
    }
    md
}

#[cfg(test)]
mod tests;
