// A Rust source's code alone, for a scan by lines.

// `text` with every string, character and comment blanked to spaces, its line breaks kept where they were.
#[must_use]
pub fn blanked(text: &str) -> String {
    without(text, true)
}

// `text` as [`blanked`] gives it but with its strings and characters as written: only its comments blanked.
#[must_use]
pub fn uncommented(text: &str) -> String {
    without(text, false)
}

// `text` with its comments blanked, and its strings and characters too where `literals` says so.
fn without(text: &str, literals: bool) -> String {
    let chars: Vec<char> = text.chars().collect();
    let at = |j: usize| chars.get(j).copied();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let ident_before = i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_');
        // where the blanked span ends, exclusive; `i` for none
        let end = match (c, at(i + 1)) {
            ('/', Some('/')) => chars[i..]
                .iter()
                .position(|c| *c == '\n')
                .map_or(chars.len(), |n| i + n),
            ('/', Some('*')) => {
                let (mut j, mut depth) = (i + 2, 1);
                while j < chars.len() && depth > 0 {
                    match (chars[j], at(j + 1)) {
                        ('/', Some('*')) => (depth, j) = (depth + 1, j + 1),
                        ('*', Some('/')) => (depth, j) = (depth - 1, j + 1),
                        _ => {}
                    }
                    j += 1;
                }
                j
            }
            ('"', _) => {
                let mut j = i + 1;
                while j < chars.len() && chars[j] != '"' {
                    j += if chars[j] == '\\' { 2 } else { 1 };
                }
                j + 1
            }
            ('r', _) if !ident_before || chars[i - 1] == 'b' => {
                let hashes = chars[i + 1..].iter().take_while(|c| **c == '#').count();
                let body = i + 2 + hashes;
                if at(i + 1 + hashes) == Some('"') {
                    (body..chars.len())
                        .find(|j| chars[*j] == '"' && (1..=hashes).all(|h| at(j + h) == Some('#')))
                        .map_or(chars.len(), |j| j + 1 + hashes)
                } else {
                    i
                }
            }
            // an escape's closing quote is past its first escaped character, which is itself `'` in `'\''`
            ('\'', Some('\\')) => (i + 3..chars.len())
                .find(|j| chars[*j] == '\'')
                .map_or(chars.len(), |j| j + 1),
            ('\'', _) if at(i + 2) == Some('\'') => i + 3,
            _ => i,
        };
        if end == i {
            out.push(c);
            i += 1;
        } else {
            let end = end.min(chars.len());
            let kept = |x: char| x == '\n' || !(literals || c == '/');
            let span = chars[i..end].iter();
            out.extend(span.map(|x| if kept(*x) { *x } else { ' ' }));
            i = end;
        }
    }
    out
}
