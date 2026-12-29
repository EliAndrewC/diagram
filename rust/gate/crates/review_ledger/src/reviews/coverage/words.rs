// An item's original words, as the coverage bundle gives them to its agent:
//
// - a passage of the notes (its id line immediately before a `<!-- SOURCE: GM NOTES -->` opening): from the line after its id line to
//   the next item's id line or the next heading (`#` to `###`), whichever comes first, so its block and the session's text after it. A
//   section's first passage begins at the line after the section's heading, so the session's text before the block joins it; so does
//   the first passage of a part of the notes, after the part's `#` title;
// - a section of the notes (its id line immediately after a heading, no block after it): its heading to the next heading;
// - a split child (`split_from`): its anchor, which quotes the words of its concern whole;
// - an item outside the notes: its anchor read in its source. `line N: "..."` is the paragraph holding line N in a Markdown file, that
//   line alone in any other (a `.jsonl` record, a code comment). A heading's text is the section it opens, to the next heading of its
//   level or above. Quoted first words are the paragraph (or line) holding them. Each is the smallest unit that holds the anchor's
//   concern whole.
//
// Id lines are left out of the words: they are the ledger's markers, not the GM's or the session's text. Where an anchor is not found,
// that is said in the words' place, and nothing is guessed.
//
// A pointer line of the notes (`karo_gate_core::quoted::pointer`) stands where the GM's words themselves are kept in another file. It is
// given as the block it points to, his words read there; a pointer that finds none leaves the item no words, and why.

use std::path::Path;

use karo_gate_core::quoted;
use karo_gate_core::spec_dir::found;

use super::Row;

// The item an id line of the notes names.
fn id_line(line: &str) -> Option<&str> {
    line.trim()
        .strip_prefix("<!-- item: ")?
        .strip_suffix(" -->")
        .map(str::trim)
}

// A heading's level and text, for a line that opens `#`s and a space.
fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.chars().take_while(|c| *c == '#').count();
    let text = line.get(level..)?.strip_prefix(' ')?;
    (level > 0).then_some((level, text.trim()))
}

// A heading of the notes' sections, at either level they use (`##` or `###`).
fn section_heading(line: &str) -> bool {
    heading(line).is_some_and(|(level, _)| level == 2 || level == 3)
}

// A line no item's words run past: a section's heading, or the `#` title a part of the notes opens with.
fn bounds_words(line: &str) -> bool {
    heading(line).is_some_and(|(level, _)| level <= 3)
}

// The lines `from..to` joined, id lines left out and blank lines trimmed off both ends.
fn joined(lines: &[&str], from: usize, to: usize) -> String {
    let kept: Vec<&str> = lines[from..to]
        .iter()
        .copied()
        .filter(|l| id_line(l).is_none())
        .collect();
    kept.join("\n").trim_matches('\n').trim_end().to_owned()
}

// What the bundle gives of an item: the heading it stands under (for the reader's bearings) and its words, or why it has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub under: Option<String>,
    pub text: Result<String, String>,
}

// An item of the notes by its written id line; `read` gives a file's text by its path from the root, for a pointer's words.
pub(super) fn of_notes(notes: &str, id: &str, read: &dyn Fn(&str) -> Option<String>) -> Words {
    let lines: Vec<&str> = notes.lines().collect();
    let Some(at) = lines.iter().position(|l| id_line(l) == Some(id)) else {
        return Words {
            under: None,
            text: Err(format!("no `<!-- item: {id} -->` line in the notes")),
        };
    };
    let head = lines[..at].iter().rposition(|l| section_heading(l));
    let under = head.map(|h| lines[h].trim().to_owned());
    let next_heading = |from: usize| {
        lines[from..]
            .iter()
            .position(|l| bounds_words(l))
            .map_or(lines.len(), |p| from + p)
    };
    let opens_block = lines.get(at + 1).is_some_and(|l| {
        l.trim_start().starts_with("<!-- SOURCE: GM NOTES") || quoted::pointer(l).is_some()
    });
    if let Some(h) = head.filter(|h| *h + 1 == at && !opens_block) {
        return Words {
            under,
            text: Ok(joined(&lines, h, next_heading(at + 1))),
        };
    }
    // PROCESS: GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed
    let pointed = match lines.get(at + 1).and_then(|l| quoted::pointer(l)) {
        Some(p) => match quoted::words(&p, read) {
            Ok(w) => Some((lines[at + 1].trim_end(), quoted::block(&w))),
            Err(why) => {
                return Words {
                    under,
                    text: Err(format!(
                        "the GM's words {id} points to are not found: {why}"
                    )),
                }
            }
        },
        None => None,
    };
    let first = lines[..at]
        .iter()
        .rposition(|l| bounds_words(l))
        .map_or(0, |b| b + 1);
    let start = if lines[first..at].iter().any(|l| id_line(l).is_some()) {
        at + 1
    } else {
        first
    };
    let end = lines[at + 1..]
        .iter()
        .position(|l| bounds_words(l) || id_line(l).is_some())
        .map_or(lines.len(), |p| at + 1 + p);
    let text = joined(&lines, start, end);
    Words {
        under,
        text: Ok(match pointed {
            Some((line, block)) => text.replacen(line, &block, 1),
            None => text,
        }),
    }
}

// An anchor's words with its quotes and a trailing ellipsis taken off, for a search.
fn bare(anchor: &str) -> &str {
    let t = anchor.trim();
    let t = t.strip_suffix("\"").unwrap_or(t);
    let t = t.strip_prefix('"').unwrap_or(t);
    t.trim_end_matches("...").trim()
}

// The paragraph (bounded by blank lines and headings) holding line `at` of a Markdown file; the line alone in any other.
fn around(lines: &[&str], at: usize, markdown: bool) -> String {
    if !markdown {
        return lines[at].trim_end().to_owned();
    }
    let blank = |l: &&str| l.trim().is_empty() || heading(l).is_some();
    let from = lines[..at].iter().rposition(blank).map_or(0, |p| p + 1);
    let to = lines[at + 1..]
        .iter()
        .position(blank)
        .map_or(lines.len(), |p| at + 1 + p);
    joined(lines, from, to)
}

// An item outside the notes, by its anchor in its source.
pub(super) fn of_source(root: &Path, row: &Row) -> Words {
    let none = |why: String| Words {
        under: None,
        text: Err(why),
    };
    let Ok(text) = std::fs::read_to_string(root.join(found(root, &row.source))) else {
        return none(format!("{} cannot be read", row.source));
    };
    let lines: Vec<&str> = text.lines().collect();
    let markdown = Path::new(&row.source)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("md"));
    if let Some((n, _)) = row
        .anchor
        .strip_prefix("line ")
        .and_then(|r| r.split_once(':'))
    {
        return match n.trim().parse::<usize>() {
            Ok(n) if (1..=lines.len()).contains(&n) => Words {
                under: None,
                text: Ok(around(&lines, n - 1, markdown)),
            },
            _ => none(format!("{} has no line {n}", row.source)),
        };
    }
    let words = bare(&row.anchor);
    if words.is_empty() {
        return none(format!("{}'s anchor is empty", row.id));
    }
    let opens = lines.iter().enumerate().find_map(|(i, l)| {
        heading(l)
            .filter(|(_, t)| !t.is_empty() && (row.anchor.starts_with(t) || t.starts_with(words)))
            .map(|(level, _)| (i, level))
    });
    if let Some((i, level)) = opens {
        let end = lines[i + 1..]
            .iter()
            .position(|l| heading(l).is_some_and(|(lv, _)| lv <= level))
            .map_or(lines.len(), |p| i + 1 + p);
        return Words {
            under: None,
            text: Ok(joined(&lines, i, end)),
        };
    }
    match lines.iter().position(|l| l.contains(words)) {
        Some(i) => Words {
            under: None,
            text: Ok(around(&lines, i, markdown)),
        },
        None => none(format!(
            "{}'s anchor is not found in {}",
            row.id, row.source
        )),
    }
}
