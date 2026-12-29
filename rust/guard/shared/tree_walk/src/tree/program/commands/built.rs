// A line the program builds: `.format`, `%`, a separator's `join`, `shlex.join` and `shlex.quote`.
// PROCESS: GUARD_EDIT_STATES_REASON.shell_route

use super::super::parse::{closing, split, Program};
use super::{keyword, parts, quoted, Reader, Said, Span, UNREAD};

impl Reader<'_, '_> {
    // What the expression at `(s, e)` gives where it builds a text; None where it builds none.
    pub(super) fn built(
        &self,
        src: &Program,
        (s, e): Span,
        at: usize,
        depth: usize,
    ) -> Option<Said> {
        let read = |of: Span| self.said(src, of, at, depth - 1);
        let text = |of: Span| match read(of) {
            Said::Text(t) => t,
            Said::Words(_) => UNREAD.to_owned(),
        };
        let filled = parts(src, (s, e), b"%");
        if let [template, values] = filled[..] {
            let values = match read(values) {
                Said::Text(t) => vec![t],
                Said::Words(words) => words,
            };
            return Some(Said::Text(percent(&text(template), &values)));
        }
        if let Some(args) = src.call((s, e), &["shlex.quote"]) {
            return args.first().map(|&a| Said::Text(quoted(&text(a))));
        }
        // the call of the method `m` that the expression ends with: its receiver and its arguments
        let method = |m: &str| {
            let call = format!(".{m}(");
            src.mask[s..e].rmatch_indices(&call).find_map(|(i, _)| {
                let open = s + i + call.len() - 1;
                (closing(&src.mask, open) == Some(e - 1))
                    .then(|| ((s, s + i), parts(src, (open + 1, e - 1), b",")))
            })
        };
        if let Some((receiver, args)) = method("format") {
            let values: Vec<_> = args
                .iter()
                .map(|&a| {
                    let (key, value) = keyword(src, a);
                    (key, text(value))
                })
                .collect();
            return Some(Said::Text(formatted(&text(receiver), &values)));
        }
        let ((from, to), args) = method("join")?;
        let receiver = &src.text[from..to];
        let shlex = receiver == "shlex";
        if !shlex && !receiver.starts_with(['\'', '"']) {
            return None;
        }
        let Said::Words(words) = read(*args.first()?) else {
            return Some(Said::Text(UNREAD.to_owned()));
        };
        Some(Said::Text(if shlex {
            words
                .iter()
                .map(|w| quoted(w))
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            words.join(&text((from, to)))
        }))
    }
}

// `template % values`, each conversion the next value.
fn percent(template: &str, values: &[String]) -> String {
    let (mut out, mut chars, mut next) = (String::new(), template.chars(), values.iter());
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        // past its flags and width to its letter
        match chars.find(|c| c.is_alphabetic() || matches!(c, '%' | '(')) {
            Some('%') => out.push('%'),
            // one given by name is not read
            Some('(') => {
                chars.find(|&c| c == ')');
                chars.next();
                out.push_str(UNREAD);
            }
            _ => out.push_str(next.next().map_or(UNREAD, String::as_str)),
        }
    }
    out
}

// `template.format(values)`: a field takes the next value, the value at its number, or the one given by its name.
fn formatted(template: &str, values: &[(Option<&str>, String)]) -> String {
    let (mut out, mut chars, mut next) = (String::new(), template.chars().peekable(), 0);
    let placed = |i: usize| values.iter().filter(|(k, _)| k.is_none()).nth(i);
    while let Some(c) = chars.next() {
        if matches!(c, '{' | '}') && chars.next_if_eq(&c).is_some() {
            out.push(c);
        } else if c == '{' {
            let field: String = chars.by_ref().take_while(|&c| c != '}').collect();
            let key = split(&field, (0, field.len()), b":!")[0];
            let key = &field[key.0..key.1];
            let value = if key.is_empty() {
                next += 1;
                placed(next - 1)
            } else if let Ok(i) = key.parse() {
                placed(i)
            } else {
                values.iter().find(|(k, _)| *k == Some(key))
            };
            out.push_str(value.map_or(UNREAD, |(_, v)| v));
        } else {
            out.push(c);
        }
    }
    out
}
