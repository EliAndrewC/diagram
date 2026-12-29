// Whether a Perl program only edits the text it is handed: without it `perl -pi -e 's|a|put("Makefile")|' tests/a.rs`, which edits a test,
// is refused as a write of the Makefile that its replacement text names. Such a program opens no file of its own, so its strings are
// data; the files `-i` writes are the command's arguments, which the walk places.
//
// It says yes only where every word of the program is one it knows (`WORDS`), beside substitutions, matches, strings, numbers and plain
// variables. A call, a block run by a string or a pattern (`@{[ .. ]}`, `(?{ .. })`), a replacement run as code (`s/a/b/e`), a
// change of `@ARGV` and anything not read here answer no, and each string of the program counts as a file it could write, as before.
// PROCESS: GUARD_EDIT_STATES_REASON.shell_route

use fancy_regex::Regex;
use std::sync::LazyLock;

// PROCESS: NONE
// The words of an edit, none of which opens a file or runs a command. CONVENTION: Perl's own names.
const WORDS: [&str; 16] = [
    "or", "and", "not", "if", "unless", "else", "die", "warn", "print", "undef", "local", "my",
    "eof", "last", "next", "BEGIN",
];
// PROCESS: NONE
// The operators whose text stands between delimiters, and how many texts each takes. CONVENTION: Perl's own names.
const QUOTED: [(&str, usize); 7] = [
    ("s", 2),
    ("tr", 2),
    ("y", 2),
    ("m", 1),
    ("qr", 1),
    ("q", 1),
    ("qq", 1),
];
// A character kept as written, taken out before `RUNS` is asked.
static KEPT: LazyLock<Regex> = LazyLock::new(|| re(r"(?s)\\."));
// A text that runs code: a pattern's block, or a variable's element or a dereference that is more than a plain word.
static RUNS: LazyLock<Regex> = LazyLock::new(|| {
    re(r"\(\?\??\{|[$@][^\w\s\[{]?+[\w:]*+(?:(?:->)?(?:\[\w*\]|\{[\w,]*\}))*+(?:->)?[\[{]")
});

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{pattern}: {e}"))
}

fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// Whether the Perl program `body` only edits the text it is handed.
pub(super) fn only_edits(body: &str) -> bool {
    let (mut rest, mut before) = (body.trim_start(), ';');
    while let Some(c) = rest.chars().next() {
        let Some(left) = after_token(rest, c, before) else {
            return false;
        };
        before = rest[..rest.len() - left.len()]
            .chars()
            .next_back()
            .unwrap_or(c);
        rest = left.trim_start();
    }
    true
}

// The text left after the token `rest` starts with, by its first character `c`; None where it is none an edit holds. `before` is the
// last character of the token before it, which says whether a `/` can start a match.
fn after_token(rest: &str, c: char, before: char) -> Option<&str> {
    match c {
        '"' | '\'' => texts(rest, 1),
        '/' if ";({!~&|".contains(before) => texts(rest, 1).map(flags),
        '$' => variable(&rest[1..]),
        '&' => rest.strip_prefix("&&"),
        _ if word(c) => {
            let (name, left) = rest.split_at(rest.find(|c| !word(c)).unwrap_or(rest.len()));
            match QUOTED.iter().find(|(op, _)| *op == name) {
                Some((_, count)) => texts(left, *count)
                    .filter(|l| name != "s" || !l[..l.len() - flags(l).len()].contains('e'))
                    .map(flags),
                None => (WORDS.contains(&name) || name.chars().all(|c| c.is_ascii_digit()))
                    .then_some(left),
            }
        }
        _ => ";(){}=~!>+,.|?:".contains(c).then(|| &rest[1..]),
    }
}

// What follows the letters after an operator's last delimiter.
fn flags(rest: &str) -> &str {
    rest.trim_start_matches(|c: char| c.is_ascii_lowercase())
}

// What follows a plain variable's name, or one of Perl's own of one sign. `$ARGV[0]` is a file's name, and its `[` is no token.
fn variable(rest: &str) -> Option<&str> {
    let left = rest.trim_start_matches(word);
    if left.len() < rest.len() {
        return Some(left);
    }
    rest.strip_prefix(['/', '.', '!', '&', ','])
}

// What follows `count` delimited texts, none of which runs code; None where `rest` opens with none, or a text never closes.
fn texts(rest: &str, count: usize) -> Option<&str> {
    let open = rest
        .chars()
        .next()
        .filter(|c| c.is_ascii_punctuation() && !"_=,;)}]>".contains(*c))?;
    let close = match open {
        '(' => ')',
        '{' => '}',
        '[' => ']',
        '<' => '>',
        same => same,
    };
    let end = closing(&rest[1..], open, close)?;
    let (text, left) = (&rest[1..=end], &rest[end + 2..]);
    if RUNS.is_match(&KEPT.replace_all(text, "")).unwrap_or(true) {
        return None;
    }
    match count {
        1 => Some(left),
        // brackets close each text apart (`s{a}{b}`); any other delimiter is shared by the two
        _ if open == close => texts(&rest[end + 1..], count - 1),
        _ => texts(left.trim_start(), count - 1),
    }
}

// Where a text that `open` started closes, past what a backslash keeps and the brackets inside it.
fn closing(text: &str, open: char, close: char) -> Option<usize> {
    let (mut depth, mut kept) = (0, false);
    for (at, c) in text.char_indices() {
        if kept || c == '\\' {
            kept = !kept;
        } else if c == close && depth == 0 {
            return Some(at);
        } else if open != close {
            depth += usize::from(c == open);
            depth -= usize::from(c == close);
        }
    }
    None
}

#[cfg(test)]
mod tests;
