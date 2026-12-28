// A path made from a template, `'g/%s' % p` or `'g/{}'.format(p)`, read as an f-string is: the template's texts, and in each place it
// leaves open the pieces of the value put there. A value that is formatted (`%03d`, `{:>4}`), or that the program hands over whole
// (`'%(name)s' % d`, `format(*xs)`), is computed.
//
// A template that no literal or root spells where it is filled (`T % p`, T bound in a function, twice, by a loop or as a parameter) is
// one the program binds to that name, else any it holds: each is read in a turn of its own (`Program::turn`).
// PROCESS: GUARD_EDIT_STATES_REASON.shell_route

use super::{arguments, closing, followed, literals, split, trimmed, word, Piece, Program};

// The values a template is given, each with its keyword or its key, empty for a value given by its place.
type Given<'a> = Vec<(&'a str, Vec<Piece>)>;

// A template's next open place: the text before it, its key and whether its value stands there as it is, and the text after it. An
// escaped `%%` or `{{` opens no place, and its one character ends the text before.
type Open<'a> = (&'a str, Option<(&'a str, bool)>, &'a str);
type Next = fn(&str) -> Option<Open>;

// The call of `.format` at `end`, after a template of these pieces: where it ends, and the pieces the template makes.
pub(super) fn formatted(
    p: &Program,
    (at, end): (usize, usize),
    pieces: &[Piece],
    depth: usize,
) -> Option<(usize, Vec<Piece>)> {
    p.mask[end..].strip_prefix(".format(")?;
    let open = end + ".format".len();
    let close = closing(&p.mask, open)?;
    let values = given(p, (open + 1, close), b"=", depth)?;
    Some((
        close + 1,
        put(&held(p, (at, end), pieces, braces), &values, braces),
    ))
}

// The `%` after a template of these pieces, and its values: where they end, and the pieces the template makes.
pub(super) fn percent(
    p: &Program,
    (at, end): (usize, usize),
    pieces: &[Piece],
    depth: usize,
) -> Option<(usize, Vec<Piece>)> {
    let rest = p.mask[end..].trim_start().strip_prefix('%')?;
    // `%=` binds a name anew
    if rest.starts_with('=') {
        return None;
    }
    let value = p.mask.len() - rest.trim_start().len();
    let (stop, values) = operand(p, value, depth)?;
    Some((
        stop,
        put(&held(p, (at, end), pieces, percents), &values, percents),
    ))
}

// The template's pieces; for an operand the program computes, those of the template read in this turn, if it holds any.
fn held(p: &Program, (at, end): (usize, usize), pieces: &[Piece], next: Next) -> Vec<Piece> {
    let known = || pieces.to_vec();
    let Some((turn, turns)) = p.turn.get().filter(|_| pieces == [Piece::Computed]) else {
        return known();
    };
    let name = &p.text[at..end];
    let of = |lit: &str| vec![Piece::Text(lit.to_owned())];
    let all: Vec<_> = literals(p.text)
        .filter(|(_, lit)| put(&of(lit), &[], next).contains(&Piece::Computed))
        .collect();
    // `T = 'g/%s'` and `def f(T='g/%s')`
    let bound = |&&(start, _): &&(usize, &str)| {
        let before = p.text[..start - 1].trim_end().strip_suffix('=');
        before
            .and_then(|b| b.trim_end().strip_suffix(name))
            .is_some_and(|b| !b.ends_with(word))
    };
    let own: Vec<_> = all.iter().filter(bound).copied().collect();
    // a parameter's default is not the one template it may be handed
    let default = |&(start, _): &(usize, &str)| {
        let line = p.text[..start].rsplit('\n').next();
        line.is_some_and(|line| line.trim_start().starts_with("def "))
    };
    let read = if own.is_empty() || own.iter().any(default) {
        all
    } else {
        own
    };
    p.turn.set(Some((turn, turns.max(read.len()))));
    read.get(turn).map_or_else(known, |(_, lit)| of(lit))
}

// The values after a `%`: a tuple's, a dict's by their keys, or the one operand.
fn operand<'a>(p: &Program<'a>, at: usize, depth: usize) -> Option<(usize, Given<'a>)> {
    if p.mask[at..].starts_with(['(', '{']) {
        let close = closing(&p.mask, at)?;
        let values = given(p, (at + 1, close), b":", depth)?;
        if p.mask[at..].starts_with('{') || values.len() > 1 {
            return Some((close + 1, values));
        }
    }
    let (stop, value) = followed(p, at, depth)?;
    Some((stop, vec![("", value)]))
}

// The values in a span, each split from its name at `sep`.
fn given<'a>(p: &Program<'a>, span: (usize, usize), sep: &[u8], depth: usize) -> Option<Given<'a>> {
    let read = |arg| {
        let (key, value) = match split(&p.mask, arg, sep)[..] {
            [key, value] => {
                let (s, e) = trimmed(&p.mask, key);
                (p.text[s..e].trim_matches(['\'', '"']), value)
            }
            _ => ("", arg),
        };
        Some((key, arguments(p, value, depth)?.concat()))
    };
    split(&p.mask, span, b",").into_iter().map(read).collect()
}

// The pieces with each place their texts leave open filled from the values.
fn put(pieces: &[Piece], values: &[(&str, Vec<Piece>)], next: Next) -> Vec<Piece> {
    let (mut out, mut place) = (Vec::new(), 0);
    for piece in pieces {
        let Piece::Text(text) = piece else {
            out.push(piece.clone());
            continue;
        };
        let mut rest = text.as_str();
        while let Some((before, hole, after)) = next(rest) {
            out.push(Piece::Text(before.to_owned()));
            rest = after;
            let Some((key, plain)) = hole else {
                continue;
            };
            let value = if key.is_empty() {
                place += 1;
                values.get(place - 1)
            } else if let Ok(n) = key.parse::<usize>() {
                values.get(n)
            } else {
                values.iter().find(|(k, _)| *k == key)
            };
            let value = value.filter(|_| plain).map(|(_, v)| v.clone());
            out.extend(value.unwrap_or_else(|| vec![Piece::Computed]));
        }
        out.push(Piece::Text(rest.to_owned()));
    }
    out.retain(|x| *x != Piece::Text(String::new()));
    out
}

// `%s`, `%(name)s`, or a formatted `%03d`.
fn percents(text: &str) -> Option<Open<'_>> {
    let (before, rest) = text.split_once('%')?;
    if let Some(after) = rest.strip_prefix('%') {
        return Some((&text[..=before.len()], None, after));
    }
    let (key, rest) = rest
        .strip_prefix('(')
        .and_then(|r| r.split_once(')'))
        .unwrap_or(("", rest));
    let kind = rest.trim_start_matches(|c: char| c.is_ascii_digit() || "#-+.*".contains(c));
    let mut after = kind.chars();
    after.next()?;
    Some((before, Some((key, rest.starts_with('s'))), after.as_str()))
}

// `{}`, `{0}`, `{name}`, or a formatted `{0:>4}`.
fn braces(text: &str) -> Option<Open<'_>> {
    let (before, rest) = text.split_once('{')?;
    if let Some(after) = rest.strip_prefix('{') {
        return Some((&text[..=before.len()], None, after));
    }
    let (field, after) = rest.split_once('}')?;
    let key = field.split([':', '!']).next().unwrap_or(field);
    Some((before, Some((key, key.len() == field.len())), after))
}
