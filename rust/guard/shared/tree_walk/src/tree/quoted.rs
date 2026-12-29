// A command's quoted strings as the walk reads them: a plain body kept as the word it is, any other held as the one word its quotes
// make, its splitting characters stood in, a `python3 -c` program carried out beside the text.

use std::fmt::Write as _;

use super::python::{Program, PYTHON_C_BEFORE};

mod cases;
#[cfg(test)]
mod tests;
use cases::Cases;

// A quoted body that is one plain word: no whitespace and none of `;|&()<>` or a backquote. It is read without a pattern, for speed;
// `char::is_whitespace` is what a pattern's `\s` matches (`tests/builds.rs` holds the two equal).
pub(super) fn plain_quote_body(body: &str) -> bool {
    !body.contains(splits)
}

// A character the walk splits a text at - a blank or one of `;|&()<>` and a backquote - which a plain quoted body holds none of.
fn splits(c: char) -> bool {
    c.is_whitespace() || ";|&()<>`".contains(c)
}

// Where the stand-ins of a held quoted word begin: a character `c` of a quoted body the walk would split at or read as a brace, and
// each quote of the pair, travels the walk as `HELD + c`, a private-use character that no segment, word, redirect, brace or
// continued-line rule reads. A typed command holds none (U+F0000 up), and `c` is at most U+3000, so every stand-in is one of plane 15's.
const HELD: u32 = 0xF_0000;

// A character a held word hides from the walk: one it splits at, and a brace, which `segments` reads to its close (`${`) or as a
// group. Not hidden, the `${` in a held `'... "\${#passed'` makes one word of the rest of the command, and its writes go unseen.
pub(super) fn hides(c: char) -> bool {
    splits(c) || c == '{' || c == '}'
}

// The stand-in of a character a held word hides from the walk.
pub(super) fn stand_in(c: char) -> char {
    char::from_u32(HELD + u32::from(c)).unwrap_or(c)
}

// The character a stand-in hides, None for any other character.
fn stood_for(c: char) -> Option<char> {
    let hidden = char::from_u32(u32::from(c).checked_sub(HELD)?)?;
    (hides(hidden) || hidden == '"' || hidden == '\'').then_some(hidden)
}

// Every quoted string of `cmd`, each its opening and its closing quote's byte, as bash reads them: shape's flat `shell_quoted_spans`,
// but a double-quoted string that holds a `$(...)` or backquotes closes where bash closes it, the quotes inside the substitution
// opening strings of their own. `"$(dirname "$F")"` is one string, which a flat scan reads as `"$(dirname "`, `$F` and `")"`, every
// later string of the command then read across it. Where the nesting reading finds no close (bash refuses such a command: an
// unclosed `$(` or quote), or the string holds no substitution, the flat reading stands, so a text with no `$(` or backquote inside
// double quotes reads as the flat scan does (`tests/quotes.rs` holds the two equal). Its work is bounded: at most `4 x len + 1024`
// steps over the whole text and 32 levels of nesting, past which the flat reading stands; a text of `"$(` repeated would otherwise
// rescan its rest from every quote.
//
// Outside a substitution the reading is the shell's: a backslash escapes the character after it, so `\'` opens nothing; a
// single-quoted string closes at its next quote, a backslash in it a character; an ANSI-C `$'...'` string's backslash escapes. So
// `'it'\''s'`, the shell's one way to put a quote in a single-quoted word, is read right; with the escaped quote taken for an opening
// one, the rest of the word would be walked as code.
pub(super) fn nested_spans(cmd: &str) -> Vec<(usize, usize)> {
    use karo_text::shape::escaped_close;
    let b = cmd.as_bytes();
    let mut nest = Nest {
        b,
        left: 4 * b.len() + 1024,
    };
    let (mut spans, mut at) = (Vec::new(), 0);
    while at < b.len() {
        let span = match b[at] {
            b'\\' if at + 1 < b.len() => {
                // the escaped character is one char, of one to four bytes
                at += 1 + cmd[at + 1..].chars().next().map_or(1, char::len_utf8);
                continue;
            }
            b'$' if b.get(at + 1) == Some(&b'\'') => {
                escaped_close(b, at + 2, b'\'').map(|p| (at + 1, p))
            }
            b'\'' => b[at + 1..]
                .iter()
                .position(|&c| c == b'\'')
                .map(|k| (at, at + 1 + k)),
            b'"' => nest
                .double(at + 1, 32)
                .and_then(|(close, nests)| nests.then_some(close))
                .or_else(|| escaped_close(b, at + 1, b'"'))
                .map(|p| (at, p)),
            _ => None,
        };
        match span {
            Some((open, close)) => {
                spans.push((open, close));
                at = close + 1;
            }
            None => at += 1,
        }
    }
    spans
}

// The nesting reading of `nested_spans`: the text and the steps it has left.
struct Nest<'a> {
    b: &'a [u8],
    left: usize,
}

impl Nest<'_> {
    // One step at `p`, None past the text or the budget.
    fn step(&mut self, p: usize) -> Option<u8> {
        self.left = self.left.checked_sub(1)?;
        self.b.get(p).copied()
    }

    // Where a double-quoted body read from `p` closes, and whether it held a substitution or backquotes.
    fn double(&mut self, mut p: usize, deep: u8) -> Option<(usize, bool)> {
        let mut nests = false;
        loop {
            match self.step(p)? {
                b'\\' => p += 2,
                b'"' => return Some((p, nests)),
                b'`' => {
                    p = self.sub(p + 1, b'`', deep.checked_sub(1)?)? + 1;
                    nests = true;
                }
                b'$' if self.b.get(p + 1) == Some(&b'(') => {
                    p = self.sub(p + 2, b')', deep.checked_sub(1)?)? + 1;
                    nests = true;
                }
                _ => p += 1,
            }
        }
    }

    // Where a substitution's text read from `p` ends - its `)` at depth 0, or its closing backquote - read as shell text outside
    // quotes: an escape takes the character after it, a quote opens a string of its own, a `$(` or backquote nests.
    // A case pattern's parenthesis neither opens nor closes (`cases`).
    fn sub(&mut self, mut p: usize, end: u8, deep: u8) -> Option<usize> {
        let (mut depth, mut cases) = (0_usize, Cases::new());
        loop {
            let c = self.step(p)?;
            if matches!(c, b'\\' | b'\'' | b'"' | b'`')
                || (c == b'$' && self.b.get(p + 1) == Some(&b'('))
            {
                cases.quoted();
            }
            match c {
                b'\\' => p += 1,
                b'\'' => {
                    p += 1;
                    while self.step(p)? != b'\'' {
                        p += 1;
                    }
                }
                b'"' => p = self.double(p + 1, deep.checked_sub(1)?)?.0,
                b'`' if end == b'`' => return Some(p),
                b'`' => p = self.sub(p + 1, b'`', deep.checked_sub(1)?)?,
                b'$' if self.b.get(p + 1) == Some(&b'(') => {
                    p = self.sub(p + 2, b')', deep.checked_sub(1)?)?;
                }
                _ if cases.paren(char::from(c)) => {}
                b'(' => depth += 1,
                b')' if end == b')' && depth == 0 => return Some(p),
                b')' => depth = depth.saturating_sub(1),
                _ => {}
            }
            p += 1;
        }
    }
}

// Where the `$(...)` opening at `at` of a double-quoted body closes, read as bash nests it: a parenthesis inside the substitution's own
// quotes or backquotes, or escaped, or a case pattern's (`cases`), closes nothing, and a `$(` inside its double quotes nests. The walk
// reads it as the substitution it is, as it reads one outside quotes (`mkdir -p "$(dirname $F)"` makes F's directory,
// `echo "$(touch '<mirror>/x')"` writes `<mirror>/x`). A `$((` is arithmetic, no substitution: read as one, `"$((a > b))"` would be a
// write of `b`. None where nothing closes it.
fn substitution_end(chars: &[char], at: usize) -> Option<usize> {
    if chars.get(at..at + 2) != Some(&['$', '('][..]) || chars.get(at + 2) == Some(&'(') {
        return None;
    }
    let (mut depth, mut k, mut cases) = (1_usize, at + 2, Cases::new());
    while k < chars.len() {
        if matches!(chars[k], '\\' | '\'' | '`' | '"') {
            cases.quoted();
        }
        match chars[k] {
            '\\' => k += 1,
            q @ ('\'' | '`') => k += chars.get(k + 1..)?.iter().position(|&c| c == q)? + 1,
            '"' => k = double_end(chars, k)?,
            c if cases.paren(c) => {}
            '(' => depth += 1,
            ')' if depth == 1 => return Some(k),
            ')' => depth -= 1,
            _ => {}
        }
        k += 1;
    }
    None
}

// Where the double-quoted string opening at `at` inside a substitution closes: a backslash escapes the character after it, and a `$(`
// opens a substitution read to its own close.
fn double_end(chars: &[char], at: usize) -> Option<usize> {
    let mut k = at + 1;
    while k < chars.len() {
        match chars[k] {
            '\\' => k += 1,
            '"' => return Some(k),
            '$' => k = substitution_end(chars, k).unwrap_or(k),
            _ => {}
        }
        k += 1;
    }
    None
}

// A quoted body that is no plain word as the one word its quotes make: its quotes and the characters it hides stood in, a
// double-quoted body's `$(...)` left for the walk, its own quotes read as any command's are (`quotes_to_paths`), and a program it runs
// carried out to `programs`. Blanked to an empty pair instead, it would leave a file tool's destination read from the word before it
// (`cp /a "/b/x y"` a write of `/a`) and a redirect's place unknown. An unclosed `$(` is hidden, and the rest of the body with it. A
// backslash in double quotes escapes the character after it: `\$(` is a dollar and a parenthesis, no substitution, and `\\$(` is one.
// PROCESS: SESSION_WRITES_IN_OWN_TREE.quoted_word_whole
pub(super) fn held(quote: char, body: &str, programs: &mut Vec<Program>) -> String {
    let chars: Vec<char> = body.chars().collect();
    let (mut word, mut at, mut reads_subs) =
        (String::with_capacity(body.len() + 8), 0, quote == '"');
    word.push(stand_in(quote));
    while at < chars.len() {
        if quote == '"' && chars[at] == '\\' {
            for &c in chars.get(at..at + 2).unwrap_or(&chars[at..]) {
                word.push(if hides(c) { stand_in(c) } else { c });
            }
            at += 2;
            continue;
        }
        let end = if reads_subs && chars[at] == '$' {
            substitution_end(&chars, at)
        } else {
            None
        };
        if let Some(end) = end {
            let inner: String = chars[at + 2..end].iter().collect();
            let (text, carried) = quotes_to_paths(&inner, std::mem::take(programs));
            *programs = carried;
            let _ = write!(word, "$({text})");
            at = end + 1;
            continue;
        }
        // an unclosed `$(` ends the reading of substitutions; an arithmetic `$((` is hidden and the reading goes on
        reads_subs &=
            chars.get(at..at + 2) != Some(&['$', '('][..]) || chars.get(at + 2) == Some(&'(');
        word.push(if hides(chars[at]) {
            stand_in(chars[at])
        } else {
            chars[at]
        });
        at += 1;
    }
    word.push(stand_in(quote));
    word
}

// A segment as its command wrote it, for a message: every stand-in shown as the character it holds, quotes too.
pub(super) fn shown(seg: &str) -> String {
    super::marks::unmarked(seg)
        .chars()
        .map(|c| stood_for(c).unwrap_or(c))
        .collect()
}

// A word as the shell reads it where the walk reads a place: a held body's characters back and its quotes off.
pub(super) fn unheld(word: &str) -> std::borrow::Cow<'_, str> {
    if !word.chars().any(|c| stood_for(c).is_some()) {
        return std::borrow::Cow::Borrowed(word);
    }
    word.chars()
        .filter_map(|c| match stood_for(c) {
            Some('"' | '\'') => None,
            Some(hidden) => Some(hidden),
            None => Some(c),
        })
        .collect()
}

// A segment as the guards that read one are shown it: each held word, a quoted body with a blank or a shell character, blanked to its
// empty pair of quotes, so that its text is taken for no README's place (`readme_hooks`) and no write's tool (make-only, gate-write); a
// plain quoted word is shown bare. A stand-in outside a held word, an arithmetic's (`split::arithmetic`), is shown as the character it
// hides.
pub(super) fn blanked(seg: &str) -> std::borrow::Cow<'_, str> {
    let seg = super::marks::unmarked(seg); // drops the split marks of a bare read, which only `py_c` reads
    if !seg.chars().any(|c| stood_for(c).is_some()) {
        return seg;
    }
    let (mut text, mut open) = (String::with_capacity(seg.len()), None);
    for c in seg.chars() {
        match (open, stood_for(c)) {
            (None, Some(q @ ('"' | '\''))) => {
                text.push(q);
                text.push(q);
                open = Some(q);
            }
            (None, hidden) => text.push(hidden.unwrap_or(c)),
            (Some(q), Some(hidden)) if hidden == q => open = None,
            (Some(_), _) => {}
        }
    }
    std::borrow::Cow::Owned(text)
}

// A quoted string kept as its body where it is one plain word (a path), else held as the one word its quotes make (`held`), and kept
// as an empty pair where it is empty. A program `python3 -c` runs is carried out beside the text, the word `__py_c_<n>__` standing in
// its place, so `writes_in` can judge whether it only reads without the program's own `;`, `(` and `|` splitting the walk. The strings
// are found by a scan (`nested_spans`) and not by a pattern with a backreference: that one tries 2^n readings of the n escapes after a
// quote nothing closes, so `<a write>; echo it's` and forty escapes would hold every guard past 10 s.
pub(super) fn quotes_to_paths(cmd: &str, mut programs: Vec<Program>) -> (String, Vec<Program>) {
    let (mut text, mut from) = (String::with_capacity(cmd.len()), 0);
    for (open, close) in nested_spans(cmd) {
        let program = PYTHON_C_BEFORE.is_match(&cmd[..open]);
        let (quote, body) = (&cmd[open..=open], &cmd[open + 1..close]);
        text.push_str(&cmd[from..open]);
        if program {
            programs.push((quote.chars().next().unwrap_or('"'), body.to_owned()));
            let _ = write!(text, "__py_c_{}__", programs.len() - 1);
        } else if body.is_empty() {
            // an empty quote stays a word: `cd ""` stays where it is, and is never `cd` home
            text.push_str(quote);
            text.push_str(quote);
        } else if plain_quote_body(body) {
            text.push_str(body);
        } else {
            let word = held(quote.chars().next().unwrap_or('"'), body, &mut programs);
            text.push_str(&word);
        }
        from = close + 1;
    }
    text.push_str(&cmd[from..]);
    (text, programs)
}

pub(super) fn strip_quote_chars(token: &str) -> &str {
    token.trim_matches(|c| matches!(c, '"' | '\'') || matches!(stood_for(c), Some('"' | '\'')))
}

// The value of an assignment whose `=` ends just before `rest`, as the shell reads its word: its plain parts, quoted parts and
// `\`-escaped characters joined up to the first blank or `;&|)<>` outside quotes (`D=/d/"a b"` and `D="/d"/sub` are one value each),
// each quoted part as the walk reads one (a plain body bare, any other `held`), an escaped character the walk splits at stood in, so
// `substituted` reads it back whole. A quote that does not close on its line is a plain character.
pub(super) fn assigned_word(rest: &str) -> String {
    let mut word = String::new();
    let mut chars = rest.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if c.is_whitespace() || ";&|)<>".contains(c) {
            break;
        }
        let close = matches!(c, '"' | '\'')
            .then(|| rest[at + 1..].find([c, '\n']))
            .flatten()
            .filter(|&k| rest[at + 1 + k..].starts_with(c));
        if let Some(k) = close {
            let body = &rest[at + 1..at + 1 + k];
            if plain_quote_body(body) {
                word.push_str(body);
            } else {
                // the value is read for its place alone: a program its substitution runs is the walk's, carried from the text
                word.push_str(&held(c, body, &mut Vec::new()));
            }
            while chars.next_if(|&(i, _)| i <= at + 1 + k).is_some() {}
        } else if c == '\\' {
            match chars.next() {
                Some((_, next)) if hides(next) => word.push(stand_in(next)),
                Some((_, next)) => {
                    word.push(c);
                    word.push(next);
                }
                None => word.push(c),
            }
        } else {
            word.push(c);
        }
    }
    word
}
