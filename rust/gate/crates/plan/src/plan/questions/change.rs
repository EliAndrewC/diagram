use super::{List, Shown};

// The block on a process change, of the tooling checklist's own page: which rule the work serves, what was tried before and the figures that
// will show how it went. Every tooling task filed carries it, whatever its types ([`List::attached`]), and one that serves no rule answers
// its first question alone. It is no type's list, so it is none of [`every`]. ON TRIAL until 529 T05: no tool refuses it unanswered, and no
// reviewer is told to judge it.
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

#[cfg(test)]
mod tests;
