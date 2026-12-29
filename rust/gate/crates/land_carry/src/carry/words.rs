// The kinds of file whose added blocks are known ([`super::added`]), and the merge by words, which one rule still asks: the two copies of
// an archived plan section ([`super::sections::archived`]).
//
// The merge cuts each side into words and the whitespace between them. A word is a run of characters that are not whitespace, and each
// run of whitespace, line ends included, is a token of its own, so the merged text keeps every space and line break a side wrote. Each
// side's changes against the base are then applied together. It gives nothing where a change of one side reaches into the other's: both
// changed the same words, or one inserted inside what the other replaced. Of two insertions at one point both are kept, ours first.
//
// A change that both made is made once, and so it can lose an edit: of a base's "06 to 08", "07 and 08" and "06 and 08" give "07 and
// 08". For that, no conflict in a file is merged by it (S1587).

use karo_gate_core::difflib::{opcodes, Tag};

// The kinds of file in which both sides' added blocks can be kept.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Prose {
    // A Markdown file.
    Markdown,
    // A page of `docs/process/audits/`, a Markdown file whose paragraphs are each a finding of its own.
    Audit,
    // A Makefile, or a piece of one.
    Makefile,
    // A Rust source.
    Rust,
}

// The kind of the file at `path`, or None for any other file.
pub fn kind(path: &str) -> Option<Prose> {
    let name = path.rsplit('/').next().unwrap_or(path);
    if name == "Makefile" || karo_text::makefile::piece(path) {
        return Some(Prose::Makefile);
    }
    match name.rsplit_once('.').map(|(_, ext)| ext) {
        Some("md") if path.starts_with("docs/process/audits/") => Some(Prose::Audit),
        Some("md") => Some(Prose::Markdown),
        Some("rs") => Some(Prose::Rust),
        _ => None,
    }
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

// The three sides merged by words, or `None` where both changed the same ones.
pub fn merged(base: &str, ours: &str, theirs: &str) -> Option<String> {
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
            return None;
        }
        out += &b[at..edit.from].concat();
        out += &edit.with.concat();
        at = edit.to;
    }
    Some(out + &b[at..].concat())
}
