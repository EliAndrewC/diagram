// A program with each path it joins from pieces written as the one literal the pieces make, so that every reader of a literal judges
// it as it judges a path spelled whole: `G = 'rust/guard/'` then `put(G + 'command_rules/src/a.rs')` names a guard file in neither of
// its literals. The joins read are `+`, `/`, an f-string, `Path(a, b)`, `os.path.join(a, b)`, and a template filled by `%` or `.format`
// (`template`), nested in each other and in parentheses.
//
// A piece is a literal, a root (`Program::roots`), or computed. A join with a computed piece is folded only where one of the program's
// own literals in that place, or any name, makes a path the caller asks about (`for p in ['a.rs']: open(G + p, 'w')`), and only where it
// reaches a write (`Sinks`); the join is then read as that path. Without the second, a program that lists or reads the guards' files by
// such a join, and writes its report elsewhere, is taken for one that writes them.
// PROCESS: GUARD_EDIT_STATES_REASON.shell_route

use std::cell::OnceCell;
use std::collections::BTreeSet;

use super::parse::{closing, split, trimmed, word, Program};
use super::root::scratch_rooted;
use super::{in_literal, literals, resolve, UNREAD_WRITERS};

mod template;

// PROCESS: NONE
// How deep a join inside a join is read, and how many times a root made of an earlier one is followed: a GUESS, past any program seen.
const DEPTH: usize = 6;

#[derive(Clone, PartialEq)]
enum Piece {
    Text(String),
    // a path's join between the piece before and the one after
    Slash,
    Computed,
}

// The path the pieces make, `fill` in each computed one's place. An absolute part drops what a path's join puts before it.
fn made(pieces: &[Piece], fill: &str) -> String {
    let (mut out, mut slash) = (String::new(), false);
    for piece in pieces {
        let text = match piece {
            Piece::Slash => {
                slash = true;
                continue;
            }
            Piece::Text(t) => t,
            Piece::Computed => fill,
        };
        if slash && text.starts_with('/') {
            out.clear();
        } else if slash && !out.is_empty() && !out.ends_with('/') {
            out.push('/');
        }
        out.push_str(text);
        slash = false;
    }
    out
}

// The program (`without_text`'s copy) with its joins folded, run in `dir`; None where none is.
pub(super) fn folded(
    body: &str,
    dir: Option<&str>,
    wanted: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let spelled = |_: (usize, usize), pieces: &[Piece]| {
        (!pieces.contains(&Piece::Computed)).then(|| made(pieces, ""))
    };
    // a root joined from an earlier root is one only once that join is folded
    let mut text = body.to_owned();
    for _ in 0..DEPTH {
        let next = pass(&Program::new(&text), &spelled);
        if next == text {
            break;
        }
        text = next;
    }
    // a template the program does not spell where it is filled may be any of several, read one a turn
    let (mut turn, mut turns) = (0, 1);
    while turn < turns {
        (text, turns) = filled(&text, turn, dir, wanted);
        turn += 1;
    }
    (text != body).then_some(text)
}

// The program with each join that holds a computed piece, or a template read in this turn, folded where it names an asked file and
// reaches a write; and how many turns there are.
fn filled(
    text: &str,
    turn: usize,
    dir: Option<&str>,
    wanted: &dyn Fn(&str) -> bool,
) -> (String, usize) {
    let at = |path: &str| resolve(path, dir.unwrap_or("/"));
    // a literal that names an asked file by itself is judged there, and put in a join it would make any path look like one
    let fills: BTreeSet<&str> = literals(text)
        .map(|(_, lit)| lit)
        .filter(|lit| !lit.contains(['$', '{', '%']) && !wanted(&at(lit)))
        .collect();
    let program = Program::new(text);
    program.turn.set(Some((turn, 0)));
    // read only once a join is found that could name an asked file: most programs hold none
    let sinks = OnceCell::new();
    let computed = |span: (usize, usize), pieces: &[Piece]| {
        let asked = |fill: &str| {
            let path = made(pieces, fill);
            wanted(&at(&path)).then_some(path)
        };
        // with nothing known before the first literal, that literal is judged as it stands and only the program's own can lead it
        let led = pieces.first() == Some(&Piece::Computed);
        let any = if led { None } else { asked("_") };
        // a root meets what follows it at a separator: a path in front of a word is the text of some other join
        let meets = pieces.get(1).is_some_and(|next| match next {
            Piece::Text(text) => text.starts_with('/'),
            Piece::Slash => true,
            Piece::Computed => false,
        });
        // `rust/guard/` put after `rust/gate/crates/` names a guard file that the program does not: it starts the path over
        let open = pieces.iter().position(|x| *x == Piece::Computed);
        let (before, rest) = pieces.split_at(open.unwrap_or(pieces.len()));
        let before = made(before, "");
        let over = |fill: &str| {
            let first = fill.split('/').next().filter(|dir| !dir.is_empty());
            first.is_some_and(|first| before.split('/').any(|dir| dir == first))
                && wanted(&at(&made(rest, fill)))
        };
        let fits = |fill: &&&str| (!led || meets || fill.ends_with('/')) && !over(fill);
        let path = any.or_else(|| fills.iter().filter(fits).find_map(|fill| asked(fill)))?;
        let first = text[span.0..].find(['\'', '"']).map(|i| span.0 + i);
        let scratch = led && first.is_some_and(|quote| scratch_rooted(text, quote));
        let reached = || {
            sinks
                .get_or_init(|| Sinks::of(&program))
                .reached(&program, span)
        };
        (!scratch && reached()).then_some(path)
    };
    let out = pass(&program, &computed);
    (out, program.turn.get().map_or(0, |(_, turns)| turns))
}

// Where a program writes: the path of each write, and what it hands to a writer that is not followed or to a function of its own that
// writes, by itself or through another.
struct Sinks(Vec<(usize, usize)>);

impl Sinks {
    fn of(p: &Program) -> Self {
        let all = (0, p.text.len());
        // the arguments of each call of `callee`, a text that ends where the call's parenthesis may open
        let handed = |callee: &str| -> Vec<(usize, usize)> {
            p.mask
                .match_indices(callee)
                .filter(|&(i, _)| !p.mask[..i].ends_with(word) || !callee.starts_with(word))
                .filter_map(|(i, _)| {
                    let open = i + p.mask[i..].find('(')?;
                    Some((open, closing(&p.mask, open)?))
                })
                .collect()
        };
        let mut spans = p.writes(all);
        for writer in UNREAD_WRITERS {
            spans.extend(handed(writer));
        }
        let lambdas = p.statements(all).into_iter().filter_map(|st| {
            let (name, rhs) = p.assigned(st)?;
            p.text[rhs.0..].starts_with("lambda").then_some((name, rhs))
        });
        let mut own: Vec<_> = p.defs().into_iter().map(|d| (d.name, d.body)).collect();
        own.extend(lambdas);
        // each round takes the functions that hold a sink of the rounds before, until none is left that does
        while let Some(i) = own.iter().position(|(_, body)| {
            let inside = |(s, e): &(usize, usize)| body.0 <= *s && *e <= body.1;
            spans.iter().any(inside)
        }) {
            let (name, _) = own.swap_remove(i);
            spans.extend(handed(&format!("{name}(")));
        }
        Sinks(spans)
    }

    // Whether a join stands in a sink, or is bound to a name that does.
    fn reached(&self, p: &Program, (from, to): (usize, usize)) -> bool {
        let within = |(s, e): (usize, usize)| s <= from && to <= e;
        let named = |n: &str, (s, e): (usize, usize)| {
            p.mask[s..e].split(|c: char| !word(c)).any(|w| w == n)
        };
        self.0.iter().any(|&sink| within(sink))
            || p.statements((0, p.text.len())).into_iter().any(|st| {
                p.assigned(st).is_some_and(|(n, rhs)| {
                    within(rhs) && self.0.iter().any(|&sink| named(n, sink))
                })
            })
    }
}

// The program with each join of two pieces or more that `path` gives a path for, by its span, written as that path's literal.
fn pass(p: &Program, path: &dyn Fn((usize, usize), &[Piece]) -> Option<String>) -> String {
    let body = p.text;
    let (mut out, mut done, mut at) = (String::with_capacity(body.len()), 0, 0);
    while let Some(c) = p.mask[at..].chars().next() {
        let called =
            c == '(' && p.mask[..at].ends_with(|b: char| word(b) || matches!(b, ')' | ']'));
        let fold = |(end, pieces): (usize, Vec<Piece>)| {
            let texts = pieces.iter().any(|x| matches!(x, Piece::Text(_)));
            let made = (pieces.len() > 1 && texts).then(|| path((at, end), &pieces))??;
            // `tests.rs::name` names a test, not a file
            let literal = !made.is_empty() && made.chars().all(in_literal) && !made.contains("::");
            literal.then_some((end, made, pieces.contains(&Piece::Slash)))
        };
        // the whole join, else the parenthesis or the call it opens with, whose method then stands (`(G / 'a').write_text(`)
        let found = (!called)
            .then(|| {
                chain(p, at, 0)
                    .and_then(fold)
                    .or_else(|| base(p, at, 0).and_then(fold))
            })
            .flatten();
        if let Some((end, made, slash)) = found {
            out.push_str(&body[done..at]);
            out.push_str(&if slash {
                format!("Path('{made}')")
            } else {
                format!("'{made}'")
            });
            (at, done) = (end, end);
        } else if word(c) {
            at = dotted(&p.mask, at);
        } else if matches!(c, '\'' | '"') {
            at = string_end(&p.mask, at).unwrap_or(body.len());
        } else {
            at += c.len_utf8();
        }
    }
    out + &body[done..]
}

// Where the dotted name at `at` ends.
fn dotted(mask: &str, at: usize) -> usize {
    mask[at..]
        .find(|c: char| !word(c) && c != '.')
        .map_or(mask.len(), |i| at + i)
}

// Where the dotted name at `at` ends, a `.format` it calls left for the template before it.
fn before_format(mask: &str, at: usize) -> usize {
    let end = dotted(mask, at);
    mask[at..end]
        .strip_suffix(".format")
        .filter(|before| !before.is_empty() && mask[end..].starts_with('('))
        .map_or(end, |before| at + before.len())
}

// Where the string whose quote is at `at` ends, past its closing quote.
fn string_end(mask: &str, at: usize) -> Option<usize> {
    let quote = mask[at..].chars().next()?;
    Some(at + 2 + mask[at + 1..].find(quote)?)
}

// The join starting at `at`: where it ends, and its pieces.
fn chain(p: &Program, at: usize, depth: usize) -> Option<(usize, Vec<Piece>)> {
    let (mut end, mut pieces) = atom(p, at, depth)?;
    loop {
        let rest = p.mask[end..].trim_start();
        let slash = rest.starts_with('/');
        // `//`, `+=` and `/=` join nothing
        if !(slash || rest.starts_with('+')) || rest[1..].starts_with(['/', '=']) {
            break;
        }
        let next = p.mask.len() - rest[1..].trim_start().len();
        let Some((stop, more)) = atom(p, next, depth) else {
            break;
        };
        if slash {
            pieces.push(Piece::Slash);
        }
        pieces.extend(more);
        end = stop;
    }
    Some((end, pieces))
}

// One operand: what `followed` reads, a template's places filled by the `%` after it.
fn atom(p: &Program, at: usize, depth: usize) -> Option<(usize, Vec<Piece>)> {
    let (end, pieces) = followed(p, at, depth)?;
    template::percent(p, (at, end), &pieces, depth).or(Some((end, pieces)))
}

// What `base` reads, a template's places filled by its `.format`, computed where another method, a call or an index follows it.
fn followed(p: &Program, at: usize, depth: usize) -> Option<(usize, Vec<Piece>)> {
    let (mut end, mut pieces) = base(p, at, depth)?;
    while let Some(c) = p.mask[end..]
        .chars()
        .next()
        .filter(|c| matches!(c, '.' | '(' | '['))
    {
        if let Some(made) = template::formatted(p, (at, end), &pieces, depth) {
            (end, pieces) = made;
            continue;
        }
        end = if c == '.' {
            before_format(&p.mask, end)
        } else {
            closing(&p.mask, end)? + 1
        };
        pieces = vec![Piece::Computed];
    }
    Some((end, pieces))
}

// An operand with nothing after it: a string, a name, a call that joins its arguments, or a join in parentheses.
fn base(p: &Program, at: usize, depth: usize) -> Option<(usize, Vec<Piece>)> {
    let computed = |end| Some((end, vec![Piece::Computed]));
    let first = p.mask[at..].chars().next()?;
    if matches!(first, '\'' | '"') {
        return string(p, at, at);
    }
    if first == '(' {
        let close = closing(&p.mask, at)?;
        return arguments(p, (at + 1, close), depth)
            .filter(|args| args.len() == 1)
            .map_or_else(
                || computed(close + 1),
                |mut args| Some((close + 1, args.remove(0))),
            );
    }
    if !word(first) {
        return None;
    }
    let end = before_format(&p.mask, at);
    let name = &p.text[at..end];
    if p.mask[end..].starts_with(['\'', '"']) {
        return string(p, at, end);
    }
    let joins = matches!(
        name,
        "Path" | "pathlib.Path" | "str" | "os.path.join" | "path.join" | "join"
    );
    if joins && p.mask[end..].starts_with('(') {
        let close = closing(&p.mask, end)?;
        return arguments(p, (end + 1, close), depth).map_or_else(
            || computed(close + 1),
            |args| Some((close + 1, args.join(&Piece::Slash))),
        );
    }
    p.root(name, &[]).map_or_else(
        || computed(end),
        |v| Some((end, vec![Piece::Text(v.to_owned())])),
    )
}

// The pieces of each argument in a span, an argument that is no join read as computed; None past `DEPTH`.
fn arguments(p: &Program, span: (usize, usize), depth: usize) -> Option<Vec<Vec<Piece>>> {
    let read = |arg| {
        let (s, e) = trimmed(&p.mask, arg);
        chain(p, s, depth + 1)
            .filter(|(end, _)| *end == e)
            .map_or_else(|| vec![Piece::Computed], |(_, pieces)| pieces)
    };
    (depth < DEPTH).then(|| split(&p.mask, span, b",").into_iter().map(read).collect())
}

// The pieces of the string whose prefix is at `at` and quote at `quote`: its text, or an f-string's texts and placeholders. A string
// that is no path is computed.
fn string(p: &Program, at: usize, quote: usize) -> Option<(usize, Vec<Piece>)> {
    let end = string_end(&p.mask, quote)?;
    let mut rest = &p.text[quote + 1..end - 1];
    if !rest.chars().all(in_literal) {
        return Some((end, vec![Piece::Computed]));
    }
    let mut pieces = Vec::new();
    if p.text[at..quote].contains(['f', 'F']) {
        while let Some((text, (name, after))) = rest
            .split_once('{')
            .and_then(|(text, tail)| Some((text, tail.split_once('}')?)))
        {
            pieces.push(Piece::Text(text.to_owned()));
            pieces.push(
                p.root(name, &[])
                    .map_or(Piece::Computed, |v| Piece::Text(v.to_owned())),
            );
            rest = after;
        }
    }
    // an f-string that starts with its placeholder starts with nothing
    pieces.push(Piece::Text(rest.to_owned()));
    pieces.retain(|x| *x != Piece::Text(String::new()));
    Some((end, pieces))
}

#[cfg(test)]
mod tests;
