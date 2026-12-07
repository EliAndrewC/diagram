//! A FINDING FOLDED UNDER AN OPEN TASK'S BOX (477 T26): `make task-add FOLD_INTO=T<n>` writes a small finding as one line under open
//! T<n>'s box - [`FOLDED`] and the finding - in place of a box of its own (the GM 2026-12-06: fold small fixes that share a crate or
//! file group into one task). Read here by `make plan-section`, which prints a task's notes beside its section, so the task's builder
//! meets them; by `make task-add`, which places one ([`at`]); by the carry, which never drops one with a box the other side
//! removed (`land`'s `carry/settled.rs`); and by the tick, which keeps a LATE note ([`late`], 477 T37) open as a box of its own.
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

/// What opens a LATE note's mark (477 T37), after its finding: `make task-add FOLD_INTO=T<n>` writes a note so - `<finding> [late:
/// <who held T<n>>]` - where T<n> had a builder in flight when it was filed (a pool tree held it, or its hand-in waited on its
/// landing). That builder took its tree, and read its plan section, before the note was there, so its hand-in may not hold it: the
/// tick of T<n> keeps each such note open as a box of its own ([`late`]) rather than archive it with T<n>, unbuilt.
pub const LATE: &str = " [late: ";

/// One late note under a box: where its line starts, the line, its finding and who held the task when it was filed (the mark's words).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Late<'a> {
    pub at: usize,
    pub line: &'a str,
    pub finding: &'a str,
    pub who: &'a str,
}

/// Each late note under open `task`'s box in `text`: its mark [`LATE`], closed by `]` at the line's end.
#[must_use]
pub fn late<'a>(text: &'a str, task: &str) -> Vec<Late<'a>> {
    block(text, task)
        .into_iter()
        .filter_map(|(at, line)| {
            let note = line.strip_prefix(FOLDED)?.trim_end().strip_suffix(']')?;
            let cut = note.rfind(LATE)?;
            Some(Late {
                at,
                line,
                finding: note[..cut].trim_end(),
                who: &note[cut + LATE.len()..],
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
