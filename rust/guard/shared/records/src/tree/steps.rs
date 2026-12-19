// A command as the steps a shell takes through it (490 T94): each simple command as it was written, its quotes kept, with where a
// subshell opens and closes, so a reader that follows `cd` leaves a subshell's own behind, and with the text its stdin holds where
// the command itself writes it, so a reader can follow a script a shell is fed.

use super::quoted::{held, nested_spans, shown};
use super::split::{segments, Piece};
use super::{carry_heredocs, joined, HEREDOC_WORD};

// One step of a command, in the order bash reads them.
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    // A subshell, or a `$(...)` inside a word, opens.
    Open,
    // It closes.
    Close,
    // A simple command, and the heredoc on its stdin: its own, or the one of the command whose output is piped into it.
    Run { text: String, fed: Option<String> },
}

// The steps of `cmd`. A quoted string and a heredoc's body are no commands; a comment is dropped before its apostrophe can open a
// string that swallows the lines after it.
#[must_use]
pub fn steps(cmd: &str) -> Vec<Step> {
    let mut bodies = Vec::new();
    let carried = uncommented(&carry_heredocs(cmd, &mut bodies));
    let (mut text, mut from) = (String::with_capacity(carried.len()), 0);
    for (open, close) in nested_spans(&carried) {
        text.push_str(&carried[from..open]);
        let quote = if carried[open..].starts_with('"') {
            '"'
        } else {
            '\''
        };
        text.push_str(&held(quote, &carried[open + 1..close], &mut Vec::new()));
        from = close + 1;
    }
    text.push_str(&carried[from..]);
    let mut before: Option<String> = None;
    segments(&joined(&text), &mut Vec::new())
        .into_iter()
        .filter_map(|p| match p {
            Piece::Push | Piece::SubPush => Some(Step::Open),
            Piece::Pop | Piece::SubPop => Some(Step::Close),
            Piece::Sep(_) | Piece::Group(_) => None,
            Piece::Seg(seg, piped) => {
                let own = HEREDOC_WORD
                    .captures(&seg)
                    .and_then(|c| c[1].parse::<usize>().ok())
                    .and_then(|n| bodies.get(n))
                    .map(|(_, body)| body.clone());
                let fed = own.or_else(|| before.take().filter(|_| piped));
                before.clone_from(&fed);
                Some(Step::Run {
                    text: shown(&seg),
                    fed,
                })
            }
        })
        .collect()
}

// The text with its comments left out, each to its line's end: a `#` that opens a word outside every quoted string.
fn uncommented(text: &str) -> String {
    let (mut out, mut rest) = (String::with_capacity(text.len()), text);
    while let Some(at) = comment(rest) {
        out.push_str(&rest[..at]);
        rest = rest[at..].find('\n').map_or("", |end| &rest[at + end..]);
    }
    out + rest
}

// Where the first comment of `text` opens.
fn comment(text: &str) -> Option<usize> {
    let opens = |at: usize| {
        text[..at]
            .chars()
            .next_back()
            .is_none_or(|c| c.is_whitespace() || ";|&(".contains(c))
    };
    let mut hashes = text
        .match_indices('#')
        .map(|(at, _)| at)
        .filter(|at| opens(*at))
        .peekable();
    hashes.peek()?;
    let spans = nested_spans(text);
    hashes.find(|at| !spans.iter().any(|(open, close)| open < at && at < close))
}
