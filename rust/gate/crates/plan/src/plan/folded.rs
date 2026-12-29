// A finding folded under an open task's box: `make task-add FOLD_INTO=T<n>` writes a small finding as one line under open T<n>'s box -
// [`FOLDED`] and the finding - in place of a box of its own, so that small fixes that share a crate or file group are built as one task.
// Read by `make plan-section`, which prints a task's notes beside its section, so the task's builder meets them; by `make task-add`, which
// places one ([`at`]); by the carry, which never drops one with a box the other side removed
// (`rust/gate/crates/land_carry/src/carry/settled.rs`); and by the tick, which keeps a late note ([`late`]) open as a box of its own.
//
// A note goes after the box's own lines (its `research:` line, a physical task's boxes, earlier notes) and before a `verify:` line: `make
// tick` keeps only box lines after its `verify:` line, so a note below one would be cut at the tick.

use karo_records::features::task_file::split;
use karo_records::features::task_view::{notes_of, with_notes};
use karo_records::features::tasks::{id_key, line_id};

// What opens a folded finding's line under a box, and in the text of a task that is a file of its own.
pub use karo_records::features::task_view::FOLDED;

// Does `line` continue the list line over it?
fn under(line: &str) -> bool {
    line.starts_with([' ', '\t']) && !line.trim().is_empty()
}

// Is `line` the open box of `task`?
fn opens(line: &str, task: &str) -> bool {
    line.starts_with("- [ ] ") && line_id(line).is_some_and(|id| id_key(id) == id_key(task))
}

// Each line of open `task`'s block in `text`: its byte offset and the line, its box first; empty where `task` has no open box.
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

// The byte of `text` where a note under open `task`'s box goes (the place the module's opening gives), none where `task` has no open box.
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

// The findings folded under open `task`'s box in `text`, in order.
#[must_use]
pub fn notes<'a>(text: &'a str, task: &str) -> Vec<&'a str> {
    block(text, task)
        .into_iter()
        .filter_map(|(_, l)| l.strip_prefix(FOLDED).map(str::trim_end))
        .collect()
}

// The file `whole` of `task` with its notes as `edit` leaves them, `edit` being given them as they stand under a box, the box's line first.
//
// # Errors
// Every fault that leaves its header unread.
pub fn in_file(
    whole: &str,
    task: &str,
    edit: impl FnOnce(&str) -> String,
) -> Result<String, String> {
    let (_, text) = split(whole).map_err(|why| why.join("; "))?;
    let edited = edit(&format!(
        "- [ ] {task}\n{}",
        notes_of(text.trim_start_matches('\n')).0
    ));
    let notes = edited.split_once('\n').map_or("", |(_, notes)| notes);
    with_notes(whole, notes).map_err(|why| why.join("; "))
}

// What opens a late note's mark, after its finding: `make task-add FOLD_INTO=T<n>` writes a note so - `<finding> [late: <who held T<n>>]` -
// where T<n> had a builder in flight when it was filed (a pool tree held it, or its hand-in waited on its landing). That builder took its
// tree, and read its plan section, before the note was there, so its hand-in may not hold it: the tick of T<n> keeps each such note open as
// a box of its own ([`late`]) rather than archive it with T<n>, unbuilt.
pub const LATE: &str = " [late: ";

// One late note under a box: where its line starts, the line, its finding and who held the task when it was filed (the mark's words).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Late<'a> {
    pub at: usize,
    pub line: &'a str,
    pub finding: &'a str,
    pub who: &'a str,
}

// Each late note under open `task`'s box in `text`: its mark [`LATE`], closed by `]` at the line's end.
#[must_use]
pub fn late<'a>(text: &'a str, task: &str) -> Vec<Late<'a>> {
    block(text, task)
        .into_iter()
        .filter_map(|(at, line)| {
            let (finding, who) = marked_as(line.strip_prefix(FOLDED)?.trim_end())?;
            Some(Late {
                at,
                line,
                finding,
                who,
            })
        })
        .collect()
}

// A note's finding and its late mark's words, none where it carries no mark.
fn marked_as(note: &str) -> Option<(&str, &str)> {
    let note = note.strip_suffix(']')?;
    let cut = note.rfind(LATE)?;
    Some((note[..cut].trim_end(), &note[cut + LATE.len()..]))
}

// The findings folded under open `task`'s box in `text`, in order, a late note's mark cut: what a note is known by, marked or not, so that
// a hand-in's commit and a tick's text can be matched note by note.
#[must_use]
pub fn findings<'a>(text: &'a str, task: &str) -> Vec<&'a str> {
    notes(text, task)
        .into_iter()
        .map(|n| marked_as(n).map_or(n, |(finding, _)| finding))
        .collect()
}

// `text` with each note under open `task`'s box that `with` rewrites - given its finding and its mark's words, none where plain -
// put as `with` gives it, its line's end kept.
fn rewritten(
    text: &str,
    task: &str,
    with: impl Fn(&str, Option<&str>) -> Option<String>,
) -> String {
    let mut out = text.to_owned();
    for (at, line) in block(text, task).into_iter().rev() {
        let Some(body) = line.strip_prefix(FOLDED) else {
            continue;
        };
        let note = body.trim_end();
        let (finding, who) = marked_as(note).map_or((note, None), |(f, w)| (f, Some(w)));
        if let Some(new) = with(finding, who) {
            let end = &body[note.len()..];
            out.replace_range(at..at + line.len(), &format!("{FOLDED}{new}{end}"));
        }
    }
    out
}

// `text` with the late mark cut from each late note under open `task`'s box whose finding `held` names: a builder whose own tree held the
// note had it in front of it in `make plan-section`, so its hand-in holds it built, and the tick archives it with the task as a plain note.
#[must_use]
pub fn unmarked(text: &str, task: &str, held: &[&str]) -> String {
    rewritten(text, task, |finding, who| {
        (who.is_some() && held.contains(&finding)).then(|| finding.to_owned())
    })
}

// `text` with each plain note under open `task`'s box whose finding `held` does not name marked late, `who` its mark's words: a note the
// task's hand-in's commit did not hold was filed after it, so its builder never saw it.
#[must_use]
pub fn marked(text: &str, task: &str, held: &[&str], who: &str) -> String {
    rewritten(text, task, |finding, mark| {
        (mark.is_none() && !held.contains(&finding)).then(|| format!("{finding}{LATE}{who}]"))
    })
}

#[cfg(test)]
mod tests;
