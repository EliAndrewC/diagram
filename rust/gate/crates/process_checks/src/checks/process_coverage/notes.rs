// The reviewer notes read for their items: each GM block closed and with its id line immediately before it, each `##` or `###`
// section holding no block with its id line immediately after its heading, ids unique, and each item's words.
//
// A line inside a GM block is the GM's: a heading or an id line there is his text, not a mark of ours. An item's words run from its
// id line to the next id line or the next heading (`#` to `###`), whichever comes first; a section's first item begins at its
// heading, so the session's text before a section's first block joins that passage, and a blockless section's item is the whole
// section.
//
// A pointer line (`l7r_gate_core::quoted::pointer`) stands where a block stood before the GM's words moved to another file. It is
// read as that block, with the words it finds there, so that a concern quoted from them still stands in the item's words; a pointer
// that finds none is refused with its fix. A line after an id line that opens as a pointer and does not parse is read as a block
// too, so that the refusal names its malformed part and not the id line before it, which stands where it should.

use std::collections::BTreeMap;

// What the notes hold: their problems (each a line, its fix), each id with the place it is written (`<file>:<line>`), and each id's
// words.
pub(super) struct Notes {
    pub(super) problems: Vec<String>,
    pub(super) ids: Vec<(String, String)>,
    pub(super) words: BTreeMap<String, String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Open,
    Close,
    Id,
    // A heading's level, 1 to 3.
    Heading(usize),
    // A pointer to the GM's words, read as the block it points to.
    Pointer,
    // The line after an id line, opening as a pointer but not in its form.
    Malformed,
    Text,
}

// The id an id line writes, where the line is one.
pub(super) fn id_of(line: &str) -> Option<&str> {
    let id = line
        .trim()
        .strip_prefix("<!-- item: ")?
        .strip_suffix(" -->")?;
    super::well_formed(id).then_some(id)
}

fn is_open(line: &str) -> bool {
    let t = line.trim();
    t.starts_with("<!--") && t.ends_with("SOURCE: GM NOTES -->")
}

fn is_close(line: &str) -> bool {
    let t = line.trim();
    t.starts_with("<!--") && t.ends_with("END SOURCE -->")
}

fn level(line: &str) -> Option<usize> {
    let hashes = line.len() - line.trim_start_matches('#').len();
    ((1..=3).contains(&hashes) && line[hashes..].starts_with(' ')).then_some(hashes)
}

// Each line's kind, a line inside a GM block counted as text but its closing; and the blocks' problems.
fn kinds(lines: &[&str], file: &str, problems: &mut Vec<String>) -> Vec<Kind> {
    let mut open: Option<usize> = None;
    let mut out = Vec::with_capacity(lines.len());
    for (at, line) in lines.iter().enumerate() {
        let kind = if is_open(line) {
            if let Some(o) = open {
                problems.push(unclosed(file, o));
            }
            open = Some(at);
            Kind::Open
        } else if is_close(line) {
            if open.take().is_none() {
                problems.push(format!("{file}:{}: an END SOURCE line closes no GM block - take it out, or write the block's opening line before the words it closes", at + 1));
            }
            Kind::Close
        } else if open.is_some() {
            Kind::Text
        } else if id_of(line).is_some() {
            Kind::Id
        } else if l7r_gate_core::quoted::pointer(line).is_some() {
            Kind::Pointer
        } else if let Some(why) = malformed_after_id(lines, at, out.last()) {
            problems.push(format!("{file}:{}: {why}", at + 1));
            Kind::Malformed
        } else {
            level(line).map_or(Kind::Text, Kind::Heading)
        };
        out.push(kind);
    }
    if let Some(o) = open {
        problems.push(unclosed(file, o));
    }
    out
}

// The refusal of line `at` where it follows an id line (`before` the kind of the line above) and opens as a pointer it does not write.
// PROCESS: GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed
fn malformed_after_id(lines: &[&str], at: usize, before: Option<&Kind>) -> Option<String> {
    if before != Some(&Kind::Id) {
        return None;
    }
    let why = l7r_gate_core::quoted::malformed(lines[at])?;
    let id = id_of(lines[at - 1]).unwrap_or_default();
    Some(format!("the line after {id}'s id line opens as a pointer to the GM's words but does not parse: {why} - write it as {}", l7r_gate_core::quoted::FORM))
}

fn unclosed(file: &str, at: usize) -> String {
    format!("{file}:{}: a GM block opened here is not closed before the next opening or the file's end - write <!-- END SOURCE --> on the line after its last quoted line, outside his words", at + 1)
}

// `text` as words: each line's blockquote marks dropped, every run of whitespace one space. It is `core`'s, so that `make
// coverage-checked` compares a concern in the same way.
pub(super) use l7r_gate_core::quoted::flat;

// A GM block or a pointer standing for one, a malformed one too.
fn is_block(kind: Kind) -> bool {
    matches!(kind, Kind::Open | Kind::Pointer | Kind::Malformed)
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.every_item_ledgered
// The notes at `file`, `text` their content; `next` the id a new item takes, for the fixes; `read_file` a file's text by its path
// from the root, for the pointers.
pub(super) fn read(
    text: &str,
    file: &str,
    next: &str,
    read_file: &dyn Fn(&str) -> Option<String>,
) -> Notes {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let mut problems = Vec::new();
    let kinds = kinds(
        &lines.iter().map(String::as_str).collect::<Vec<_>>(),
        file,
        &mut problems,
    );
    // each pointer read as the block it points to, its words in its line's place
    // PROCESS: GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed
    for (at, kind) in kinds.iter().enumerate() {
        if *kind != Kind::Pointer {
            continue;
        }
        let at_ptr = l7r_gate_core::quoted::pointer(&lines[at])
            .unwrap_or_else(|| unreachable!("a pointer line"));
        match l7r_gate_core::quoted::words(&at_ptr, read_file) {
            Ok(w) => lines[at] = l7r_gate_core::quoted::block(&w),
            Err(why) => problems.push(format!("{file}:{}: the GM's words this line points to are not found: {why} - point it at the heading and the opening of his words as their file writes them", at + 1)),
        }
    }
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let headed = |at: usize| matches!(kinds[at], Kind::Heading(_));
    // the sections: each `##` or `###` heading and whether a block opens before the next heading
    let mut blockless = vec![false; lines.len()];
    for (at, kind) in kinds.iter().enumerate() {
        if let Kind::Heading(l) = kind {
            let end = (at + 1..lines.len())
                .find(|&i| headed(i))
                .unwrap_or(lines.len());
            let empty = !kinds[at + 1..end].iter().any(|k| is_block(*k));
            blockless[at] = *l > 1 && empty;
            if blockless[at] && kinds.get(at + 1) != Some(&Kind::Id) {
                problems.push(format!("{file}:{}: the section \"{}\" holds no GM block and has no id line after its heading - write <!-- item: {next} --> on the line after it, and append its UNCOVERED row to {}", at + 1, lines[at].trim_start_matches('#').trim(), super::LEDGER));
            }
        }
    }
    let mut ids: Vec<(String, String)> = Vec::new();
    let mut words = BTreeMap::new();
    let mut section_start = 0;
    let mut first_in_section = true;
    for (at, kind) in kinds.iter().enumerate() {
        match kind {
            Kind::Heading(_) => {
                section_start = at;
                first_in_section = true;
            }
            Kind::Open | Kind::Pointer if at == 0 || kinds[at - 1] != Kind::Id => {
                problems.push(format!("{file}:{}: a GM block has no id line before it - write <!-- item: {next} --> on the line before its opening, and append its UNCOVERED row to {}", at + 1, super::LEDGER));
            }
            Kind::Id => {
                let id = id_of(lines[at]).unwrap_or_default().to_owned();
                let marks = kinds.get(at + 1).is_some_and(|k| is_block(*k))
                    || (at > 0 && blockless[at - 1]);
                if !marks {
                    problems.push(format!("{file}:{}: the id line of {id} marks neither a GM block (on the line after it) nor a section holding none (its heading on the line before it) - move it to the line before its block's opening", at + 1));
                }
                if let Some((_, first)) = ids.iter().find(|(i, _)| *i == id) {
                    problems.push(format!("{file}:{}: {id} is written twice (first at {first}) - give this item a new id, {next}, and its own row", at + 1));
                } else {
                    let start = if first_in_section { section_start } else { at };
                    let end = (at + 1..lines.len())
                        .find(|&i| matches!(kinds[i], Kind::Id | Kind::Heading(_)))
                        .unwrap_or(lines.len());
                    words.insert(id.clone(), flat(&lines[start..end].join("\n")));
                }
                first_in_section = false;
                ids.push((id, format!("{file}:{}", at + 1)));
            }
            _ => {}
        }
    }
    Notes {
        problems,
        ids,
        words,
    }
}

// The notes in `files` (a head and its parts), each `(path, text)` read as [`read`] reads one, in order: an id written in an
// earlier file and again in a later one is refused at the later, and its words are the first file's.
pub(super) fn read_all(
    files: &[(String, String)],
    next: &str,
    read_file: &dyn Fn(&str) -> Option<String>,
) -> Notes {
    let mut all = Notes {
        problems: Vec::new(),
        ids: Vec::new(),
        words: BTreeMap::new(),
    };
    for (file, text) in files {
        let one = read(text, file, next, read_file);
        all.problems.extend(one.problems);
        let earlier = all.ids.len();
        for (id, at) in one.ids {
            if let Some((_, first)) = all.ids[..earlier].iter().find(|(i, _)| *i == id) {
                all.problems.push(format!("{at}: {id} is written twice (first at {first}) - give this item a new id, {next}, and its own row"));
            }
            all.ids.push((id, at));
        }
        for (id, w) in one.words {
            all.words.entry(id).or_insert(w);
        }
    }
    all
}
