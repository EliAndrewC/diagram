//! A FINDING FOLDED UNDER AN OPEN TASK'S BOX (477 T26): `make task-add FOLD_INTO=T<n>` writes a small finding as one line under open
//! T<n>'s box - [`FOLDED`] and the finding - in place of a box of its own (the GM 2026-12-06: fold small fixes that share a crate or
//! file group into one task). Read here by `make plan-section`, which prints a task's notes beside its section, so the task's builder
//! meets them; by `make task-add`, which places one ([`at`]); and by the carry, which never drops one with a box the other side
//! removed (`land`'s `carry/settled.rs`).
//!
//! WHERE: after the box's own lines (its `research:` line, a physical task's boxes, earlier notes), before a `verify:` line - `make
//! tick` keeps only box lines after its `verify:` line, so a note below one would be cut at the tick.

use l7r_shared::speckit::tasks::{id_key, line_id};

/// What opens a folded finding's line under a box.
pub const FOLDED: &str = "      folded in: ";

/// Does `line` continue the list line over it?
fn under(line: &str) -> bool {
    line.starts_with([' ', '\t']) && !line.trim().is_empty()
}

/// Is `line` the open box of `task`?
fn opens(line: &str, task: &str) -> bool {
    line.starts_with("- [ ] ") && line_id(line).is_some_and(|id| id_key(id) == id_key(task))
}

/// Each line of open `task`'s block in `text`: its byte offset and the line, its box first; empty where `task` has no open box.
fn block<'a>(text: &'a str, task: &str) -> Vec<(usize, &'a str)> {
    let mut out = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if (out.is_empty() && opens(line, task)) || (!out.is_empty() && under(line)) {
            out.push((offset, line));
        } else if !out.is_empty() {
            break;
        }
        offset += line.len();
    }
    out
}

/// The byte of `text` where a note under open `task`'s box goes (the module's WHERE), none where `task` has no open box.
#[must_use]
pub fn at(text: &str, task: &str) -> Option<usize> {
    let lines = block(text, task);
    let verify = lines
        .iter()
        .find(|(_, l)| l.trim_start().starts_with("verify:"));
    verify
        .or(lines.last())
        .map(|(at, l)| if verify.is_some() { *at } else { at + l.len() })
}

/// The findings folded under open `task`'s box in `text`, in order.
#[must_use]
pub fn notes<'a>(text: &'a str, task: &str) -> Vec<&'a str> {
    block(text, task)
        .into_iter()
        .filter_map(|(_, l)| l.strip_prefix(FOLDED).map(str::trim_end))
        .collect()
}

#[cfg(test)]
mod tests;
