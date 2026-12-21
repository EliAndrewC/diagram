// A RUST SOURCE WITHOUT ITS COMMENTS (485 T58's lexer, here since 495 T35 for its second reader): `l7r-gate rust comments` and the
// hand-in's own-build question (`land/hand_in/own_check.rs`) each ask whether a source changed in more than its comments.

// Is `c` a char a Rust identifier holds, so `r#` or `b'` after it is not a literal's opening?
fn ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// `src` with its comments taken out, each run of whitespace outside a literal read as one space; None where a literal or block
// comment never ends, read as code by its caller.
#[must_use]
pub fn strip(src: &str) -> Option<String> {
    let s: Vec<char> = src.chars().collect();
    let (mut out, mut i) = (String::new(), 0);
    let gap = |out: &mut String| {
        if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
    };
    while i < s.len() {
        let c = s[i];
        let next = s.get(i + 1).copied();
        let prev_ident = i > 0 && ident(s[i - 1]);
        if c.is_whitespace() {
            gap(&mut out);
            i += 1;
        } else if c == '/' && next == Some('/') {
            gap(&mut out);
            i = s[i..]
                .iter()
                .position(|&x| x == '\n')
                .map_or(s.len(), |n| i + n);
        } else if c == '/' && next == Some('*') {
            let (mut depth, mut j) = (1, i + 2);
            while depth > 0 {
                match (s.get(j), s.get(j + 1)) {
                    (None, _) => return None,
                    (Some('/'), Some('*')) => (depth, j) = (depth + 1, j + 2),
                    (Some('*'), Some('/')) => (depth, j) = (depth - 1, j + 2),
                    _ => j += 1,
                }
            }
            gap(&mut out);
            i = j;
        } else if !prev_ident
            && (c == 'r' || (c == 'b' && next == Some('r')))
            && raw(&s, i).is_some()
        {
            let j = raw(&s, i)?;
            out.extend(&s[i..j]);
            i = j;
        } else if c == '"' || (!prev_ident && c == 'b' && next == Some('"')) {
            let mut j = if c == '"' { i + 1 } else { i + 2 };
            loop {
                match s.get(j) {
                    None => return None,
                    Some('\\') => j += 2,
                    Some('"') => break,
                    _ => j += 1,
                }
            }
            out.extend(&s[i..=j]);
            i = j + 1;
        } else if c == '\'' || (!prev_ident && c == 'b' && next == Some('\'')) {
            let quote = if c == '\'' { i } else { i + 1 };
            let j = match (s.get(quote + 1), s.get(quote + 2)) {
                // an escape: to the closing quote
                (Some('\\'), _) => s
                    .get(quote + 3..)?
                    .iter()
                    .position(|&x| x == '\'')
                    .map(|n| quote + 3 + n)?,
                // one char, then its quote
                (Some(_), Some('\'')) => quote + 2,
                // a lifetime or a label: the quote alone
                _ => quote,
            };
            out.extend(&s[i..=j]);
            i = j + 1;
        } else {
            out.push(c);
            i += 1;
        }
    }
    Some(out.trim_end().to_owned())
}

// The end of the raw string `r#"..."#` (or `br`) opening at `i`, None where none opens there or it never closes.
fn raw(s: &[char], i: usize) -> Option<usize> {
    let mut j = if s[i] == 'b' { i + 2 } else { i + 1 };
    let hashes = s[j..].iter().take_while(|&&x| x == '#').count();
    j += hashes;
    if s.get(j) != Some(&'"') {
        return None;
    }
    let close: Vec<char> = std::iter::once('"')
        .chain(std::iter::repeat_n('#', hashes))
        .collect();
    (j + 1..=s.len().saturating_sub(close.len()))
        .find(|&k| s[k..k + close.len()] == close[..])
        .map(|k| k + close.len())
}

#[cfg(test)]
mod tests {
    use super::strip;

    #[test]
    fn the_lexer_takes_out_every_comment_and_keeps_literals() {
        let code = "fn f() { let s = \"// no\"; } // yes\n/* block /* nested */ */ g();";
        assert_eq!(strip(code).unwrap(), "fn f() { let s = \"// no\"; } g();");
        // doc comments are comments too (the plan review of 2026-12-15)
        assert_eq!(strip("/// doc\n//! inner\n//// plain\nx").unwrap(), "x");
        assert_eq!(strip("/** d */ /*! i */ /*** p */ /**/ x").unwrap(), "x");
        // raw and byte strings, a raw identifier, escapes, chars and lifetimes
        assert_eq!(strip("r#\"a // \"# b").unwrap(), "r#\"a // \"# b");
        assert_eq!(strip("br\"// x\" y").unwrap(), "br\"// x\" y");
        assert_eq!(strip("r#type // c").unwrap(), "r#type");
        // cut short inside an escape, it never ends (501 T42)
        assert_eq!(strip("a '\\"), None);
        assert_eq!(strip("bar\"s\"").unwrap(), "bar\"s\"");
        assert_eq!(strip("\"a\\\"// b\" c").unwrap(), "\"a\\\"// b\" c");
        assert_eq!(strip("b\"// q\" z").unwrap(), "b\"// q\" z");
        assert_eq!(
            strip("'/' '\\'' b'/' fn f<'a>(x: &'a u8) // c").unwrap(),
            "'/' '\\'' b'/' fn f<'a>(x: &'a u8)"
        );
        // what never closes is no answer
        for open in ["/* x", "\"x", "r\"x", "'\\x"] {
            assert_eq!(strip(open), None, "{open}");
        }
    }
}
