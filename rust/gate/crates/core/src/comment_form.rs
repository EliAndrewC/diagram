// ONE RUST COMMENT FORM (477 T576, the GM 2026-12-15: "there are big costs over time to having multiple ways of doing things in a
// project"): plain `//` everywhere, no `///` or `//!`. What a comment says is the same in any of the three - a reader takes the
// comment lines directly above an item as its doc and a file's top-of-file comment block as its module header - so the readers
// share `text`, `module_header` and `item_doc` here, and `doc_marks` finds a real `///` or `//!` (never one inside a string
// literal) for `check comment-form`, which refuses a new one and rewrites it with `plain`. The old forms still read the same
// until the workspace's are swept: a `//!` line is a module-header line wherever it stands, and ends an item's comment run.

use crate::codeid::{find, raw_open};

// What a comment line says, its marker dropped (`//`, `///` or `//!`, then one space), or None for a line that is not a comment.
// `////` is a plain comment whose text opens with `//`, as rustdoc reads it.
#[must_use]
pub fn text(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix("//")?;
    let rest = match rest.as_bytes() {
        [b'!', ..] => &rest[1..],
        [b'/', next, ..] if *next != b'/' => &rest[1..],
        [b'/'] => "",
        _ => rest,
    };
    Some(rest.strip_prefix(' ').unwrap_or(rest))
}

// Whether `line` is an old-form module doc line (`//!`).
fn module_mark(line: &str) -> bool {
    line.trim_start().starts_with("//!")
}

// A file's module header: its top-of-file comment block, read only where a blank line, an inner attribute (`#![`) or the file's end
// follows it - a block that runs straight into an item is that item's doc. A file still holding the old `//!` form is read as
// rustdoc read it: every `//!` line, wherever it stands.
#[must_use]
pub fn module_header(source: &str) -> String {
    let lines: Vec<&str> = source.lines().collect();
    if lines.iter().any(|l| module_mark(l)) {
        return lines
            .iter()
            .filter(|l| module_mark(l))
            .filter_map(|l| text(l))
            .collect::<Vec<_>>()
            .join("\n");
    }
    let run = lines.iter().take_while(|l| text(l).is_some()).count();
    let after = lines.get(run).map(|l| l.trim_start());
    if run == 0 || after.is_some_and(|l| !l.is_empty() && !l.starts_with("#![")) {
        return String::new();
    }
    lines[..run]
        .iter()
        .filter_map(|l| text(l))
        .collect::<Vec<_>>()
        .join("\n")
}

// The doc of the item whose first line is `lines[at]`: the comment lines directly above it, through its attributes (`#[`), to the
// first blank line, line of code or old-form module line (`//!`), in their order.
#[must_use]
pub fn item_doc<'a>(lines: &[&'a str], at: usize) -> Vec<&'a str> {
    let mut doc: Vec<&str> = lines[..at.min(lines.len())]
        .iter()
        .rev()
        .take_while(|l| {
            let t = l.trim_start();
            t.starts_with("#[") || (text(t).is_some() && !module_mark(t))
        })
        .filter_map(|l| text(l))
        .collect();
    doc.reverse();
    doc
}

// Each real doc comment of a Rust source: its line (1 on), the char offset of its marker, and the marker (`///` or `//!`). A string,
// raw string, char literal or block comment holding one is skipped, so a test's fixture text is never read as one.
#[must_use]
pub fn doc_marks(source: &str) -> Vec<(usize, usize, &'static str)> {
    let s: Vec<char> = source.chars().collect();
    let stop = s.len();
    let mut out = Vec::new();
    let (mut i, mut line) = (0, 1);
    let skip_to = |i: &mut usize, line: &mut usize, end: usize| {
        *line += s[*i..end.min(stop)].iter().filter(|c| **c == '\n').count();
        *i = end;
    };
    while i < stop {
        let c = s[i];
        if s[i..].starts_with(&['/', '/']) {
            let mark = match (s.get(i + 2), s.get(i + 3)) {
                (Some('!'), _) => Some("//!"),
                (Some('/'), next) if next != Some(&'/') => Some("///"),
                _ => None,
            };
            if let Some(mark) = mark {
                out.push((line, i, mark));
            }
            let end = find(&s, &['\n'], i).unwrap_or(stop);
            skip_to(&mut i, &mut line, end);
        } else if s[i..].starts_with(&['/', '*']) {
            let (mut depth, mut j) = (1, i + 2);
            while j < stop && depth > 0 {
                if s[j..].starts_with(&['/', '*']) {
                    depth += 1;
                    j += 2;
                } else if s[j..].starts_with(&['*', '/']) {
                    depth -= 1;
                    j += 2;
                } else {
                    j += 1;
                }
            }
            skip_to(&mut i, &mut line, j);
        } else if let Some((hashes, text_at)) = Some(c)
            .filter(|c| matches!(c, 'r' | 'b'))
            .filter(|_| i == 0 || !(s[i - 1].is_alphanumeric() || s[i - 1] == '_'))
            .and_then(|_| raw_open(&s, i))
        {
            let close: Vec<char> = std::iter::once('"')
                .chain(std::iter::repeat_n('#', hashes))
                .collect();
            let end = find(&s, &close, text_at).map_or(stop, |at| at + 1 + hashes);
            skip_to(&mut i, &mut line, end);
        } else if c == '"' {
            let mut j = i + 1;
            while j < stop && s[j] != '"' {
                j += if s[j] == '\\' { 2 } else { 1 };
            }
            skip_to(&mut i, &mut line, j + 1);
        } else if c == '\'' {
            // a char literal ('x', '\n', '\u{..}'), else a lifetime or label, which holds no comment
            let end = if s.get(i + 1) == Some(&'\\') {
                find(&s, &['\''], i + 3).map_or(stop, |at| at + 1)
            } else if s.get(i + 2) == Some(&'\'') {
                i + 3
            } else {
                i + 1
            };
            skip_to(&mut i, &mut line, end);
        } else {
            line += usize::from(c == '\n');
            i += 1;
        }
    }
    out
}

// `source` with the doc comments `doc_marks` finds on the lines `keep` lets through rewritten to `//`, the marker's third character
// dropped (`/// a` and `//! a` become `// a`), every other byte as it stood.
#[must_use]
pub fn plain(source: &str, keep: &dyn Fn(usize) -> bool) -> String {
    let drop: std::collections::BTreeSet<usize> = doc_marks(source)
        .into_iter()
        .filter(|(line, _, _)| keep(*line))
        .map(|(_, at, _)| at + 2)
        .collect();
    source
        .chars()
        .enumerate()
        .filter(|(i, _)| !drop.contains(i))
        .map(|(_, c)| c)
        .collect()
}

#[cfg(test)]
mod tests;
