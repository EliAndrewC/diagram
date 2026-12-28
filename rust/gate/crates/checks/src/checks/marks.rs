// A reason written as a mark at the code it speaks of: a comment line that opens with a scan's own words, as `// <WORDS>: <the rest>`.
//
// A mark stands directly above the statement or the item it speaks of and covers that alone, so it moves and goes with it. One in the
// comment that opens a file covers the whole file. Read by `main_refs` and `documents/escape_records`, which kept these reasons in a
// table apart from the code, stale whenever the code moved (S2658).

use std::ops::Range;

// One mark: the number of its line from 1, what follows its words, and the lines it covers, counted from 0.
pub(super) struct Mark<'a> {
    pub(super) line: usize,
    pub(super) says: &'a str,
    pub(super) covers: Range<usize>,
}

// What a comment opens with in Rust, or in a script or a recipe.
pub(super) fn sign(rust: bool) -> &'static str {
    if rust {
        "//"
    } else {
        "#"
    }
}

// The marks of `lines` that open with `words`.
pub(super) fn marks<'a>(rust: bool, lines: &[&'a str], words: &str) -> Vec<Mark<'a>> {
    let comment = |l: &&str| l.trim_start().starts_with(sign(rust));
    let header = lines.iter().take_while(|l| comment(l)).count();
    // in Rust a blank line ends a file's own comment; without one the comment is the first item's
    let whole = !rust || lines.get(header).is_none_or(|l| l.trim().is_empty());
    let says = |l: &'a str| {
        let text = l.trim_start().strip_prefix(sign(rust))?.trim_start();
        Some(text.strip_prefix(words)?.strip_prefix(':')?.trim())
    };
    let found = lines.iter().enumerate();
    found
        .filter_map(|(n, l)| {
            // asked first: few lines are marks, and what one covers is a walk of its own
            let says = says(l)?;
            let covers = if whole && n < header {
                0..lines.len()
            } else {
                let from = n + lines[n..].iter().take_while(|l| comment(l)).count();
                from..end(rust, lines, from)
            };
            Some(Mark {
                line: n + 1,
                says,
                covers,
            })
        })
        .collect()
}

// The line after the statement or item that opens on line `from`: in Rust, as the formatter sets it out, its last line stands no deeper
// than its first and closes it; in a script a line goes on while it ends in a backslash, and a line at the margin takes in the lines below it that a tab
// opens, as a target does its recipe.
fn end(rust: bool, lines: &[&str], from: usize) -> usize {
    let indent = |l: &str| l.len() - l.trim_start().len();
    let Some(first) = lines.get(from) else {
        return from;
    };
    let last = |l: &&str| {
        let text = l.trim();
        if !rust {
            return !text.ends_with('\\');
        }
        !text.is_empty()
            && indent(l) <= indent(first)
            && (text.ends_with([';', ',', '}'])
                || text.starts_with(['}', ')', ']']) && !text.ends_with('{'))
    };
    let rest = &lines[from..];
    let one = from + rest.iter().position(last).map_or(rest.len(), |n| n + 1);
    if rust || indent(first) > 0 {
        return one;
    }
    let recipe = lines[one..].iter().take_while(|l| l.starts_with('\t'));
    one + recipe.count()
}

#[cfg(test)]
mod tests;
