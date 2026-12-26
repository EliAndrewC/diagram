// PROCESS: SHELL_COMMAND_CHECKED_FIRST.sed_address
// A `sed -i` script that opens on a bare variable is refused: in `sed -i "${n}s/$/ text/" f` the address is a `$n`, `${n}` or `$(...)`
// that may come back empty, as from a grep that found no line. An empty address is no address, so sed edits every line of the file, and
// the damage reads like ordinary text of each line. The refusal names `${n:?}`, which stops the command when `n` is empty.

use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_text::spelled::{command_at, names};

use super::{script_words_past, segments, Word};

// A script's raw text opening on an expansion that may be empty: `$n`, `${n}` or `$(...)`, quoted or not. `${n:?}`, `${n:-1}` and
// `$((...))` (arithmetic, never empty) are none.
static BARE_OPENING: LazyLock<Regex> = LazyLock::new(|| {
    l7r_text::regex::build(r#"^"?\$(?:\w+|\{\w+\}|\((?!\())"#)
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// The refusal; its first `{}` is the script as written.
const MESSAGE: &str = "BLOCKED: `sed -i` with the script {} opens on a variable: if it is empty the address is gone and sed \
edits EVERY line. Write `${n:?}` for `$n` or `${n}`, and assign a substitution's result first (`n=$(...)`) so an empty one stops \
the command.";

// What the word after an option is - an operand, a script (`-e`), a script's file (`-f`) or a value skipped (`-l`) - or what the
// option's own word holds: a script past its first characters, so many of them (`-es/a/b/`), or a script's file (`-fscript.sed`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Next {
    Operand,
    Script,
    Skip,
    File,
    Glued(usize),
    FileGiven,
}

// What one short-option word (`-n`, `-Ei`, `-i.bak`, `-e`) says: whether it edits in place, and what the next word is - the first
// `i`, `e`, `f` or `l` ends the word, as sed reads it.
fn short_flags(flags: &str) -> (bool, Next) {
    for (nth, (k, c)) in flags.char_indices().enumerate() {
        let last = k + 1 == flags.len();
        match (c, last) {
            ('i', _) => return (true, Next::Operand),
            ('e', true) => return (false, Next::Script),
            ('e', false) => return (false, Next::Glued(nth + 2)), // the `-` and the letters up to the `e`
            ('f', false) => return (false, Next::FileGiven),
            ('f', true) => return (false, Next::File),
            ('l', true) => return (false, Next::Skip),
            ('l', false) => return (false, Next::Operand),
            _ => {}
        }
    }
    (false, Next::Operand)
}

// What one option word says, as [`short_flags`] does; None for an operand.
fn option(v: &str) -> Option<(bool, Next)> {
    Some(match v {
        "--in-place" => (true, Next::Operand),
        "--expression" => (false, Next::Script),
        "--file" => (false, Next::File),
        "--line-length" => (false, Next::Skip),
        _ if v.starts_with("--in-place=") => (true, Next::Operand),
        _ if v.starts_with("--expression=") => (false, Next::Glued("--expression=".len())),
        _ if v.starts_with("--file=") => (false, Next::FileGiven),
        _ if v.starts_with("--") => (false, Next::Operand),
        _ => short_flags(v.strip_prefix('-').filter(|f| !f.is_empty())?),
    })
}

// `raw` past its first `skip` characters, quotes and backslashes not counted, a quote still open there put back before the rest: the
// script of `-e"${n}d"` and of `"-e${n}d"` is `"${n}d"`.
fn past(raw: &str, skip: usize) -> String {
    let (mut left, mut open) = (skip, None);
    for (at, c) in raw.char_indices() {
        match c {
            '"' | '\'' if open == Some(c) => open = None,
            '"' | '\'' if open.is_none() => open = Some(c),
            _ if left == 0 => return open.into_iter().chain(raw[at..].chars()).collect(),
            '\\' => {}
            _ => left -= 1,
        }
    }
    String::new()
}

// The scripts, as written, of the sed at `at` in `seg`, when it edits in place: each `-e`'s, the next word or glued to it, else its
// first operand; none where `-f` gives it.
fn in_place_scripts(seg: &[Word], at: usize) -> Vec<String> {
    let (mut in_place, mut scripts, mut given, mut operand) = (false, Vec::new(), false, None);
    let mut words = seg[at + 1..].iter();
    while let Some(w) = words.next() {
        let Some((edits, next)) = option(&w.value) else {
            operand = operand.or(Some(w));
            continue;
        };
        in_place |= edits;
        given |= !matches!(next, Next::Operand | Next::Skip);
        match next {
            Next::Script => scripts.extend(words.next().map(|s| s.raw.clone())),
            Next::Glued(skip) => scripts.push(past(&w.raw, skip)),
            Next::File | Next::Skip => {
                words.next();
            }
            Next::Operand | Next::FileGiven => {}
        }
    }
    if !in_place {
        return Vec::new();
    }
    if !given {
        scripts.extend(operand.map(|w| w.raw.clone()));
    }
    scripts
}

// Where `seg` runs sed: its command word, past the script's own words, the variables it sets and its wrappers, each with its own options (`xargs -0`,
// `sudo -u x`).
fn runs_sed(seg: &[Word]) -> Option<usize> {
    let (past, words) = script_words_past(seg);
    let at = command_at(&words);
    names(words.get(at)?, "sed").then_some(past + at)
}

// The rule's problem with `cmd`, or None.
pub(super) fn empty_address(cmd: &str) -> Option<String> {
    if !cmd.contains("sed") || !cmd.contains('$') {
        return None;
    }
    segments(&l7r_text::shape::strip_heredocs(cmd))
        .iter()
        .find_map(|seg| {
            let at = runs_sed(seg)?;
            in_place_scripts(seg, at)
                .into_iter()
                .find(|w| BARE_OPENING.is_match(w).unwrap_or(false))
                .map(|w| MESSAGE.replacen("{}", &format!("`{w}`"), 1))
        })
}

#[cfg(test)]
mod tests;
