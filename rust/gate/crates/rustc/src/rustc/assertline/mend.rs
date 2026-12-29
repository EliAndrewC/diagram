// The message of an assert moved into a comment above it, where it is words alone, or put beside a condition bound to a local.
//
// PROCESS: COVERAGE_FLOOR_FULL.unrun_message_named
// Such a message tells a failing run nothing that the source does not, so the format that finds it on a line of its own moves it and no
// builder pays a second run. The comment opens with [`OPENS`]: some messages say what should hold and others what went wrong, and only
// the opening makes both true of an assert that passes.
//
// A comment would lose a value. So where an `assert!`'s message formats one, the condition is bound to a local above it and the message
// comes to stand beside the local's name, on a line that a passing run reaches. The condition is evaluated once and at the same place as before.

use std::collections::BTreeSet;

use super::{arguments, close_of, masked, string_end, Hit};

// What a moved message's comment opens with.
pub(super) const OPENS: &str = "// fails with:";
// The column past which a moved message goes on in a further comment line: rustfmt's own line width.
// PROCESS: NONE
const WIDE: usize = 100;
// The columns an `assert!`'s arguments may take together before rustfmt gives each a line: its own `fn_call_width`.
// PROCESS: NONE
const ARGS_WIDE: usize = 60;
// The macro whose condition is bound, as it opens.
const ASSERT: &str = "assert!(";
// The local a condition is bound to, numbered where its function has the word already.
const LOCAL: &str = "held";

// How one message is mended.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::rustc) enum Cut {
    // cut out at `from..to`, its words above the line starting at `above`
    Words {
        above: usize,
        from: usize,
        to: usize,
        words: String,
    },
    // the condition of the assert at `at`, ending at `ends`, bound to a local; `says` is the message and its values, `close` the
    // call's bracket and `scope` the function whose words the local's name must differ from
    Bound {
        at: usize,
        ends: usize,
        close: usize,
        says: String,
        scope: (usize, usize),
    },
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
    alone.then_some(Cut::Words {
        above,
        from: before,
        to: says.1,
        words,
    })
}

// The binding of the condition of the `assert!` at `at`, whose text is `m` once masked. None where the assert is no statement of its own (a
// match arm's), so that no `let` can stand before it; where a comment stands between its arguments; where its message is no literal, since a
// comma in `f::<A, B>()` splits a condition; and where the message or a value takes more than one line.
pub(super) fn bound(text: &str, m: &[u8], at: usize) -> Option<Cut> {
    let open = at + ASSERT.len() - 1;
    let close = close_of(m, open);
    let ahead = m[..at].iter().rfind(|c| !c.is_ascii_whitespace());
    let args = arguments(m, open);
    let (cond, says) = args.split_first()?;
    let literal = text[says.first()?.0..].trim_start_matches(['r', '#']);
    let commas = args.windows(2).all(|w| text[w[0].1..w[1].0].trim() == ",");
    let bare = text[open + 1..cond.0].trim().is_empty()
        && matches!(text[args[args.len() - 1].1..close].trim(), "" | ",");
    let says: Vec<&str> = says.iter().map(|(s, e)| &text[*s..*e]).collect();
    let says = says.join(", ");
    let sound = matches!(ahead, Some(b';' | b'{' | b'}'))
        && literal.starts_with('"')
        && commas
        && bare
        && !says.contains('\n');
    sound.then(|| Cut::Bound {
        at,
        ends: cond.1,
        close,
        says,
        scope: function(m, at),
    })
}

// The body of the innermost function around `at`; all of the text where none is seen, which only makes a name differ from more.
fn function(m: &[u8], at: usize) -> (usize, usize) {
    let mut open = Vec::new();
    // where the words ahead of a brace begin
    let mut head = 0;
    for (j, c) in m.iter().enumerate().take(at) {
        match c {
            b'{' => {
                let names = String::from_utf8_lossy(&m[head..j]);
                open.push((j, names.split_whitespace().any(|w| w == "fn")));
            }
            b'}' => drop(open.pop()),
            b';' => {}
            _ => continue,
        }
        head = j + 1;
    }
    let body = open.iter().rfind(|(_, is_fn)| *is_fn);
    body.map_or((0, m.len()), |(j, _)| (*j, close_of(m, *j)))
}

// The first of `held`, `held_2`, `held_3` that is no word of the text at `scope` and not in `taken`, which holds it from now on.
fn local(text: &str, scope: (usize, usize), taken: &mut BTreeSet<(usize, String)>) -> String {
    let words: BTreeSet<&str> = text[scope.0..scope.1]
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .collect();
    let numbered = (2..).map(|n| format!("{LOCAL}_{n}"));
    let mut names = std::iter::once(LOCAL.to_owned()).chain(numbered);
    names
        .find(|n| !words.contains(n.as_str()) && taken.insert((scope.0, n.clone())))
        .unwrap_or_default()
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

// `text` with each of `hits` that can be mended so, and how many went into a comment and how many conditions were bound; None where
// none can. A binding whose assert would not fit one line even so is not made.
pub(in crate::rustc) fn mended(text: &str, hits: &[Hit]) -> Option<(String, [usize; 2])> {
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    let mut count = [0; 2];
    let mut taken = BTreeSet::new();
    // two lines of one assert are two hits with one mend
    let mut done = BTreeSet::new();
    for cut in hits.iter().filter_map(|h| h.cut.as_ref()) {
        match cut {
            Cut::Words {
                above,
                from,
                to,
                words,
            } => {
                edits.push((*above, *above, comment(indent(&text[*above..]), words)));
                edits.push((*from, *to, String::new()));
                count[0] += 1;
            }
            Cut::Bound {
                at,
                ends,
                close,
                says,
                scope,
            } => {
                if !done.insert(at) {
                    continue;
                }
                let above = text[..*at].rfind('\n').map_or(0, |n| n + 1);
                let indent = indent(&text[above..]);
                let name = local(text, *scope, &mut taken);
                let args = format!("{name}, {says}");
                let wide = args.chars().count();
                if wide > ARGS_WIDE || indent.len() + ASSERT.len() + wide + ");".len() > WIDE {
                    continue;
                }
                // the condition itself is not rewritten, so an assert inside it can be mended too
                edits.push((*at, at + ASSERT.len(), format!("let {name} = ")));
                edits.push((*ends, *close, format!(";\n{indent}{ASSERT}{args}")));
                count[1] += 1;
            }
        }
    }
    // from the end, so that no edit moves the place of one still to come
    edits.sort_by_key(|e| std::cmp::Reverse(e.0));
    let mut out = text.to_owned();
    for (from, to, new) in edits {
        out.replace_range(from..to, &new);
    }
    (count != [0; 2]).then_some((out, count))
}

// The blanks `line` opens with.
fn indent(line: &str) -> &str {
    &line[..line.len() - line.trim_start().len()]
}

// What a run says of what it mended in `shown`, whose text the builder last read otherwise.
pub(in crate::rustc) fn moved(shown: &str, [words, bound]: [usize; 2]) -> String {
    let mut out = String::new();
    if words > 0 {
        out = format!("rust-checks: {shown}: {words} assert message(s) of words alone moved into a `{OPENS}` comment above the assert\n");
    }
    if bound > 0 {
        out += &format!("rust-checks: {shown}: {bound} assert condition(s) bound to a local (`let {LOCAL} = ...;`), so the message shares its line\n");
    }
    out
}
