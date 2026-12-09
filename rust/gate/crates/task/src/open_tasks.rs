//! A feature's open tasks read and written whole over its rolled-over parts (477 T330, `l7r_shared`'s
//! `speckit::archive::tasks_parts`): a writer that edits the whole text - the tick, whose box, late notes and GM's box may stand in
//! different files - reads it by [`read`] and writes it back by [`write`], each file taking its own stretch of the new text.
//!
//! THE STRETCHES: the whole text is tasks.md's head, each listed part's body in order, then what follows tasks.md's list. Every
//! stretch but the head opens at a task's column-0 line, so each is found again in the edited text by the first of its old task
//! lines the edit kept (an edit changes a box's mark, never its id). A stretch whose tasks are all gone is written empty, and
//! `tasks_parts::tidy` drops its part.

use std::path::{Path, PathBuf};

use l7r_shared::speckit::archive::tasks_parts::{self, END, MARK};
use l7r_shared::speckit::tasks::{id_key, line_id, OPEN};

/// The whole open tasks of feature directory `d`, its parts read in their place; tasks.md read strictly (a missing or unreadable
/// one is an error, as `make tick` raised it).
///
/// # Errors
/// A tasks.md that cannot be read.
pub fn read(d: &Path) -> Result<String, String> {
    let text = crate::read_strict(&d.join(OPEN))?;
    if tasks_parts::listed(&text).is_empty() {
        return Ok(text);
    }
    Ok(tasks_parts::full(d))
}

/// A part's opening line and the blank line after it.
fn opening(part: &str) -> &str {
    if !part.starts_with("<!-- Part ") {
        return "";
    }
    let first = part.find('\n').map_or(part.len(), |n| n + 1);
    let blank = usize::from(part[first..].starts_with('\n'));
    &part[..first + blank]
}

/// Where tasks.md's list ends, past the end line and the one blank line after it.
fn past_end(text: &str, end: usize) -> usize {
    let line = text[end..].find('\n').map_or(text.len(), |n| end + n + 1);
    line + usize::from(text[line..].starts_with('\n'))
}

/// The byte where the column-0 line of task `key` starts in `text`.
fn line_at(text: &str, key: &str) -> Option<usize> {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line_id(line).is_some_and(|id| id_key(id) == key) {
            return Some(at);
        }
        at += line.len();
    }
    None
}

/// Where a stretch `old` opens in `new`: by its first task line `new` still holds, less the bytes before that line in `old`.
fn anchor(old: &str, new: &str) -> Option<usize> {
    let mut at = 0;
    for line in old.split_inclusive('\n') {
        if let Some(id) = line_id(line) {
            if let Some(found) = line_at(new, &id_key(id)) {
                return found.checked_sub(at);
            }
        }
        at += line.len();
    }
    None
}

/// The whole open tasks `new` written back to feature directory `d`: tasks.md alone where it is not split, else each file its own
/// stretch ([`read`]'s order) - the parts that were emptied dropped after.
///
/// # Errors
/// A file that cannot be read or written.
pub fn write(d: &Path, new: &str) -> Result<(), String> {
    let path = d.join(OPEN);
    let text = crate::read_strict(&path)?;
    let (Some(mark), Some(end)) = (text.find(MARK), text.find(END)) else {
        return crate::write_file(&path, new.as_bytes());
    };
    let tail_at = past_end(&text, end);
    // the stretches as they stood: each part's (its path, opening and body), then tasks.md's tail
    let mut parts: Vec<(PathBuf, String, String)> = Vec::new();
    for rel in tasks_parts::listed(&text) {
        let p = d.join(&rel);
        let whole = std::fs::read_to_string(&p).unwrap_or_default();
        let open = opening(&whole).to_owned();
        let body = whole[open.len()..].to_owned();
        parts.push((p, open, body));
    }
    let tail = &text[tail_at..];
    // each stretch's start in `new`, in order; one found nowhere opens where the next one does
    let olds: Vec<&str> = parts
        .iter()
        .map(|(_, _, b)| b.as_str())
        .chain(std::iter::once(tail))
        .collect();
    let mut starts: Vec<Option<usize>> = olds.iter().map(|o| anchor(o, new)).collect();
    let mut next = new.len();
    for s in starts.iter_mut().rev() {
        let at = s.unwrap_or(next).min(next);
        *s = Some(at);
        next = at;
    }
    let starts: Vec<usize> = starts.into_iter().map(|s| s.unwrap_or(next)).collect();
    let ends: Vec<usize> = starts
        .iter()
        .skip(1)
        .copied()
        .chain(std::iter::once(new.len()))
        .collect();
    for (k, (p, open, _)) in parts.iter().enumerate() {
        let body = &new[starts[k]..ends[k]];
        crate::write_file(p, format!("{open}{body}").as_bytes())?;
    }
    let head = &new[..starts[0]];
    let list = &text[mark..tail_at];
    let tail = &new[starts[parts.len()]..];
    crate::write_file(&path, format!("{head}{list}{tail}").as_bytes())?;
    tasks_parts::tidy(d)?;
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests;
