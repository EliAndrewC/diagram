// A `sed -i` SCRIPT OPENING ON A BARE VARIABLE IS REFUSED (500 T17): `sed -i "${n}s/$/ text/" f`, its address a `$n`, `${n}` or
// `$(...)` that may come back empty - a grep that found no line - is refused, naming `${n:?}`, which stops the command when `n` is
// empty. An empty address is no address: sed then edits EVERY line of the file.
//
// WHY: twice a coordinating session appended one sentence to every line of a tasks.md so - on 2026-12-16 (8dff008b2a, 477's
// tasks.md, 64 of 64 lines, its archive carrying it into T625's and T626's) and on 2026-12-21 (2bac65082b, 500's, 19 of 19 lines,
// `n=$(grep -nE "^- \[ \] T09 " ...)` empty for a T09 already ticked), each time read as part of a task's line by its plan review.
// GUARD_EDIT_OK: 500 T17 - adding a rule, a sed -i script opening on a bare variable address refused

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{segments, Word};

// A script's raw text opening on an expansion that may be empty: `$n`, `${n}` or `$(...)`, quoted or not. `${n:?}`, `${n:-1}` and
// `$((...))` (arithmetic, never empty) are none.
static BARE_OPENING: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r#"^"?\$(?:\w+|\{\w+\}|\((?!\())"#)
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// The refusal; `{}` is the script as written.
const MESSAGE: &str = "BLOCKED: `sed -i` with the script {} opens on a variable: if it is empty the address is gone and sed \
edits EVERY line. Write `${n:?}` for `$n` or `${n}`, and assign a substitution's result first (`n=$(...)`) so an empty one stops \
the command.";

// What the word after an option is - an operand, a script (`-e`), a script's file (`-f`) or a value skipped (`-l`) - or whether
// the option gave the script itself (`-es/a/b/`, `-fscript.sed`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Next {
    Operand,
    Script,
    Skip,
    File,
    Given,
}

// What one short-option word (`-n`, `-Ei`, `-i.bak`, `-e`) says: whether it edits in place, and what the next word is - the first
// `i`, `e`, `f` or `l` ends the word, as sed reads it.
fn short_flags(flags: &str) -> (bool, Next) {
    for (k, c) in flags.char_indices() {
        let last = k + 1 == flags.len();
        match (c, last) {
            ('i', _) => return (true, Next::Operand),
            ('e', true) => return (false, Next::Script),
            ('e' | 'f', false) => return (false, Next::Given),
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
        _ if v.starts_with("--expression=") || v.starts_with("--file=") => (false, Next::Given),
        _ if v.starts_with("--") => (false, Next::Operand),
        _ => short_flags(v.strip_prefix('-').filter(|f| !f.is_empty())?),
    })
}

// The script words of the sed at `at` in `seg`, when it edits in place: each `-e`'s, else its first operand; none where `-f` or a
// glued `-e` gives it.
fn in_place_scripts(seg: &[Word], at: usize) -> Vec<&Word> {
    let (mut in_place, mut scripts, mut given, mut operand) = (false, Vec::new(), false, None);
    let mut words = seg[at + 1..].iter();
    while let Some(w) = words.next() {
        let Some((edits, next)) = option(&w.value) else {
            operand = operand.or(Some(w));
            continue;
        };
        in_place |= edits;
        match next {
            Next::Script => {
                given = true;
                scripts.extend(words.next());
            }
            Next::File => {
                given = true;
                words.next();
            }
            Next::Skip => {
                words.next();
            }
            Next::Given => given = true,
            Next::Operand => {}
        }
    }
    if !in_place {
        return Vec::new();
    }
    if !given {
        scripts.extend(operand);
    }
    scripts
}

// Where `seg` runs sed: its first word that sets no variable, past an `env`, `xargs` or `sudo`.
fn runs_sed(seg: &[Word]) -> Option<usize> {
    seg.iter()
        .position(|w| {
            !w.value.contains('=') && !matches!(w.value.as_str(), "env" | "xargs" | "sudo")
        })
        .filter(|&at| seg[at].value == "sed" || seg[at].value.ends_with("/sed"))
}

// The rule's problem with `cmd`, or None.
pub(super) fn empty_address(cmd: &str) -> Option<String> {
    if !cmd.contains("sed") || !cmd.contains('$') {
        return None;
    }
    segments(&l7r_base::shape::strip_heredocs(cmd))
        .iter()
        .find_map(|seg| {
            let at = runs_sed(seg)?;
            in_place_scripts(seg, at)
                .into_iter()
                .find(|w| BARE_OPENING.is_match(&w.raw).unwrap_or(false))
                .map(|w| MESSAGE.replacen("{}", &format!("`{}`", w.raw), 1))
        })
}

#[cfg(test)]
mod tests;
