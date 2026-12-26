use std::path::Path;

use super::{fewer, List, Shown, CHANGED, CHANGED_PROMPT};

// The block on a process change, of the tooling checklist's own page: which rule the work serves, what was tried before and the figures that
// will show how it went. Every tooling task filed carries it, whatever its types ([`List::attached`]), and one that serves no rule answers
// its first question alone. It is no type's list, so it is none of [`every`]. `make decide` refuses it unanswered (`answers/change.rs`). What it
// answers is judged by the criterion of `rule_first.rs`, and not as a type's list is.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked
pub const CHANGE: List = List {
    of: "Process change",
    page: "docs/process/tooling-checklist.md",
    light: None,
    shown: Some(Shown {
        by: "",
        with: "any work",
        without: "any work",
    }),
};

// How many tasks note which of the six questions on a process change altered the work: 20, a GUESS (529 FR-017).
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.first_tasks_say_what_changed
const NOTED_TASKS: usize = 20;

// Is a process change still to say which of its six questions altered the work? Counted over the task files as [`trial_wanted`] counts.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.first_tasks_say_what_changed
#[must_use]
pub fn noted_wanted(root: &Path) -> bool {
    fewer(root, NOTED_TASKS, &|text| {
        text.lines()
            .any(|l| l.starts_with(CHANGED) && !l.contains(CHANGED_PROMPT))
    })
}

#[cfg(test)]
mod tests;
