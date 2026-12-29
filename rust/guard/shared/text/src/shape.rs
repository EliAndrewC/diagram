// The shell's shape: a heredoc body and a quoted string are a command's payload, never a command, so both are blanked before a
// guard matches a command's words.
//
// Each pattern is searched only in a text holding the literal every match of it holds (`karo_text::regex::Lazy`): `<<` for the three
// heredoc patterns, a backtick for a span, a `c` and a blank ending the text for an interpreter's `-c`. A hook event is a process
// of its own, so a pattern searched in every text would be built at every Bash call, whatever the command held. A quoted string is
// read by a scan, [`quoted_spans`], and no pattern.

use crate::regex::Lazy;

mod bodies;
pub use bodies::blank_text_bodies;

// Whether a text could open a heredoc: every match of the three heredoc patterns starts `<<`.
fn could_heredoc(text: &str) -> bool {
    text.contains("<<")
}

// Whether a text could end at an interpreter's `-c`: every match of `INTERPRETER_C` ends the text with `c` and one or more blanks
// (`c[ \t]+$`, `$` the text's end with no `m` flag), so the text less its trailing blanks is shorter and ends in `c`.
fn could_end_at_dash_c(text: &str) -> bool {
    let bare = text.trim_end_matches([' ', '\t']);
    bare.len() < text.len() && bare.ends_with('c')
}

// What opens a heredoc, its first group the `-` of a `<<-`; it is the first group of a pattern that also holds `HEREDOC_LINE`.
pub const HEREDOC_OPENS: &str = r"<<(-)?+";
// The start of the line that ends the body: bash takes tabs before the delimiter of a `<<-`, and never a blank, nor anything
// before a plain `<<`'s (S2656).
pub const HEREDOC_LINE: &str = r"^(?(1)\t*)";
// A heredoc's delimiter, as every guard's pattern of one reads it: any word (`END-MSG`, `EOF.1`), or whatever its quotes hold, taken
// whole, so that a body's line `END` does not end `END-MSG`. It stands in a pattern between `['"\\]?` and `['"]?`.
pub const DELIMITER: &str = r#"(?>(?<=')[^'\n]+|(?<=")[^"\n]+|[^\s'"\\;&|<>()`]+)"#;
// What stands after the delimiter on the line that ends a body: the line's end, or the `)` or backquote of the substitution the heredoc
// stands in. Bash 5.3 ends no body at `E"`, `E;` or `E `, so a script a body holds, with a heredoc of its own, does not end it (S2632).
pub const DELIMITER_END: &str = r"(?=[)`]|$)";

// A heredoc: its opener's words after the delimiter (`cat <<'EOF' > f`, `python3 - <<'PY' | tee o`) kept as group 3, since they are
// the command's own; a newline a backslash continues is among them, the body beginning at the line's own end.
static HEREDOC: Lazy = Lazy::new(could_heredoc, || {
    crate::regex::build(&format!(
        r#"(?sm){HEREDOC_OPENS}[ \t]*['"\\]?({DELIMITER})['"]?([^\n\\]*(?:\\.[^\n\\]*)*)\n.*?{HEREDOC_LINE}\2{DELIMITER_END}"#
    ))
    .expect("the heredoc pattern")
});
static QUOTED_HEREDOC: Lazy = Lazy::new(could_heredoc, || {
    crate::regex::build(&format!(
        r#"(?sm){HEREDOC_OPENS}\s*(?:'([^'\n]+)'|"([^"\n]+)"|\\((?>[^\s'"\\;&|<>()`]+)))(.*?){HEREDOC_LINE}(?:\2|\3|\4){DELIMITER_END}"#
    ))
    .expect("the quoted heredoc pattern")
});
static UNQUOTED_HEREDOC: Lazy = Lazy::new(could_heredoc, || {
    crate::regex::build(&format!(
        r#"(?sm){HEREDOC_OPENS}\s*([A-Za-z_](?>[^\s'"\\;&|<>()`]*))[^\n]*\n(.*?){HEREDOC_LINE}\2{DELIMITER_END}"#
    ))
    .expect("the unquoted heredoc pattern")
});
static BACKTICK_SPAN: Lazy = Lazy::new(
    |t| t.contains('`'),
    || crate::regex::build(r"(?<!\\)`[^`\n]*(?<!\\)`").expect("the backtick pattern"),
);
// An interpreter's `-c` (its flags joined to it too, `bash -lc`, `sh -ec`) ending the text before a quote: the string after it is
// run. Most other programs' `-c` runs nothing (`grep -c "make x &"`, `git -c 'a=b'`), so the string after one is blanked as any
// other. The string of `su -c` or `flock <file> -c` is run, and is blanked all the same.
static INTERPRETER_C: Lazy = Lazy::new(could_end_at_dash_c, || {
    crate::regex::build(
        r"(?:^|[\s/;&|(])(?:(?:ba|da|z|k)?sh|python[0-9.]*|pypy[0-9.]*|node|perl|ruby)\s+(?:-[A-Za-z-]*\s+)*-[A-Za-z]*c[ \t]+$",
    )
    .expect("the interpreter pattern")
});

// `cmd` with each heredoc's body replaced by ` <<BODY `, the opener's words after its delimiter kept.
#[must_use]
pub fn strip_heredocs(cmd: &str) -> String {
    HEREDOC.replace_all(cmd, " <<BODY $3").into_owned()
}

// Whether `before` ends at an interpreter's `-c`, so the quote after it opens a string the interpreter runs; read over its last 64
// bytes, room for an interpreter and a few flags, so a long command is not rescanned a quote at a time. `wait` asks it of a
// script's text.
pub fn run_by_interpreter(before: &str) -> bool {
    let from = (before.len().saturating_sub(64)..=before.len())
        .find(|&k| before.is_char_boundary(k))
        .unwrap_or(0);
    INTERPRETER_C.is_match(&before[from..])
}

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.executing_backtick
// Every backtick span in `text` that bash would execute, in order. A span inside single quotes, in a heredoc whose delimiter is
// quoted, escaped, or after an unquoted `#` does not run; a span in an unquoted heredoc body does, and that body's quote characters
// are literal. `in_double` starts the walk inside a double-quoted string.
#[must_use]
pub fn executing_backticks(text: &str, in_double: bool) -> Vec<String> {
    let mut spans = Vec::new();
    let (bare, _) = cut(&QUOTED_HEREDOC, text, 0);
    let (rest, bodies) = cut(&UNQUOTED_HEREDOC, &bare, 3);
    for body in &bodies {
        spans.extend(
            BACKTICK_SPAN
                .find_iter(body)
                .map_while(Result::ok)
                .map(|m| m.as_str().to_owned()),
        );
    }
    walk_backticks(&rest, in_double, &mut spans);
    spans
}

// `text` with the bytes of each of `spans`, in order, replaced by `fill`, an ASCII character, so every byte kept stands where it
// stood.
pub fn blank(text: &str, spans: &[(usize, usize)], fill: char) -> String {
    let (mut out, mut from) = (String::with_capacity(text.len()), 0);
    for &(start, end) in spans {
        out.push_str(&text[from..start]);
        out.extend(std::iter::repeat_n(fill, end - start));
        from = end;
    }
    out + &text[from..]
}

// `cmd` with each heredoc's opener and body blanked in place: the opener's words after the delimiter, and their line's end, stand.
pub fn blank_heredocs(cmd: &str) -> String {
    let mut spans = Vec::new();
    for found in HEREDOC.captures_iter(cmd).map_while(Result::ok) {
        if let (Some(all), Some(words)) = (found.get(0), found.get(3)) {
            spans.extend([(all.start(), words.start()), (words.end() + 1, all.end())]);
        }
    }
    blank(cmd, &spans, ' ')
}

// `cmd` with each quoted string's text blanked in place to `x`, which no word or operator is read from. A string an interpreter's
// `-c` runs is a command of its own: its text is kept, blanked in turn, and its two quote marks become line ends.
pub fn blank_quotes(cmd: &str) -> String {
    blanked(cmd, shell_quoted_spans)
}

// Finds a text's quoted strings, each its opening and its closing quote's byte.
type Spans = fn(&str) -> Vec<(usize, usize)>;

// [`blank_quotes`] of `cmd`, its strings those `spans` finds. A command's own are the shell's, `'it'\''s'` one word of two strings; those
// inside a run string are [`quoted_spans`]', since that text can be a program's and in a `"` string its inner quotes stand escaped.
fn blanked(cmd: &str, spans: Spans) -> String {
    let (mut out, mut from) = (String::with_capacity(cmd.len()), 0);
    for (at, end) in spans(cmd) {
        out.push_str(&cmd[from..at]);
        if run_by_interpreter(&cmd[..at]) {
            out.push('\n');
            out.push_str(&blanked(&cmd[at + 1..end], quoted_spans));
            out.push('\n');
        } else {
            out.push_str(&blank(&cmd[at..=end], &[(1, end - at)], 'x'));
        }
        from = end + 1;
    }
    out + &cmd[from..]
}

// `cmd` with each quoted string blanked to its two quote marks, but the one after an interpreter's `-c`, which it runs, kept with
// the strings quoted inside it blanked in turn.
#[must_use]
pub fn strip_quotes(cmd: &str) -> String {
    emptied(cmd, shell_quoted_spans)
}

// [`strip_quotes`] of `cmd`, its strings those `spans` finds, as in [`blanked`].
fn emptied(cmd: &str, spans: Spans) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for (at, end) in spans(cmd) {
        let q = &cmd[at..=at];
        out.push_str(&cmd[from..at]);
        out.push_str(q);
        if run_by_interpreter(&cmd[..at]) {
            out.push_str(&emptied(&cmd[at + 1..end], quoted_spans));
        }
        out.push_str(q);
        from = end + 1;
    }
    out + &cmd[from..]
}

// A program's quoted strings, and a run string's: a shell command's own are `shell_quoted_spans`'.
//
// Every quoted string of `text`, in order, as a search for the pattern `(?s)(["'])(?:\\.|(?!\1).)*\1` finds them: each its opening
// and its closing quote's byte.
//
// It is a scan because that pattern takes a backslash with the character after it, or the backslash alone, so its backtracking
// search tries 2^n readings of the n backslashes after a quote that no later quote of its kind closes. An ordinary command with
// some sixty escapes held a guard past 20 s so.
//
// The reading that search returns is its first: a backslash takes the character after it only where a quote of its kind still
// stands after the pair (else no reading from there reaches one), and is taken alone otherwise; the string closes at the first
// quote of its kind it meets; a quote nothing after it closes opens nothing. A test holds the two equal on every short text
// (`tests/quotes.rs`).
#[must_use]
pub fn quoted_spans(text: &str) -> Vec<(usize, usize)> {
    let b = text.as_bytes();
    let last = |q: u8| b.iter().rposition(|&c| c == q);
    let (double, single) = (last(b'"'), last(b'\''));
    let (mut spans, mut at) = (Vec::new(), 0);
    while at < b.len() {
        let q = b[at];
        let closer = match q {
            b'"' => double,
            b'\'' => single,
            _ => None,
        };
        let Some(last) = closer.filter(|&l| l > at) else {
            at += 1;
            continue;
        };
        let p = flat_close(b, at, last);
        spans.push((at, p));
        at = p + 1;
    }
    spans
}

// Where the quoted string opening at `at` closes by `quoted_spans`' rule, `last` the text's last quote of its kind, after `at`: a
// backslash takes the character after it only where `last` still stands after the pair.
fn flat_close(b: &[u8], at: usize, last: usize) -> usize {
    let (q, mut p) = (b[at], at + 1);
    while b[p] != q {
        p += if b[p] == b'\\' && p + 2 <= last { 2 } else { 1 };
    }
    p
}

// Where a string whose backslash escapes the byte after it, read from `from`, closes at `quote`; None where nothing closes it.
// Public for `tree::quoted`'s nesting scan, whose fallback reading is the shell's.
#[must_use]
pub fn escaped_close(b: &[u8], from: usize, quote: u8) -> Option<usize> {
    let mut p = from;
    loop {
        match b.get(p) {
            Some(&c) if c == quote => return Some(p),
            Some(b'\\') if p + 1 < b.len() => p += 2,
            Some(b'\\') | None => return None,
            Some(_) => p += 1,
        }
    }
}

// Every quoted string of a shell command, as the shell reads its quotes: outside quotes a backslash escapes the character after it,
// so `\'` and `\"` open nothing; a single-quoted string closes at the next single quote, a backslash in it a character like any
// other; in a double-quoted string, and an ANSI-C `$'...'` one, a backslash escapes the character after it; a quote nothing closes
// opens nothing, the reading going on from its next character. Each its opening and its closing quote's byte. It equals the pattern
// `(?s)\\.|\$'(?:\\.|[^'\\])*'|'[^']*'|"(?:\\.|[^"\\])*"` read leftmost-first, each quoted match a span (`tests/quotes.rs`).
//
// [`quoted_spans`] reads `'it'\''s'`, the shell's one way to put a quote in a single-quoted word, wrongly: it pairs the escaped
// quote with the reopening one, and the rest of the word is walked as code. Each quote's closer is found by one forward search, so
// an unclosed quote costs one pass of what follows it.
#[must_use]
pub fn shell_quoted_spans(text: &str) -> Vec<(usize, usize)> {
    let b = text.as_bytes();
    let (mut spans, mut at) = (Vec::new(), 0);
    while at < b.len() {
        let close = match b[at] {
            b'\\' if at + 1 < b.len() => {
                // the escaped character is one char, of one to four bytes
                at += 1 + text[at + 1..].chars().next().map_or(1, char::len_utf8);
                continue;
            }
            // an ANSI-C string, `$'...'`, where a backslash escapes as in double quotes (`$'it\'s'`)
            b'$' if b.get(at + 1) == Some(&b'\'') => match escaped_close(b, at + 2, b'\'') {
                Some(p) => {
                    spans.push((at + 1, p));
                    at = p + 1;
                    continue;
                }
                None => None,
            },
            b'\'' => b[at + 1..]
                .iter()
                .position(|&c| c == b'\'')
                .map(|k| at + 1 + k),
            b'"' => escaped_close(b, at + 1, b'"'),
            _ => None,
        };
        match close {
            Some(p) => {
                spans.push((at, p));
                at = p + 1;
            }
            None => at += 1,
        }
    }
    spans
}

// Every triple-quoted string of `text`, a Python program's own words rather than its code, in order, as the pattern
// `(?s)"""(?:\\.|(?!""").)*"""|'''(?:\\.|(?!''').)*'''` finds them: each its opening's first byte and its closing's last. It is a
// scan for [`quoted_spans`]' reason: after an opening nothing closes, forty backslashes held a guard past 10 s.
//
// The reading is [`quoted_spans`]' too, for a closer of three: a backslash takes the character after it only where a triple of its
// kind still starts after the pair, and is taken alone otherwise; the string closes at the first triple of its kind it meets; an
// opening no later triple closes opens nothing, the search going on from its next character. A test holds the two equal on every
// text of up to 4 pieces (`tests/triples.rs`).
#[must_use]
pub fn triple_quoted_spans(text: &str) -> Vec<(usize, usize)> {
    let b = text.as_bytes();
    let (double, single) = (text.rfind("\"\"\""), text.rfind("'''"));
    let (mut spans, mut at) = (Vec::new(), 0);
    while at < b.len() {
        let q = b[at];
        let closer = match q {
            b'"' => double,
            b'\'' => single,
            _ => None,
        };
        let Some(last) = closer.filter(|&l| l >= at + 3 && b[at..].starts_with(&[q; 3])) else {
            at += 1;
            continue;
        };
        let mut p = at + 3;
        while !b[p..].starts_with(&[q; 3]) {
            p += if b[p] == b'\\' && p + 2 <= last { 2 } else { 1 };
        }
        spans.push((at, p + 2));
        at = p + 3;
    }
    spans
}

// `text` with each match replaced by a space, and each match's group `group`.
fn cut(pattern: &Lazy, text: &str, group: usize) -> (String, Vec<String>) {
    let (mut out, mut from, mut groups) = (String::new(), 0, Vec::new());
    for m in pattern.captures_iter(text).map_while(Result::ok) {
        let (start, end) = m.get(0).map_or((from, from), |w| (w.start(), w.end()));
        out.push_str(&text[from..start]);
        out.push(' ');
        from = end;
        groups.extend(m.get(group).map(|g| g.as_str().to_owned()));
    }
    (out + &text[from..], groups)
}

// The quote walk over text whose heredocs are gone. A `$'...'` ANSI-C string (outside double quotes) runs no backtick, as a
// single-quoted one runs none, but a backslash escapes inside it, so its `\'` does not close it: in `printf $'it\'s `x`'` nothing
// runs.
fn walk_backticks(text: &str, in_double: bool, spans: &mut Vec<String>) {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let (mut sq, mut esc, mut dq, mut ansi) = (false, false, in_double, false);
    let mut i = 0;
    while i < n {
        let ch = chars[i];
        if esc {
            esc = false;
        } else if ansi {
            esc = ch == '\\';
            ansi = ch != '\'';
        } else if ch == '$' && !sq && !dq && chars.get(i + 1) == Some(&'\'') {
            ansi = true;
            i += 1;
        } else if ch == '\\' && !sq {
            esc = true;
        } else if sq {
            sq = ch != '\'';
        } else if ch == '\'' && !dq {
            sq = true;
        } else if ch == '"' {
            dq = !dq;
        } else if ch == '#' && !dq && (i == 0 || " \t\n;&|(".contains(chars[i - 1])) {
            i = chars[i..]
                .iter()
                .position(|c| *c == '\n')
                .map_or(n, |p| i + p);
        } else if ch == '`' {
            let close = (i + 1..n).find(|j| chars[*j] == '`' && chars[*j - 1] != '\\');
            if let Some(j) = close {
                spans.push(chars[i..=j].iter().collect());
                i = j;
            }
        }
        i += 1;
    }
}

// The words of `piece`, its quotes and its comments dropped, or None for an unclosed quote: Python's `shlex.split(piece,
// comments=True)`, but a `#` opens a comment only where bash reads one, at a word's start or after an operator (`a#b` is a word), and a
// line continued by a `\` is joined to the next.
#[must_use]
pub fn shlex(piece: &str) -> Option<Vec<String>> {
    let (mut out, mut word, mut started) = (Vec::new(), String::new(), false);
    let mut chars = piece.chars().peekable();
    let mut quote: Option<char> = None;
    // whether the next character could open a word, and so a comment
    let mut opens = true;
    while let Some(c) = chars.next() {
        let opened = std::mem::replace(&mut opens, false);
        match quote {
            Some('\'') if c == '\'' => quote = None,
            Some('"') if c == '"' => quote = None,
            Some('"') if c == '\\' => match chars.peek() {
                Some(&n @ ('"' | '\\')) => {
                    word.push(n);
                    chars.next();
                }
                // bash joins a line continued by a `\`
                Some('\n') => drop(chars.next()),
                _ => word.push(c),
            },
            Some(_) => word.push(c),
            None => match c {
                '\'' | '"' => (quote, started) = (Some(c), true),
                '\\' if chars.next_if_eq(&'\n').is_some() => opens = opened,
                '\\' => {
                    word.extend(chars.next());
                    started = true;
                }
                '#' if opened => {
                    // to the end of its line, whose newline ends the word before it
                    while chars.next_if(|&c| c != '\n').is_some() {}
                }
                c if c.is_whitespace() => {
                    opens = true;
                    if started {
                        out.push(std::mem::take(&mut word));
                        started = false;
                    }
                }
                c => {
                    word.push(c);
                    (started, opens) = (true, ";&|()<>".contains(c));
                }
            },
        }
    }
    if quote.is_some() {
        return None;
    }
    if started {
        out.push(word);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    mod bodies;
    mod builds;
    mod quotes;
    mod triples;

    use super::{executing_backticks, shlex, strip_heredocs, strip_quotes};

    #[test]
    fn a_command_is_split_as_shlex_splits_it() {
        let words = |s: &str| shlex(s).unwrap();
        assert_eq!(
            words("git  checkout -- 'a b' \"c\\\"d\\x\" e\\ f # note"),
            ["git", "checkout", "--", "a b", "c\"d\\x", "e f"]
        );
        // a comment ends at its line, and opens only where a word could: bash runs `echo a#b` with the word `a#b` (S1231)
        assert_eq!(
            words("git add a # it's\nrm b"),
            ["git", "add", "a", "rm", "b"]
        );
        assert_eq!(words("# note\n# more\ngit x"), ["git", "x"]);
        assert_eq!(words("a;#b c\nd"), ["a;", "d"]);
        assert_eq!(words("a#b c"), ["a#b", "c"]);
        assert_eq!(words("''#b \\;#c"), ["#b", ";#c"]);
        assert_eq!(words("'' x"), ["", "x"]);
        // a line continued by a `\` is joined to the next, in double quotes too, and a comment may open there
        assert_eq!(
            words("git add \\\n -A x\\\ny \"a\\\nb\" \\\n#c"),
            ["git", "add", "-A", "xy", "ab"]
        );
        assert_eq!(shlex("it's"), None);
        assert_eq!(words(""), Vec::<String>::new());
    }

    // Asserts SHELL_COMMAND_CHECKED_FIRST.executing_backtick.
    #[test]
    fn a_backtick_span_runs_where_bash_would_run_it() {
        assert_eq!(executing_backticks("echo \"a `b` c\"", false), ["`b`"]);
        assert_eq!(
            executing_backticks("cat <<EOF\nit's `make done`\nEOF", false),
            ["`make done`"]
        );
        for quiet in [
            "echo 'a `b`'",
            "cat <<'E'\n`b`\nE",
            "cat <<\"E\"\n`b`\nE",
            "cat <<\\E\n`b`\nE",
            "cat <<'END-MSG'\n`b`\nEND-MSG",
            "cat <<\"END MSG\"\n`b`\nEND MSG",
            "cat <<\\E.1\n`b`\nE.1",
            "echo \"\\` x\"",
            "ls  # `b`",
            "# `b`",
        ] {
            assert!(executing_backticks(quiet, false).is_empty(), "{quiet}");
        }
        assert_eq!(executing_backticks("a `b` c", true), ["`b`"]);
        assert!(executing_backticks("an ` unclosed", false).is_empty());
        assert_eq!(executing_backticks("ls # `x`\necho `y`", false), ["`y`"]);
        // a $'...' string runs none, its \' closing nothing; inside double quotes `$'` is no ANSI-C string
        assert!(executing_backticks("printf $'it\\'s `x`'", false).is_empty());
        assert_eq!(executing_backticks("printf $'a' `y`", false), ["`y`"]);
        assert_eq!(executing_backticks("echo \"$'`z`'\"", false), ["`z`"]);
    }

    #[test]
    fn a_heredoc_body_and_a_quoted_string_are_blanked_but_a_dash_c_string_is_kept() {
        assert_eq!(
            strip_heredocs("cat <<'EOF'\nmake test\nEOF\necho done"),
            "cat  <<BODY \necho done"
        );
        assert_eq!(
            strip_quotes(r#"grep -E "^(ruff|pytest)=" x"#),
            r#"grep -E "" x"#
        );
        assert_eq!(
            strip_quotes("python3 -c 'import pytest'"),
            "python3 -c 'import pytest'"
        );
        assert_eq!(strip_quotes(r#"echo "a \" b" 'c'"#), r#"echo "" ''"#);
    }

    // A heredoc whose opener line goes on past its delimiter is still a heredoc, the opener's words kept; a `-c` string is kept
    // only where an interpreter runs it: `bash -lc` too, never `grep -c`.
    #[test]
    fn a_heredoc_with_words_after_it_and_a_dash_c_no_interpreter_runs() {
        assert_eq!(
            strip_heredocs("cat <<'EOF' > /tmp/n.md\nmake static &\nEOF\nls"),
            "cat  <<BODY  > /tmp/n.md\nls"
        );
        assert_eq!(
            strip_heredocs("python3 - <<'PY' | tee o\nmake x\nPY"),
            "python3 -  <<BODY  | tee o"
        );
        assert_eq!(strip_heredocs("cat <<EOF\nEOF"), "cat  <<BODY ");
        // an opener continued by a backslash: the next line is the command's, not the body's
        assert_eq!(
            strip_heredocs("cat <<'EOF' > f \\\n && make x\nbody\nEOF\nls"),
            "cat  <<BODY  > f \\\n && make x\nls"
        );
        // a delimiter of any word is taken whole, and a body's line that only starts as it does ends nothing
        for (open, close) in [
            ("'END-MSG'", "END-MSG"),
            ("\\EOF.1", "EOF.1"),
            ("END-MSG", "END-MSG"),
            ("\"END MSG\"", "END MSG"),
        ] {
            assert_eq!(
                strip_heredocs(&format!("cat <<{open} > f\nEND\nEOF\n{close}\nls")),
                "cat  <<BODY  > f\nls"
            );
        }
        assert_eq!(
            strip_quotes(r#"grep -c "make static &" t.jsonl"#),
            r#"grep -c "" t.jsonl"#
        );
        assert_eq!(strip_quotes("git -c 'a=b' log"), "git -c '' log");
        assert_eq!(
            strip_quotes(r#"bash -lc "make x &""#),
            r#"bash -lc "make x &""#
        );
        assert_eq!(
            strip_quotes("/bin/sh -ec 'make x'; zsh -c 'y'"),
            "/bin/sh -ec 'make x'; zsh -c 'y'"
        );
        assert_eq!(
            strip_quotes(r#"python3.12 -c "import x""#),
            r#"python3.12 -c "import x""#
        );
    }
}
