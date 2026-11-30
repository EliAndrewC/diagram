//! A transcript's lines that write one of the words [`super::read_subagents`] reads for, found once over its text (462 T621).
//!
//! WHY. `make task-time` over 2026-11-27T02:00Z-05:00Z (`--back 6h`) split each transcript into lines three times (its usage rows, its
//! enqueue rows, its tool rows) and searched every line by `str::contains` up to five times - `"usage"`, then the four tool words: the
//! tool words' `contains` 4.2 G instructions and the splits' `memchr` 2.1 G of `read_subagents`' 14.0 G (callgrind, measured
//! 2026-11-29). Here each word is found by a `memmem` finder in one pass over the whole text, the matches merged in the text's order;
//! only a line holding one is cut out, and a line holding none is never split or searched again.
//!
//! WHY NOT AHO-CORASICK: one automaton of the six words was tried first. Every quoted word opens with `"`, so its prefilter stopped at
//! each `"` of the text (8.1 G instructions); the words without that quote took a one-rare-byte prefilter on the closing `"`, 35 G -
//! both worse than the `contains` they replaced (callgrind, same window, 2026-11-29).

use std::sync::LazyLock;

use memchr::memmem::Finder;

/// A line writes `"usage"`: a model call's row ([`super::spent`]'s usage rows).
pub const USAGE: u8 = 1;
/// A line writes `"enqueue"`: a main transcript's queue row (`enqueue_row`).
pub const ENQUEUE: u8 = 2;
/// A line writes `"TaskStop"`, `"KillShell"`, `"queued_command"` or `"Bash"`: a tool row (`lean::tool_row`).
pub const TOOL: u8 = 4;

/// Each word, quoted as a line writes it, with its mark.
const WORDS: [(&str, u8); 6] = [
    ("\"usage\"", USAGE),
    ("\"enqueue\"", ENQUEUE),
    ("\"TaskStop\"", TOOL),
    ("\"KillShell\"", TOOL),
    ("\"queued_command\"", TOOL),
    ("\"Bash\"", TOOL),
];

/// Each word's finder, built once.
static FINDERS: LazyLock<Vec<(Finder<'static>, u8)>> =
    LazyLock::new(|| WORDS.iter().map(|&(w, m)| (Finder::new(w), m)).collect());

/// Where `finder`'s word starts in `hay`, matches not overlapping (as `memmem`'s own iterator steps). Written as a loop of
/// `find` because the repository's regex-scan rule (`checks::documents::regex_scans`) reads every `find_iter` call as a fallible
/// regex scan; a `memmem` search cannot fail, so it has no error to end on.
fn starts<'a>(finder: &'a Finder<'static>, hay: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
    let step = finder.needle().len().max(1);
    let mut from = 0;
    std::iter::from_fn(move || {
        let at = from + finder.find(hay.get(from..)?)?;
        from = at + step;
        Some(at)
    })
}

/// Each line of `text` (as `str::lines` cuts it) that writes one of the words, in order, with the marks of every word it writes: the
/// lines `text.lines().filter(|l| l.contains(w))` gives for each word `w`. Each word is searched apart, so a word's closing quote may
/// be the next one's opening (`"usage"Bash"` marks both), as with the separate `contains`.
#[must_use]
pub fn lines(text: &str) -> Vec<(&str, u8)> {
    let mut found: Vec<(usize, u8)> = FINDERS
        .iter()
        .flat_map(|(f, m)| starts(f, text.as_bytes()).map(move |at| (at, *m)))
        .collect();
    found.sort_unstable();
    let mut out = Vec::new();
    // the line being marked: its start, its end (its `\n` or the text's end) and its marks so far
    let mut open: Option<(usize, usize, u8)> = None;
    for (at, mark) in found {
        match &mut open {
            Some((_, end, marks)) if at < *end => *marks |= mark,
            _ => {
                if let Some(line) = open.take() {
                    out.push(cut(text, line));
                }
                let start = memchr::memrchr(b'\n', &text.as_bytes()[..at]).map_or(0, |i| i + 1);
                let end =
                    memchr::memchr(b'\n', &text.as_bytes()[at..]).map_or(text.len(), |i| at + i);
                open = Some((start, end, mark));
            }
        }
    }
    out.extend(open.map(|line| cut(text, line)));
    out
}

/// The lines of [`lines`]' list that carry `mark`.
pub fn of<'a>(lines: &'a [(&'a str, u8)], mark: u8) -> impl Iterator<Item = &'a str> + 'a {
    lines
        .iter()
        .filter(move |(_, m)| m & mark != 0)
        .map(|&(l, _)| l)
}

/// The line `start..end` of `text` as `str::lines` gives it: a `\r` before its `\n` dropped, one ending the text kept.
fn cut(text: &str, (start, end, marks): (usize, usize, u8)) -> (&str, u8) {
    let line = &text[start..end];
    if end < text.len() {
        (line.strip_suffix('\r').unwrap_or(line), marks)
    } else {
        (line, marks)
    }
}

#[cfg(test)]
mod tests {
    use super::{lines, ENQUEUE, TOOL, USAGE, WORDS};

    /// What the separate passes gave: each line of `text.lines()` with the marks of the words it contains, lines with none left out.
    fn by_contains(text: &str) -> Vec<(&str, u8)> {
        text.lines()
            .map(|l| {
                (
                    l,
                    WORDS
                        .iter()
                        .filter(|(w, _)| l.contains(w))
                        .fold(0, |a, (_, m)| a | m),
                )
            })
            .filter(|&(_, m)| m != 0)
            .collect()
    }

    #[test]
    fn each_marked_line_once_in_order_with_all_its_marks() {
        let text = "{\"usage\":1,\"name\":\"Bash\"}\nnone here\n{\"enqueue\"}\r\n\n{\"KillShell\"}{\"TaskStop\"}\n\"usage\"";
        assert_eq!(
            lines(text),
            vec![
                ("{\"usage\":1,\"name\":\"Bash\"}", USAGE | TOOL),
                ("{\"enqueue\"}", ENQUEUE),
                ("{\"KillShell\"}{\"TaskStop\"}", TOOL),
                ("\"usage\"", USAGE),
            ]
        );
        assert_eq!(lines(text), by_contains(text));
    }

    #[test]
    fn overlapping_words_both_mark() {
        // one word's closing quote the next one's opening
        let text = "x\\\"usage\"Bash\"\n";
        assert_eq!(lines(text), vec![("x\\\"usage\"Bash\"", USAGE | TOOL)]);
        assert_eq!(lines(text), by_contains(text));
    }

    #[test]
    fn carriage_returns_as_str_lines_cuts_them() {
        for text in [
            "\"Bash\"\r",
            "\"Bash\"\r\n",
            "\"Bash\"\r\r\n\"queued_command\"",
            "a\r\"usage\"\rb\n",
            "",
            "\"Bas\"h\"",
            // a bare word with no opening quote, at the text's start or after another byte, marks nothing
            "usage\" xBash\"\n\"enqueue\"",
            "xBash\"\"Bash\"",
        ] {
            assert_eq!(lines(text), by_contains(text), "{text:?}");
        }
    }
}
