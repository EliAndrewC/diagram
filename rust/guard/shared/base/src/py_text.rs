// Python's own reading of whitespace (feature 449 T87): `str.split`, `str.strip` and `re`'s `\s` take the separator characters (`\x1c`-`\x1f`) that Rust's `char::is_whitespace` and the regex crate's `\s` leave out.

// The characters of `str.isspace`, as the body of a regex character class.
pub const SPACE_CLASS: &str =
    r"\t-\r\x1c-\x1f \x85\xa0\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}";

// Whether `c` is whitespace to Python's `str`.
#[must_use]
pub fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t'..='\r'
            | '\x1c'..='\x1f'
            | ' '
            | '\u{85}'
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
    )
}

// `text.strip()`.
#[must_use]
pub fn strip(text: &str) -> &str {
    text.trim_matches(is_space)
}

// `text.split()`.
#[must_use]
pub fn split(text: &str) -> Vec<&str> {
    text.split(is_space).filter(|p| !p.is_empty()).collect()
}

// `str.splitlines(keepends=True)` (501 T94, out of `agent-prefix-hooks`: the guards that compare or read a text by line build on one copy).
#[must_use]
pub fn lines_kept(text: &str) -> Vec<&str> {
    let (mut out, mut start) = (Vec::new(), 0);
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let mut end = at + c.len_utf8();
        if c == '\r' && chars.peek().is_some_and(|(_, n)| *n == '\n') {
            chars.next();
            end += 1;
        }
        if matches!(
            c,
            '\n' | '\r'
                | '\x0b'
                | '\x0c'
                | '\x1c'
                | '\x1d'
                | '\x1e'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        ) {
            out.push(&text[start..end]);
            start = end;
        }
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

// `" ".join(text.split())`.
#[must_use]
pub fn collapse(text: &str) -> String {
    // GUARD_EDIT_OK: 462 T620 - the same words joined, found by a byte scan: a byte past `' '` and below 0x80 is never a space, so only
    // those at or under `' '` and the first byte of a character past ASCII are asked of `is_space`; the `split(is_space)` this replaced
    // decoded every character through the predicate, 90M instructions of `claims triage-owed`'s 1,690M (callgrind 2026-11-29)
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let (mut i, mut word) = (0, None::<usize>);
    while i < b.len() {
        let c = b[i];
        let (space, len) = if c > b' ' && c < 0x80 {
            (false, 1)
        } else if c < 0x80 {
            (is_space(char::from(c)), 1)
        } else {
            let ch = text[i..].chars().next().unwrap_or_default();
            (is_space(ch), ch.len_utf8())
        };
        match (space, word) {
            (true, Some(start)) => {
                push_word(&mut out, &text[start..i]);
                word = None;
            }
            (false, None) => word = Some(i),
            _ => {}
        }
        i += len;
    }
    if let Some(start) = word {
        push_word(&mut out, &text[start..]);
    }
    out
}

fn push_word(out: &mut String, word: &str) {
    if !out.is_empty() {
        out.push(' ');
    }
    out.push_str(word);
}

// `float(text)`: Python's whitespace stripped, an underscore only between two digits, `inf` and `nan` read (moved here from the gate's
// `measure::events` and `trials::budget_change`, which each held a copy, by feature 449 T136 under `ask:449-phase3-remainder`: the review
// census reads its old rows' figures as `float()` read them, and the crates below `measure` could reach neither copy; one implementation, FR-003).
#[must_use]
pub fn py_float_text(text: &str) -> Option<f64> {
    let t = strip(text);
    let b = t.as_bytes();
    for (i, c) in b.iter().enumerate() {
        if *c == b'_'
            && !(i > 0 && b[i - 1].is_ascii_digit() && b.get(i + 1).is_some_and(u8::is_ascii_digit))
        {
            return None;
        }
    }
    t.replace('_', "").parse().ok()
}

// Python's `float()` of a value `json.loads` made: a number as it is, `True` one, a string as `float(str)` reads it (moved with
// `py_float_text`, feature 449 T136).
//
// # Errors
//
// `float()`'s `ValueError` or `TypeError`, as the traceback's last line names it.
pub fn py_float_of(v: &serde_json::Value) -> Result<f64, String> {
    use serde_json::Value;
    match v {
        Value::Bool(b) => Ok(f64::from(u8::from(*b))),
        Value::Number(n) => Ok(n.as_f64().unwrap_or(0.0)),
        Value::String(text) => py_float_text(text).ok_or_else(|| {
            format!(
                "ValueError: could not convert string to float: {}",
                repr(text)
            )
        }),
        _ => Err("TypeError: float() argument must be a string or a real number".to_owned()),
    }
}

// A string as Python's `repr` prints it (moved from the gate's `record::bundle` by feature 449 T83: the review ledger's lint names a cell
// by its repr, and the gate's crates re-export this one).
#[must_use]
pub fn repr(s: &str) -> String {
    use std::fmt::Write as _;
    let quote = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if !printable(c) => {
                let n = u32::from(c);
                let _ = if n <= 0xff {
                    write!(out, "\\x{n:02x}")
                } else if n <= 0xffff {
                    write!(out, "\\u{n:04x}")
                } else {
                    write!(out, "\\U{n:08x}")
                };
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

// `str.isprintable` for one character: not a control, format, separator (but the space), surrogate or private-use one.
fn printable(c: char) -> bool {
    !matches!(u32::from(c),
        0..=0x1f | 0x7f..=0xa0 | 0xad | 0x600..=0x605 | 0x61c | 0x6dd | 0x70f | 0x890..=0x891 | 0x8e2 | 0x1680 | 0x180e
        | 0x2000..=0x200f | 0x2028..=0x202f | 0x205f..=0x2064 | 0x2066..=0x206f | 0x3000 | 0xe000..=0xf8ff | 0xfeff
        | 0xfff9..=0xfffb | 0x1_10bd | 0x1_10cd | 0x1_3430..=0x1_343f | 0x1_bca0..=0x1_bca3 | 0x1_d173..=0x1_d17a | 0xe_0001
        | 0xe_0020..=0xe_007f | 0xf_0000..=0x0010_ffff)
}

// `f"{v:g}"`: six significant digits, trailing zeros dropped, an exponent outside 1e-4..1e6 (moved from the gate's `claims::tunables` by
// feature 449 T135: `make set-down` and `make claim` write their figures by it too).
#[must_use]
pub fn fmt_g(v: f64) -> String {
    if v == 0.0 {
        return if v.is_sign_negative() {
            "-0".to_owned()
        } else {
            "0".to_owned()
        };
    }
    if v.is_infinite() {
        return if v > 0.0 {
            "inf".to_owned()
        } else {
            "-inf".to_owned()
        };
    }
    let sci = format!("{v:.5e}");
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let trim = |s: &str| {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            s.to_owned()
        }
    };
    if (-4..6).contains(&exp) {
        let decimals = usize::try_from(5 - exp).unwrap_or(0);
        trim(&format!("{v:.decimals$}"))
    } else {
        format!(
            "{}e{}{:02}",
            trim(mantissa),
            if exp < 0 { '-' } else { '+' },
            exp.abs()
        )
    }
}

// GUARD_EDIT_OK: feature 477 T161 - a late note's lettered box is a task id to every reader
// A TASK ID: `T` and digits, one lowercase letter after them allowed - a late note's own box (`T07a`, the task crate's
// `tick/late.rs`). The one reading of an id: the queue's entries and boxes, `Built here:` and `Completes:` lines, and `ALSO=`. WHY
// (477 T161): each read `T` and digits alone, so 481 T07a was never ranked, `ALSO=T07a` was refused and a `Built here: T07a` line
// named nothing.
#[must_use]
pub fn is_task(word: &str) -> bool {
    word.strip_prefix('T').is_some_and(|n| {
        let digits = n
            .strip_suffix(|c: char| c.is_ascii_lowercase())
            .unwrap_or(n);
        !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
    })
}

// `str.splitlines()`: a line ends at any of Python's line boundaries, not only a newline (a transcript line's raw `\u{2028}` splits it, as the Python read it).
//
// READ BY BYTE (477 T336): the newlines by `find`, the other boundaries (`split_rare`) only in a line holding one of their bytes; the
// char scan was 140M of the commit notice's 1.26G instructions (callgrind, 2026-12-09), the ledger's 4.3 MB and the pass log read
// through it.
#[must_use]
pub fn py_lines(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        // each newline found by `find` (memchr), a CR before it part of its boundary; the rarer boundaries looked for only in a
        // line that holds one of their bytes, which a whole-line test finds without a branch a byte
        let (line, ended) = match rest.find('\n') {
            Some(i) => {
                let line = &rest[..i];
                rest = &rest[i + 1..];
                (line.strip_suffix('\r').unwrap_or(line), true)
            }
            None => (std::mem::take(&mut rest), false),
        };
        let rare = line.bytes().fold(false, |seen, b| {
            seen | matches!(b, 0x0b..=0x0d | 0x1c..=0x1e | 0xc2 | 0xe2)
        });
        let last = if rare {
            split_rare(line, &mut out)
        } else {
            line
        };
        if ended || !last.is_empty() {
            out.push(last);
        }
    }
    out
}

// The lines of `line`, which holds no newline, split at every other boundary of [`py_lines`] and pushed to `out` but the last,
// returned: no byte of a longer UTF-8 character is one of the ASCII boundaries or a lead byte, so a byte scan finds exactly the
// boundaries a char scan finds.
fn split_rare<'a>(line: &'a str, out: &mut Vec<&'a str>) -> &'a str {
    let bytes = line.as_bytes();
    let (mut start, mut i) = (0, 0);
    while i < bytes.len() {
        let width = match bytes[i] {
            b'\r' | 0x0b | 0x0c | 0x1c..=0x1e => 1,
            0xc2 if bytes.get(i + 1) == Some(&0x85) => 2,
            0xe2 if bytes.get(i + 1) == Some(&0x80)
                && matches!(bytes.get(i + 2), Some(0xa8 | 0xa9)) =>
            {
                3
            }
            _ => 0,
        };
        if width > 0 {
            out.push(&line[start..i]);
            start = i + width;
        }
        i += width.max(1);
    }
    &line[start..]
}

#[cfg(test)]
mod tests {
    use super::{
        collapse, fmt_g, is_space, is_task, lines_kept, py_float_of, py_float_text, py_lines, repr,
        split, strip,
    };

    // `lines_kept` ends a line where Python does, each line with its own ending and the last without one
    #[test]
    fn a_text_is_split_into_lines_with_their_endings_kept() {
        assert_eq!(
            lines_kept("a\nb\r\nc\rd\u{2028}e"),
            ["a\n", "b\r\n", "c\r", "d\u{2028}", "e"]
        );
        assert_eq!(lines_kept("a\n"), ["a\n"]);
    }

    #[test]
    fn a_number_is_written_as_python_writes_it() {
        for (v, s) in [
            (12.5, "12.5"),
            (1_234_567.0, "1.23457e+06"),
            (999_999.5, "1e+06"),
            (123_456.0, "123456"),
            (0.0001, "0.0001"),
            (0.000_01, "1e-05"),
            (100.0, "100"),
            (0.0, "0"),
            (-0.0, "-0"),
            (-2.5, "-2.5"),
            (f64::INFINITY, "inf"),
            (f64::NEG_INFINITY, "-inf"),
        ] {
            assert_eq!(fmt_g(v), s, "{v}");
        }
    }

    #[test]
    fn float_reads_text_and_values_as_python_reads_them() {
        assert_eq!(py_float_text(" 6_000 "), Some(6000.0));
        assert_eq!(py_float_text("1."), Some(1.0));
        assert_eq!(py_float_text("-Infinity"), Some(f64::NEG_INFINITY));
        for bad in ["_1", "1_", "1__0", ".", "", "abc"] {
            assert_eq!(py_float_text(bad), None, "{bad}");
        }
        assert_eq!(py_float_of(&serde_json::json!(true)), Ok(1.0));
        assert_eq!(py_float_of(&serde_json::json!(2.5)), Ok(2.5));
        assert_eq!(py_float_of(&serde_json::json!("7")), Ok(7.0));
        assert!(py_float_of(&serde_json::json!("x"))
            .unwrap_err()
            .starts_with("ValueError"));
        assert!(py_float_of(&serde_json::json!([1]))
            .unwrap_err()
            .starts_with("TypeError"));
    }

    #[test]
    fn a_repr_is_pythons() {
        assert_eq!(repr("it's"), "\"it's\"");
        assert_eq!(repr("a'b\"c"), "'a\\'b\"c'");
        assert_eq!(
            repr("\\\n\t\r\u{1}\u{a0}\u{3000}\u{e0001}x\u{57a3}"),
            "'\\\\\\n\\t\\r\\x01\\xa0\\u3000\\U000e0001x\u{57a3}'"
        );
        // one character of each range `str.isprintable` refuses, escaped
        for c in [
            '\u{ad}',
            '\u{600}',
            '\u{61c}',
            '\u{6dd}',
            '\u{70f}',
            '\u{890}',
            '\u{8e2}',
            '\u{1680}',
            '\u{180e}',
            '\u{2000}',
            '\u{2028}',
            '\u{205f}',
            '\u{2066}',
            '\u{e000}',
            '\u{feff}',
            '\u{fff9}',
            '\u{110bd}',
            '\u{110cd}',
            '\u{13430}',
            '\u{1bca0}',
            '\u{1d173}',
            '\u{e0020}',
            '\u{f0000}',
        ] {
            assert!(repr(&c.to_string()).starts_with("'\\"));
        }
    }

    #[test]
    fn the_separator_characters_are_whitespace_as_python_reads_them() {
        for c in [
            '\t', '\r', '\x1c', '\x1f', ' ', '\u{85}', '\u{a0}', '\u{1680}', '\u{2000}',
            '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}',
        ] {
            assert!(is_space(c));
        }
        assert!(!is_space('x'));
        assert_eq!(strip("\x1f a\u{a0}"), "a");
        assert_eq!(split(" a\x1db\n c "), ["a", "b", "c"]);
        assert_eq!(collapse("a\x1eb   c"), "a b c");
        // every space `str.split` takes, at an end, doubled and between words, against the split the byte scan replaced (462 T620)
        let spaces = "\t\n\x0b\x0c\r\x1c\x1d\x1e\x1f \u{85}\u{a0}\u{1680}\u{2000}\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}";
        for sp in spaces.chars() {
            for t in [
                format!("{sp}a{sp}{sp}\u{e9}b{sp}"),
                format!("x\u{57a3}{sp}\u{2001}y"),
                format!("{sp}{sp}"),
                "\u{2010}z\x01!".to_owned(),
            ] {
                let want: Vec<&str> = t.split(is_space).filter(|p| !p.is_empty()).collect();
                assert_eq!(collapse(&t), want.join(" "), "{t:?}");
            }
        }
    }

    // 477 T161: a late note's lettered box is a task id too.
    #[test]
    fn a_task_id_is_t_and_digits_with_one_letter_after_at_most() {
        for id in ["T7", "T07a", "T1234"] {
            assert!(is_task(id), "{id}");
        }
        for none in ["", "T", "Ta", "T7ab", "T7A", "7", "t7", "T7-1"] {
            assert!(!is_task(none), "{none}");
        }
    }

    #[test]
    fn lines_end_at_every_boundary_python_s_splitlines_has() {
        let all = "a\nb\r\nc\rd\u{b}e\u{c}f\u{1c}g\u{85}h\u{2028}i\u{2029}j\n";
        assert_eq!(
            py_lines(all),
            ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"]
        );
        // characters sharing a boundary's lead byte are text, an empty line is kept, an end with no newline too
        assert_eq!(py_lines("\u{a0}x\u{2014}y"), ["\u{a0}x\u{2014}y"]);
        assert_eq!(py_lines("a\r\r\nb\n\nc\r"), ["a", "", "b", "", "c"]);
        assert!(py_lines("").is_empty());
    }
}
