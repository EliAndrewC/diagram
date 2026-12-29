// Whether a command hands make a makefile or a recipe of the caller's own, which would put a make above any command it names.

use std::sync::LazyLock;

use fancy_regex::Regex;

use karo_text::shape::strip_quotes;

use super::{re, CALL};

// An option written inside a quote (`"--eval=x: ; ls"`), whose name must outlast the blanking of the quote.
static QUOTED_OPTION: LazyLock<Regex> = LazyLock::new(|| re(r#"(\s)(["'])(-[A-Za-z-]+)"#));

// Does a make call of `cmd` name its makefile (`-f`) or carry a recipe (`--eval`), wherever among its words the option stands and
// however it is spelled? A mention is none, nor is an option of a command whose output the call takes (`FROM=$(readlink -f x)`).
// `cmd` comes with its heredoc bodies and comments taken out.
// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.makefile_own
#[must_use]
pub fn gives_own_recipe(cmd: &str) -> bool {
    // the patterns below are compiled only for a command that holds make and such an option somewhere
    let could = |word: &str| is_own_recipe(word.trim_start_matches(['"', '\'']));
    if !(cmd.contains("make") || cmd.contains("MAKE")) || !cmd.split_whitespace().any(could) {
        return false;
    }
    let joined = cmd.replace("\\\n", " ");
    let clean = strip_quotes(&QUOTED_OPTION.replace_all(&joined, "$1$3$2"));
    let mut at = 0;
    while let Ok(Some(call)) = CALL.captures_from_pos(&clean, at) {
        let end = |n: usize| call.get(n).map(|m| m.end());
        at = end(1).or(end(2)).unwrap_or(clean.len());
        let words = own_words(&clean[at..]);
        let mut options = words.split_whitespace().take_while(|w| *w != "--");
        // the gate's own form (group 2) is no make
        if call.get(1).is_some() && options.any(is_own_recipe) {
            return true;
        }
    }
    false
}

// `rest` up to the end of its simple command, the text of each `$(...)`, `<(...)` and backquoted command in it left out.
fn own_words(rest: &str) -> String {
    let (mut out, mut depth, mut quoted) = (String::new(), 0, false);
    for (at, c) in rest.char_indices() {
        match c {
            // one that opens stands after a blank or a `=`; any other closes the command the call itself stands in
            '`' if quoted => quoted = false,
            '`' if depth == 0 && out.ends_with([' ', '=']) && rest[at + 1..].contains('`') => {
                quoted = true;
            }
            _ if quoted => {}
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth > 0 => {}
            ')' | '`' | ';' | '|' | '&' | '\n' => break,
            _ => out.push(c),
        }
    }
    out
}

// Is this word of a make call the option that names a makefile or gives a recipe? make takes a long option by any opening of its name
// that no other option shares (`--ev`), and a short one in a cluster (`-sf x`), where a letter that takes a value ends the cluster
// (`-Cfiles`).
fn is_own_recipe(word: &str) -> bool {
    let Some(short) = word.strip_prefix('-') else {
        return false;
    };
    if let Some(long) = short.strip_prefix('-') {
        let name = long.split(['=', '"', '\'']).next().unwrap_or("");
        return [("file", 1), ("makefile", 3), ("eval", 2)]
            .iter()
            .any(|(whole, least)| name.len() >= *least && whole.starts_with(name));
    }
    short
        .chars()
        .take_while(|c| c.is_ascii_alphabetic() && !"CIoWjlO".contains(*c))
        .any(|c| "fE".contains(c))
}

#[cfg(test)]
mod tests;
