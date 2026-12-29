// What a name of the program holds where it is used: the word a call hands its function, each word of a `for` that binds it, or each
// binding that can reach the use.
// PROCESS: GUARD_EDIT_STATES_REASON.shell_route

use super::super::parse::{closing, name, split, trimmed, word, Program};
use super::{parts, Reader, Said, Span, MADE, UNREAD};

// PROCESS: GUESS
// The most words of one loop that are read.
const TURNS: usize = 20;

// The choice taken for each name that can hold more than one word, as an odometer: what is asked (by its place), the choice and
// how many there are.
#[derive(Default)]
pub(super) struct Picks(Vec<(usize, usize, usize)>);

impl Picks {
    fn pick(&mut self, key: usize, of: usize) -> usize {
        if let Some(&(_, at, _)) = self.0.iter().find(|(k, ..)| *k == key) {
            return at.min(of - 1);
        }
        self.0.push((key, 0, of));
        0
    }

    // The next set of choices; false once every one has been taken.
    pub(super) fn advance(&mut self) -> bool {
        while let Some(last) = self.0.last_mut() {
            last.1 += 1;
            if last.1 < last.2 {
                return true;
            }
            self.0.pop();
        }
        false
    }
}

// A `for`: what it binds, what it runs over, and where those names hold its words.
pub(super) struct Loop<'a> {
    at: usize,
    targets: Vec<&'a str>,
    over: Span,
    scope: Span,
}

impl Reader<'_, '_> {
    // What the name `text` holds where it is used at `at`.
    pub(super) fn named(&self, text: &str, at: usize, depth: usize) -> Said {
        let unread = || Said::Text(UNREAD.to_owned());
        let p = self.p;
        if let Some(&(_, given)) = self.env.iter().find(|(n, _)| *n == text) {
            // an argument is the caller's: its names are none of this function's parameters
            let caller = Reader { env: &[], ..*self };
            return caller.said(p, given, given.0, depth - 1);
        }
        let held = self
            .loops
            .iter()
            .filter(|l| l.scope.0 <= at && at < l.scope.1 && l.targets.contains(&text))
            .last();
        if let Some(held) = held {
            return self.turned(held, text, depth);
        }
        let given = reaching(p, bound(p, self.loops, text), at);
        let Some(&first) = given.first() else {
            return unread();
        };
        let value = if given.len() > 1 {
            // each binding a directory the program makes is one scratch
            let made = |v: &Span| matches!(self.said(p, *v, v.0, depth - 1), Said::Text(t) if t.starts_with(MADE));
            if given.iter().all(made) {
                return Said::Text(MADE.to_owned());
            }
            given[self.picks.borrow_mut().pick(first.0, given.len())]
        } else {
            first
        };
        match self.said(p, value, value.0, depth - 1) {
            Said::Words(mut words) if grown(p, text) => {
                words.push(UNREAD.to_owned());
                Said::Words(words)
            }
            other => other,
        }
    }

    // The word the loop gives `text` on the turn taken. A loop that unpacks gives it the element at its place in each element.
    fn turned(&self, held: &Loop, text: &str, depth: usize) -> Said {
        let unread = || Said::Text(UNREAD.to_owned());
        let p = self.p;
        let turn = |of: usize| self.picks.borrow_mut().pick(held.at, of.min(TURNS));
        if held.targets.len() == 1 {
            return match self.said(p, held.over, held.over.0, depth - 1) {
                Said::Words(mut words) if !words.is_empty() => {
                    Said::Text(words.swap_remove(turn(words.len())))
                }
                _ => unread(),
            };
        }
        let place = held.targets.iter().position(|t| *t == text);
        // `enumerate` and `zip` hand each name the words of one argument, turn by turn together
        let (s, e) = held.over;
        let of = |callee: &str| p.call((s, e), &[callee]);
        let paired = match (of("enumerate"), of("zip")) {
            (Some(args), _) => Some(place.filter(|&i| i == 1).and(args.first().copied())),
            (_, Some(args)) => Some(place.and_then(|i| args.get(i).copied())),
            _ => None,
        };
        if let Some(argument) = paired {
            return match argument.map(|a| self.said(p, a, a.0, depth - 1)) {
                Some(Said::Words(mut words)) if !words.is_empty() => {
                    Said::Text(words.swap_remove(turn(words.len())))
                }
                _ => unread(),
            };
        }
        let elements = self.display(held.over, depth);
        if elements.is_empty() {
            return unread();
        }
        let element = self.display(elements[turn(elements.len())], depth);
        match place.and_then(|i| element.get(i)) {
            Some(&of) => self.said(p, of, of.0, depth - 1),
            None => unread(),
        }
    }

    // The elements of a list or tuple written at `span`, or bound to the name there; none for any other.
    fn display(&self, span: Span, depth: usize) -> Vec<Span> {
        let p = self.p;
        let (s, e) = trimmed(&p.mask, span);
        if depth == 0 || s == e {
            return Vec::new();
        }
        if p.mask[s..e].starts_with(['[', '(']) && closing(&p.mask, s) == Some(e - 1) {
            return parts(p, (s + 1, e - 1), b",");
        }
        let given = bound(p, self.loops, &p.text[s..e]);
        reaching(p, given, s)
            .first()
            .map_or_else(Vec::new, |&v| self.display(v, depth - 1))
    }
}

// Each `for` of the program, a statement's or a comprehension's, in the order written.
pub(super) fn loops<'a>(p: &Program<'a>) -> Vec<Loop<'a>> {
    let mask = &p.mask;
    let mut out = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    for (i, c) in mask.bytes().enumerate() {
        match c {
            b'(' | b'[' | b'{' => open.push(i),
            b')' | b']' | b'}' => {
                open.pop();
            }
            b'f' if keyword_at(mask, i, "for") => out.extend(looped(p, i, open.last().copied())),
            _ => {}
        }
    }
    out
}

// Whether the word `w` stands alone at `i`.
fn keyword_at(mask: &str, i: usize, w: &str) -> bool {
    mask[i..].starts_with(w) && !mask[..i].ends_with(word) && !mask[i + w.len()..].starts_with(word)
}

// Where the first `w` at `from`'s own depth stands before `to`.
fn next(mask: &str, (from, to): Span, w: &str) -> Option<usize> {
    let mut depth = 0;
    mask[from..to].bytes().enumerate().find_map(|(i, c)| {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            _ => {}
        }
        (depth == 0 && keyword_at(mask, from + i, w)).then_some(from + i)
    })
}

// The `for` at `i`, `open` the bracket it stands in, a comprehension's.
fn looped<'a>(p: &Program<'a>, i: usize, open: Option<usize>) -> Option<Loop<'a>> {
    let mask = &p.mask;
    let (end, scope) = match open {
        Some(open) => {
            let close = closing(mask, open)?;
            (close, Some((open + 1, close)))
        }
        None => (split(mask, (i, mask.len()), b"\n")[0].1, None),
    };
    let within = next(mask, (i + 3, end), "in")?;
    let targets = p.text[i + 3..within]
        .split(',')
        .map(|t| t.trim_matches(|c: char| c.is_whitespace() || "()[]*".contains(c)))
        .filter(|t| name(t))
        .collect();
    let from = within + 2;
    let (over, scope) = match scope {
        Some(scope) => {
            let until = ["for", "if"]
                .iter()
                .filter_map(|w| next(mask, (from, end), w))
                .min();
            ((from, until.unwrap_or(end)), scope)
        }
        None => {
            let colon = split(mask, (from, end), b":")[0].1;
            (colon < end).then_some(())?;
            ((from, colon), p.body_of(i, colon))
        }
    };
    Some(Loop {
        at: i,
        targets,
        over: trimmed(mask, over),
        scope,
    })
}

// What each statement that binds `n` gives it, a `with`'s call among them (`with TemporaryDirectory() as d`); none where it is bound
// another way too, a `for` apart.
fn bound(p: &Program, loops: &[Loop], n: &str) -> Vec<Span> {
    let whole = (0, p.text.len());
    let assigned = p
        .statements(whole)
        .into_iter()
        .filter_map(|s| p.assigned(s));
    let mut out: Vec<Span> = assigned
        .filter(|(to, _)| *to == n)
        .map(|(_, v)| v)
        .collect();
    out.extend(opened(p, n));
    out.retain(|(s, e)| s < e);
    let looping = loops
        .iter()
        .filter(|l| l.targets.first() == Some(&n))
        .count();
    if out.len() + looping != p.binds(whole, n) {
        out.clear();
    }
    out.sort_unstable();
    out
}

// Of the values bound, those a use at `at` can hold: the last written before it, and, while that one is indented past the use,
// as the arm of an `if` is, the one before. Each of them where none is written before.
fn reaching(p: &Program, given: Vec<Span>, at: usize) -> Vec<Span> {
    let indent = |i: usize| {
        let line = &p.mask[p.mask[..i].rfind('\n').map_or(0, |n| n + 1)..];
        line.len() - line.trim_start_matches([' ', '\t']).len()
    };
    let mut out = Vec::new();
    for &v in given.iter().rev().filter(|v| v.1 <= at) {
        out.push(v);
        if indent(v.0) <= indent(at) {
            break;
        }
    }
    if out.is_empty() {
        given
    } else {
        out
    }
}

// Each call that a `with` opens as `n`, alone in its statement.
fn opened(p: &Program, n: &str) -> Vec<Span> {
    let mut at = 0;
    let lines = p.mask.split_inclusive('\n').filter_map(|line| {
        at += line.len();
        let with = line.trim_start().strip_prefix("with ")?;
        let (call, rest) = with.split_once(" as ")?;
        let from = at - with.len();
        (rest.split(':').next().map(str::trim) == Some(n)).then_some((from, from + call.len()))
    });
    lines.collect()
}

// Whether the list bound to `n` is given more words after.
fn grown(p: &Program, n: &str) -> bool {
    ["append", "extend", "insert"].iter().any(|f| {
        let call = format!("{n}.{f}(");
        p.mask
            .match_indices(&call)
            .any(|(i, _)| !p.mask[..i].ends_with(word))
    })
}
