// A conflict in prose, merged by words. The registry rows, help lines and comment paragraphs that two tasks each add words to are
// often one very long line, and a merge by lines calls two separate additions to such a line one conflict. Here each side of a hunk
// is cut into words and the whitespace between them. A word is a run of characters that are not whitespace, and each run of
// whitespace, line ends included, is a token of its own, so the merged text keeps every space and line break a side wrote. Each
// side's changes against the base are then applied together.
//
// It never chooses between the sides. It stops where a change of one side reaches into the other's: both changed the same words, or
// one inserted inside what the other replaced. A change that both made is made once. Of two insertions at one point both are kept,
// ours first.
//
// It never touches code. Every line of the hunk, on all three sides and in the result, must be a prose line of its file's kind
// ([`Prose`]), and a Makefile help line must have the same target and prerequisites (what stands before its `##`) on every side.
//
// Whole lines that one side adds beside a line the other reworded need no rule of their own, being an insertion of words too.

use l7r_gate_core::difflib::{opcodes, Tag};

// The kinds of file whose prose is merged by words.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Prose {
    // A Markdown file, where every line is prose.
    Markdown,
    // A Makefile, where a comment line is prose, and so is the ` ## ` help on a target's line.
    Makefile,
    // A Rust source, where a line that is wholly a comment is prose.
    Rust,
}

// The kind of the file at `path`, or None where its prose is not merged by words.
pub fn kind(path: &str) -> Option<Prose> {
    let name = path.rsplit('/').next().unwrap_or(path);
    if name == "Makefile" || l7r_text::makefile::piece(path) {
        return Some(Prose::Makefile);
    }
    match name.rsplit_once('.').map(|(_, ext)| ext) {
        Some("md") => Some(Prose::Markdown),
        Some("rs") => Some(Prose::Rust),
        _ => None,
    }
}

// The part of a prose line that is not prose: a help line's target and prerequisites, and "" for every other prose line. None where
// `line` is no prose line of `kind`.
fn fixed(line: &str, kind: Prose) -> Option<&str> {
    match kind {
        Prose::Markdown => Some(""),
        Prose::Rust => line.trim_start().starts_with("//").then_some(""),
        Prose::Makefile if line.starts_with('#') => Some(""),
        Prose::Makefile if line.starts_with('\t') => None,
        Prose::Makefile => line.split_once(" ## ").map(|(head, _)| head),
    }
}

// The fixed parts of a side's lines without the empty ones, or an error naming the first line that is no prose.
fn fixed_parts(text: &str, kind: Prose) -> Result<Vec<&str>, String> {
    let mut parts = Vec::new();
    for line in text.lines() {
        match fixed(line, kind) {
            Some("") => {}
            Some(head) => parts.push(head),
            None => return Err(format!("a line that is not prose: {}", brief(line))),
        }
    }
    Ok(parts)
}

// The opening of a text, short enough for a message.
fn brief(text: &str) -> String {
    let short: String = text.trim().chars().take(60).collect();
    format!("`{short}`")
}

// `text` as its words and the runs of whitespace between them, in order. Joined, they are `text` again.
pub fn tokens(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut space = None;
    for (at, c) in text.char_indices() {
        if space.is_some_and(|was| was != c.is_whitespace()) {
            out.push(&text[start..at]);
            start = at;
        }
        space = Some(c.is_whitespace());
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

const STRAYED: &str = "the merged words are no longer prose lines of the file";

// One change of a side: the base tokens `from..to` replaced by `with`.
#[derive(PartialEq, Eq)]
struct Edit<'t> {
    from: usize,
    to: usize,
    with: &'t [&'t str],
}

fn edits<'t>(base: &[&str], side: &'t [&'t str]) -> Vec<Edit<'t>> {
    opcodes(base, side)
        .into_iter()
        .filter(|op| op.0 != Tag::Equal)
        .map(|(_, from, to, j1, j2)| Edit {
            from,
            to,
            with: &side[j1..j2],
        })
        .collect()
}

// Merges the three sides of one hunk by words.
//
// # Errors
//
// Why the hunk is left to a hand.
pub fn merged(base: &str, ours: &str, theirs: &str, kind: Prose) -> Result<String, String> {
    let held = fixed_parts(base, kind)?;
    if fixed_parts(ours, kind)? != held || fixed_parts(theirs, kind)? != held {
        return Err("a side changed a help line's target, not only its words".to_owned());
    }
    let (b, o, t) = (tokens(base), tokens(ours), tokens(theirs));
    let mut all = edits(&b, &o);
    // the sort is stable, so where both sides insert at one point our insertion stays first
    all.extend(edits(&b, &t));
    all.sort_by_key(|e| (e.from, e.to));
    all.dedup();
    let mut out = String::new();
    let mut at = 0;
    for edit in &all {
        if edit.from < at {
            return Err(format!(
                "both sides changed the same words: {}",
                brief(&b[edit.from..at].concat())
            ));
        }
        out += &b[at..edit.from].concat();
        out += &edit.with.concat();
        at = edit.to;
    }
    out += &b[at..].concat();
    // A safeguard no test reaches: every side held the same fixed parts and only words moved, so the result is prose too.
    let kept = fixed_parts(&out, kind).is_ok_and(|parts| parts == held);
    // The message is built eagerly, since a closure here would be a line that no test can cover.
    kept.then_some(out).ok_or(STRAYED.to_owned())
}
