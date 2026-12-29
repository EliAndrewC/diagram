// The message of an assert moved into a comment above it, where it is words alone.
//
// PROCESS: COVERAGE_FLOOR_FULL.unrun_message_named
// Such a message tells a failing run nothing that the source does not, so the format that finds it on a line of its own moves it and no
// builder pays a second run. The comment opens with [`OPENS`]: some messages say what should hold and others what went wrong, and only
// the opening makes both true of an assert that passes. A message that formats a value is left, since a comment would lose the value.

use super::{masked, string_end, Hit};

// What a moved message's comment opens with.
pub(super) const OPENS: &str = "// fails with:";
// The column past which a moved message goes on in a further comment line: rustfmt's own line width.
// PROCESS: NONE
const WIDE: usize = 100;

// Where a message is cut out, and the words that go above the line starting at `above`.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::rustc) struct Cut {
    above: usize,
    from: usize,
    to: usize,
    words: String,
}

// The cut of the message at `says` from the assert at `at`: `before` ends the argument ahead of it and `close` is the call's bracket. None
// where the message formats a value, where a comment stands beside it, which may be of the message, or where the line above would fall
// inside a string.
pub(super) fn cut(
    text: &str,
    (at, close): (usize, usize),
    before: usize,
    says: (usize, usize),
) -> Option<Cut> {
    let words = plain(&text[says.0..says.1])?;
    let above = text[..at].rfind('\n').map_or(0, |n| n + 1);
    let alone = text[before..says.0].trim() == ","
        && matches!(text[says.1..close].trim(), "" | ",")
        && in_code(&text[..above]);
    alone.then_some(Cut {
        above,
        from: before,
        to: says.1,
        words,
    })
}

// Whether what follows `head` is code: a probe after it is blanked where a string or a comment is still open.
fn in_code(head: &str) -> bool {
    masked(&[head, ";;"].concat())[head.len()] == b';'
}

// The words of a string literal that formats no value, on one line; None for any other argument, a `concat!` too: only the
// compiler knows what a macro makes.
fn plain(literal: &str) -> Option<String> {
    let said = if let Some(raw) = literal.strip_prefix('r') {
        let raw = raw.trim_matches('#');
        raw.strip_prefix('"')?.strip_suffix('"')?.to_owned()
    } else if string_end(literal.as_bytes(), 0) == literal.len() {
        unescaped(literal.strip_prefix('"')?.strip_suffix('"')?)?
    } else {
        return None;
    };
    if said
        .replace("{{", "")
        .replace("}}", "")
        .contains(['{', '}'])
    {
        return None;
    }
    let said = said.replace("{{", "{").replace("}}", "}");
    Some(said.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn unescaped(body: &str) -> Option<String> {
    let mut out = String::new();
    let mut rest = body.chars().peekable();
    while let Some(c) = rest.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match rest.next()? {
            c @ ('"' | '\\' | '\'') => out.push(c),
            'n' | 't' | 'r' | '0' => out.push(' '),
            'x' => out.push(shown(&rest.by_ref().take(2).collect::<String>())?),
            'u' => {
                let code: String = rest.by_ref().take_while(|c| *c != '}').collect();
                out.push(shown(&code.replace(['{', '_'], ""))?);
            }
            '\n' => while rest.next_if(|c| c.is_whitespace()).is_some() {},
            _ => return None,
        }
    }
    Some(out)
}

// The character of the code `hex`, a space where a comment could not show it.
fn shown(hex: &str) -> Option<char> {
    let c = char::from_u32(u32::from_str_radix(hex, 16).ok()?)?;
    Some(if c.is_control() { ' ' } else { c })
}

// `words` as comment lines at `indent`, none for a message of no words.
fn comment(indent: &str, words: &str) -> String {
    let mut out = String::new();
    let mut line = format!("{indent}{OPENS}");
    for word in words.split_whitespace() {
        if line.len() + word.len() >= WIDE && !line.ends_with(OPENS) {
            out.push_str(&line);
            out.push('\n');
            line = format!("{indent}//");
        }
        line.push(' ');
        line.push_str(word);
    }
    if words.is_empty() {
        return out;
    }
    out + &line + "\n"
}

// `text` with each of `hits` that can be moved in its comment, and how many were; None where none can.
pub(in crate::rustc) fn mended(text: &str, hits: &[Hit]) -> Option<(String, usize)> {
    let cuts: Vec<&Cut> = hits.iter().filter_map(|h| h.cut.as_ref()).collect();
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    for c in &cuts {
        let line = &text[c.above..];
        let indent = &line[..line.len() - line.trim_start().len()];
        edits.push((c.above, c.above, comment(indent, &c.words)));
        edits.push((c.from, c.to, String::new()));
    }
    // from the end, so that no edit moves the place of one still to come
    edits.sort_by_key(|e| std::cmp::Reverse(e.0));
    let mut out = text.to_owned();
    for (from, to, new) in edits {
        out.replace_range(from..to, &new);
    }
    (!cuts.is_empty()).then_some((out, cuts.len()))
}

// What a run says of the messages it moved in `shown`, whose text the builder last read without the comments.
pub(in crate::rustc) fn moved(shown: &str, count: usize) -> String {
    format!("rust-checks: {shown}: {count} assert message(s) of words alone moved into a `{OPENS}` comment above the assert\n")
}
