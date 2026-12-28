// The parse of a Python program on its mask: its statements, roots and functions, the places each function builds from its
// parameter, and its writes and their receivers.

use std::cell::Cell;

use super::literal_at;

// One piece of a path a function builds: the text of a literal, spelled there or bound to a root, or the parameter.
#[derive(Clone)]
pub(super) enum Part {
    Text(String),
    Param,
}

// How a function builds the path it writes from its parameter: the parts in order, either concatenated (`+`, an f-string) or,
// with `slash`, joined as a path (`/`, `os.path.join`, `Path(a, b)`), where a part starting with `/` restarts it.
#[derive(Clone)]
pub(super) struct Place {
    pub(super) slash: bool,
    pub(super) parts: Vec<Part>,
}

impl Place {
    // The path, the parameter bound to the call's literal `lit`.
    pub(super) fn with(&self, lit: &str) -> String {
        let mut out = String::new();
        for part in &self.parts {
            let v = match part {
                Part::Text(t) => t.as_str(),
                Part::Param => lit,
            };
            if self.slash && v.starts_with('/') {
                out.clear();
            } else if self.slash && !out.is_empty() && !out.ends_with('/') {
                out.push('/');
            }
            out.push_str(v);
        }
        out
    }
}

// A function the program defines: where its `def` starts, its name, each parameter a call can bind (its name and its position, `None`
// where it is keyword-only), and the span of its body.
pub(super) struct Def<'a> {
    pub(super) at: usize,
    pub(super) name: &'a str,
    pub(super) params: Vec<(&'a str, Option<usize>)>,
    pub(super) body: (usize, usize),
}

// A program read for its functions: its text (for most callers `without_text`'s copy), the same text with each string's content
// `~` and each comment blank (`mask`), and its roots, each a top-level name bound once, to a literal or a `Path` of one, with
// that literal. `turn` is `joins`' own: which of the templates an operand may hold it reads, and the most that one may; None, none.
pub(super) struct Program<'a> {
    pub(super) text: &'a str,
    pub(super) mask: String,
    pub(super) roots: Vec<(&'a str, &'a str)>,
    pub(super) turn: Cell<Option<(usize, usize)>>,
}

// Whether `c` can be in a Python name.
pub(super) fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// Whether `s` is a Python name.
pub(super) fn name(s: &str) -> bool {
    s.chars().next().is_some_and(|c| !c.is_numeric()) && s.chars().all(word)
}

// The program byte for byte with each string's content `~` and each comment blank, so that the brackets, commas, `def`s and calls
// found in it are its code's alone: a parenthesis or a `def` inside a string or a comment is neither. It reads single, double and
// triple quotes and a backslash's escape; a string in single or double quotes that is not closed ends with its line.
pub(super) fn mask(body: &str) -> String {
    let b = body.as_bytes();
    let mut out = b.to_vec();
    let mut i = 0;
    while let Some(&ch) = b.get(i) {
        match ch {
            b'#' => {
                while let Some(o) = out.get_mut(i).filter(|o| **o != b'\n') {
                    *o = b' ';
                    i += 1;
                }
            }
            q @ (b'\'' | b'"') => {
                let triple = b.get(i + 1..i + 3) == Some(&[q, q][..]);
                i += if triple { 3 } else { 1 };
                while let Some(&c) = b.get(i) {
                    let closes = c == q && (!triple || b.get(i + 1..i + 3) == Some(&[q, q][..]));
                    if closes || (!triple && c == b'\n') {
                        i += if closes && triple { 2 } else { 0 };
                        break;
                    }
                    let skip = if c == b'\\' { 2 } else { 1 };
                    for o in out.iter_mut().skip(i).take(skip) {
                        *o = b'~';
                    }
                    i += skip;
                }
            }
            _ => {}
        }
        i += 1;
    }
    // every byte put in is ASCII, and a character's bytes are replaced all or none, so the copy stays UTF-8
    String::from_utf8(out).unwrap_or_else(|e| unreachable!("{e}"))
}

// The index of the bracket closing the one at `open`.
pub(super) fn closing(mask: &str, open: usize) -> Option<usize> {
    let mut depth = 0;
    for (i, c) in mask.bytes().enumerate().skip(open) {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

// The spans of `mask[from..to]` between the bytes of `sep` that stand outside brackets.
pub(super) fn split(mask: &str, (from, to): (usize, usize), sep: &[u8]) -> Vec<(usize, usize)> {
    let (mut out, mut depth, mut at) = (Vec::new(), 0, from);
    for (i, c) in mask.bytes().enumerate().take(to).skip(from) {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            _ if depth == 0 && sep.contains(&c) => {
                out.push((at, i));
                at = i + 1;
            }
            _ => {}
        }
    }
    out.push((at, to));
    out
}

// Whether a statement starting at `s` stands at the program's top level: its line starts unindented. So one after a `;` on such a
// line counts (`python3 -c "import sys; r = ...; ..."` binds its root there), and one indented under a block never does.
pub(super) fn top_level(text: &str, s: usize) -> bool {
    let line = text[..s].rfind('\n').map_or(0, |i| i + 1);
    !text[line..].starts_with([' ', '\t'])
}

// The span with the whitespace at its ends dropped, read on the mask, so a comment ends a statement as a blank does.
pub(super) fn trimmed(text: &str, (from, to): (usize, usize)) -> (usize, usize) {
    let s = &text[from..to];
    let start = from + (s.len() - s.trim_start().len());
    (start, start + s.trim().len())
}

impl<'a> Program<'a> {
    pub(super) fn new(text: &'a str) -> Self {
        let mut p = Program {
            text,
            mask: mask(text),
            roots: Vec::new(),
            turn: Cell::new(None),
        };
        for (s, e) in p.statements((0, text.len())) {
            let Some((n, rhs)) = p.assigned((s, e)).filter(|_| top_level(&p.mask, s)) else {
                continue;
            };
            let value = p.literal(rhs).or_else(|| {
                p.call(rhs, &["Path", "pathlib.Path"])
                    .filter(|args| args.len() == 1)
                    .and_then(|args| p.literal(args[0]))
            });
            if let Some(v) = value.filter(|_| p.binds((0, text.len()), n) == 1) {
                p.roots.push((n, v));
            }
        }
        p
    }

    // The statements of a span: its pieces between newlines and `;`, outside brackets, each trimmed, none empty.
    pub(super) fn statements(&self, span: (usize, usize)) -> Vec<(usize, usize)> {
        split(&self.mask, span, b"\n;")
            .into_iter()
            .map(|s| trimmed(&self.mask, s))
            .filter(|(s, e)| s < e)
            .collect()
    }

    // `NAME = <rhs>`: the name and the span of what it is bound to.
    pub(super) fn assigned(&self, (s, e): (usize, usize)) -> Option<(&'a str, (usize, usize))> {
        let eq = s + self.mask[s..e].find('=')?;
        let n = self.text[s..eq].trim_end();
        (name(n) && !self.mask[eq + 1..e].starts_with('='))
            .then(|| (n, trimmed(&self.mask, (eq + 1, e))))
    }

    // The literal a span is, whole (a quote, a path's characters, the same quote).
    pub(super) fn literal(&self, (s, e): (usize, usize)) -> Option<&'a str> {
        let t = &self.text[s..e];
        (literal_at(t) == Some(t.len())).then(|| &t[1..t.len() - 1])
    }

    // The arguments of a span that is wholly a call of one of `callees`.
    pub(super) fn call(
        &self,
        (s, e): (usize, usize),
        callees: &[&str],
    ) -> Option<Vec<(usize, usize)>> {
        let open = s + self.mask[s..e].find('(')?;
        let callee = self.text[s..open].trim_end();
        (callees.contains(&callee) && closing(&self.mask, open) == Some(e - 1)).then(|| {
            split(&self.mask, (open + 1, e - 1), b",")
                .into_iter()
                .map(|a| trimmed(&self.mask, a))
                .collect()
        })
    }

    // How many times `n` is bound in a span: assigned (`n =`, `n +=`, `n :=`), or named after `def`, `class`, `for`, `as`,
    // `import`, `global` or `nonlocal`. A keyword argument `n=` and a comparison `n != x`, `n <= x` or `n >= x` are counted too,
    // which can only leave a name unplaced.
    pub(super) fn binds(&self, (from, to): (usize, usize), n: &str) -> usize {
        self.mask[from..to]
            .match_indices(n)
            .filter(|&(i, _)| {
                let (before, after) = (&self.mask[..from + i], &self.mask[from + i + n.len()..]);
                if before.ends_with(|c: char| word(c) || c == '.') || after.starts_with(word) {
                    return false;
                }
                let prior = before.trim_end().rsplit(|c: char| !word(c)).next();
                let rest = after.trim_start().trim_start_matches([
                    '+', '-', '*', '/', '%', '&', '|', '^', '@', '<', '>', ':', '!',
                ]);
                matches!(
                    prior,
                    Some("def" | "class" | "for" | "as" | "import" | "global" | "nonlocal")
                ) || (rest.starts_with('=') && !rest.starts_with("=="))
            })
            .count()
    }

    // The functions the program defines once, each with its parameters and its body.
    pub(super) fn defs(&self) -> Vec<Def<'a>> {
        let mut out = Vec::new();
        for (s, e) in self.statements((0, self.text.len())) {
            let Some(rest) = self.mask[s..e].strip_prefix("def") else {
                continue;
            };
            let Some(open) = rest
                .starts_with([' ', '\t'])
                .then(|| rest.find('('))
                .flatten()
                .map(|i| s + 3 + i)
            else {
                continue;
            };
            let n = self.text[s + 3..open].trim();
            let Some(close) = closing(&self.mask, open) else {
                continue;
            };
            let colon = split(&self.mask, (close + 1, e), b":")[0].1;
            if !name(n) || colon == e || self.binds((0, self.text.len()), n) != 1 {
                continue;
            }
            let mut params = Vec::new();
            let mut position = Some(0);
            for a in split(&self.mask, (open + 1, close), b",") {
                let a = trimmed(&self.mask, a);
                let t = &self.text[a.0..a.1];
                if t.starts_with('*') {
                    position = None;
                    continue;
                }
                let p = t.split([':', '=']).next().unwrap_or(t).trim();
                if name(p) {
                    params.push((p, position));
                    position = position.map(|p| p + 1);
                }
            }
            out.push(Def {
                at: s,
                name: n,
                params,
                body: self.body_of(s, colon),
            });
        }
        out
    }

    // A def's body: the rest of its line past the colon if it holds code (its `;`s' statements too), else every line after it indented
    // past the def's own.
    pub(super) fn body_of(&self, s: usize, colon: usize) -> (usize, usize) {
        let eol = split(&self.mask, (colon + 1, self.text.len()), b"\n")[0].1;
        if !self.mask[colon + 1..eol].trim().is_empty() {
            return (colon + 1, eol);
        }
        let indent = s - self.mask[..s].rfind('\n').map_or(0, |i| i + 1);
        let mut end = eol;
        for (ls, le) in split(&self.mask, (eol, self.text.len()), b"\n")
            .into_iter()
            .skip(1)
        {
            let line = &self.mask[ls..le];
            if !line.trim().is_empty() && line.len() - line.trim_start().len() <= indent {
                break;
            }
            end = le;
        }
        (eol, end)
    }

    // Each place `def` writes its parameter `param`, one for each write in its body that `place` can read.
    pub(super) fn places(&self, def: &Def, param: &str) -> Vec<Place> {
        let writes = self.writes(def.body).into_iter();
        writes
            .filter_map(|path| self.place(def, param, path))
            .collect()
    }

    // How `def` builds `path`, a path its body names, from its parameter `param`: the parameter joined onto a root or a literal, the
    // parameter as given (`bare`: `def edit(p): open(p, 'w')`), or a name the body binds once to either. Where the body rebinds the
    // parameter, only through a name bound once to such a join, the parameter's own name among them.
    pub(super) fn place(&self, def: &Def, param: &str, path: (usize, usize)) -> Option<Place> {
        let rebound = self.binds(def.body, param) > 0;
        // a name in parentheses is the name: `(n).write_text(s)`
        let (s, e) = self.unparenthesized(path);
        let t = &self.text[s..e];
        let built = |span| {
            let given = || self.bare(span, param).filter(|_| !rebound);
            self.join(span, Some(param), &def.params).or_else(given)
        };
        if name(t) && (t != param || rebound) {
            let bound = self.statements(def.body).into_iter();
            let mut bound = bound.filter_map(|st| self.assigned(st));
            let (_, rhs) = bound.find(|(n, _)| *n == t)?;
            return built(rhs).filter(|_| self.binds(def.body, t) == 1);
        }
        built(path).filter(|_| !rebound)
    }

    // A span trimmed, each pair of parentheses around the whole of it dropped: `( (n) )` is `n`.
    pub(super) fn unparenthesized(&self, span: (usize, usize)) -> (usize, usize) {
        let (s, e) = trimmed(&self.mask, span);
        if self.mask[s..e].starts_with('(') && closing(&self.mask, s) == Some(e - 1) {
            return self.unparenthesized((s + 1, e - 1));
        }
        (s, e)
    }

    // The parameter as given, the whole span - `P`, `(P)`, `Path(P)` or `pathlib.Path(P)`: the path written is the call's literal
    // itself, read where the program stands.
    pub(super) fn bare(&self, span: (usize, usize), param: &str) -> Option<Place> {
        let (s, e) = trimmed(&self.mask, span);
        if &self.text[s..e] == param {
            return Some(Place {
                slash: false,
                parts: vec![Part::Param],
            });
        }
        if self.mask[s..e].starts_with('(') && closing(&self.mask, s) == Some(e - 1) {
            return self.bare((s + 1, e - 1), param);
        }
        match self.call((s, e), &["Path", "pathlib.Path"])?[..] {
            [one] => self.bare(one, param),
            _ => None,
        }
    }

    // Each write whose path joins roots and literals alone, no parameter (`open(root+'x.rs', 'w')`): where its path starts, and
    // the path. The plain reading of a literal drops such a one as a tail on a base it cannot see (`joined_on`), so it is only
    // here that `placed` gets a name for it. A name the program binds once to such a join, and that no parameter has, stands for
    // the join (`p = root + 'x.rs'; open(p, 'w')`).
    pub(super) fn constants(&self, shadow: &[(&str, Option<usize>)]) -> Vec<(usize, String)> {
        let all = (0, self.text.len());
        let mut names: Vec<(&str, Place)> = Vec::new();
        for st in self.statements(all) {
            if let Some((n, rhs)) = self.assigned(st) {
                // the join first: the count of its bindings scans the whole program
                let free =
                    |_: &Place| self.binds(all, n) == 1 && !shadow.iter().any(|(p, _)| *p == n);
                names.extend(self.join(rhs, None, shadow).filter(free).map(|p| (n, p)));
            }
        }
        let mut out = Vec::new();
        for path in self.writes(all) {
            // a name in parentheses is the name: `(p).write_text(s)`
            let (s, e) = self.unparenthesized(path);
            let t = &self.text[s..e];
            let place = if name(t) {
                names.iter().find(|(m, _)| *m == t).map(|(_, p)| p.clone())
            } else {
                self.join(path, None, shadow)
            };
            out.extend(place.map(|p| (path.0, p.with(""))));
        }
        out
    }

    // The span of each path a write in `span` writes: `open(X, <w, a or x>)`, `X.write_text(`, `X.write_bytes(`.
    pub(super) fn writes(&self, span: (usize, usize)) -> Vec<(usize, usize)> {
        let m = &self.mask[span.0..span.1];
        let mut out = Vec::new();
        for (i, _) in m.match_indices("open(") {
            let at = span.0 + i;
            if self.mask[..at].ends_with(|c: char| word(c) || c == '.') {
                continue;
            }
            let Some(close) = closing(&self.mask, at + 4) else {
                continue;
            };
            let args: Vec<_> = split(&self.mask, (at + 5, close), b",")
                .into_iter()
                .map(|a| trimmed(&self.mask, a))
                .collect();
            let mode = args.iter().skip(1).find_map(|&(s, e)| {
                let t = &self.text[s..e];
                let t = t
                    .strip_prefix("mode")
                    .map_or(Some(t), |r| r.trim_start().strip_prefix('='));
                t.and_then(|t| literal_at(t.trim()).map(|_| t.trim()))
            });
            if mode.is_some_and(|t| t.contains(['w', 'a', 'x'])) {
                out.push(args[0]);
            }
        }
        for (i, _) in m
            .match_indices(".write_text(")
            .chain(m.match_indices(".write_bytes("))
        {
            out.extend(self.receiver(span.0 + i));
        }
        out
    }

    // What a method is called on, ending at `dot`: a name, a parenthesized expression, or a call of `Path`. None for any other
    // call and for a dotted name.
    pub(super) fn receiver(&self, dot: usize) -> Option<(usize, usize)> {
        let end = self.mask[..dot].trim_end().len();
        if self.mask[..end].ends_with(')') {
            let mut depth = 0;
            let (open, _) = self.mask[..end].char_indices().rev().find(|&(_, c)| {
                depth += match c {
                    ')' | ']' | '}' => 1,
                    '(' | '[' | '{' => -1,
                    _ => 0,
                };
                depth == 0
            })?;
            // the dotted name standing right before the parenthesis; where there is none, this is a parenthesized expression
            let start = self.mask[..open]
                .trim_end_matches(|c: char| word(c) || c == '.')
                .len();
            return match &self.text[start..open] {
                "" | "Path" | "pathlib.Path" => Some((start, end)),
                _ => None,
            };
        }
        let start = self.mask[..end].trim_end_matches(word).len();
        (start < end && !self.mask[..start].ends_with('.')).then_some((start, end))
    }

    // The place a span builds from `param` (none: from no parameter): a join of two operands or more, one of them the parameter
    // where there is one, each other a root or a literal. `shadow` holds the parameters, whose names are no root's here.
    pub(super) fn join(
        &self,
        span: (usize, usize),
        param: Option<&str>,
        shadow: &[(&str, Option<usize>)],
    ) -> Option<Place> {
        let (s, e) = trimmed(&self.mask, span);
        let m = &self.mask[s..e];
        if m.starts_with('(') && closing(&self.mask, s) == Some(e - 1) {
            return self.join((s + 1, e - 1), param, shadow);
        }
        let (slash, operands) = if let Some(args) = self.call((s, e), &["Path", "pathlib.Path"]) {
            if let [one] = args[..] {
                return self.join(one, param, shadow);
            }
            (true, args)
        } else if let Some(args) = self.call((s, e), &["os.path.join", "path.join", "join"]) {
            (true, args)
        } else if let Some(parts) = self.fstring((s, e), param, shadow) {
            return Some(parts);
        } else {
            let plus = split(&self.mask, (s, e), b"+");
            let slash = split(&self.mask, (s, e), b"/");
            match (plus.len(), slash.len()) {
                (1, n) if n > 1 && !m.contains("//") => (true, slash),
                (n, 1) if n > 1 => (false, plus),
                _ => return None,
            }
        };
        let parts = operands
            .into_iter()
            .map(|o| self.operand(o, param, shadow))
            .collect::<Option<Vec<_>>>()?;
        Self::valid(Place { slash, parts }, param.is_some())
    }

    // A place of two parts or more, one of them the parameter where there is one (`param`), else none.
    pub(super) fn valid(place: Place, param: bool) -> Option<Place> {
        let params = place
            .parts
            .iter()
            .filter(|p| matches!(p, Part::Param))
            .count();
        (params == usize::from(param) && place.parts.len() > 1).then_some(place)
    }

    // One operand of a join: the parameter, a root (no parameter in `shadow` of its name), a literal, or `Path(` one of them `)`.
    pub(super) fn operand(
        &self,
        span: (usize, usize),
        param: Option<&str>,
        shadow: &[(&str, Option<usize>)],
    ) -> Option<Part> {
        let (s, e) = trimmed(&self.mask, span);
        let t = &self.text[s..e];
        if param == Some(t) {
            return Some(Part::Param);
        }
        if let Some(v) = self.root(t, shadow) {
            return Some(Part::Text(v.to_owned()));
        }
        if let Some(lit) = self.literal((s, e)) {
            return Some(Part::Text(lit.to_owned()));
        }
        match self.call((s, e), &["Path", "pathlib.Path"])?[..] {
            [one] => self.operand(one, param, shadow),
            _ => None,
        }
    }

    // The literal a root name is bound to, where no parameter in `shadow` has that name.
    pub(super) fn root(&self, n: &str, shadow: &[(&str, Option<usize>)]) -> Option<&'a str> {
        let shadowed = shadow.iter().any(|(p, _)| *p == n);
        self.roots
            .iter()
            .find(|(r, _)| *r == n && !shadowed)
            .map(|(_, v)| *v)
    }

    // The path a span spells by itself: a literal, a root, or a `Path` of one.
    pub(super) fn spelled(
        &self,
        span: (usize, usize),
        shadow: &[(&str, Option<usize>)],
    ) -> Option<String> {
        self.operand(span, None, shadow).map(|part| {
            Place {
                slash: false,
                parts: vec![part],
            }
            .with("")
        })
    }

    // The place an f-string builds, where the span is wholly one and each placeholder is a bare name, the parameter or a root:
    // its pieces concatenated.
    pub(super) fn fstring(
        &self,
        (s, e): (usize, usize),
        param: Option<&str>,
        shadow: &[(&str, Option<usize>)],
    ) -> Option<Place> {
        let t = &self.text[s..e];
        let quote = t
            .strip_prefix(['f', 'F'])?
            .chars()
            .next()
            .filter(|q| matches!(q, '\'' | '"'))?;
        let inner = t[2..].strip_suffix(quote)?;
        if self.mask[s + 2..e - 1].contains(['\'', '"']) {
            return None;
        }
        let mut parts = Vec::new();
        let mut rest = inner;
        while let Some(open) = rest.find('{') {
            let close = open + rest[open..].find('}')?;
            let (text, n) = (&rest[..open], &rest[open + 1..close]);
            if text.contains('}') {
                return None;
            }
            if !text.is_empty() {
                parts.push(Part::Text(text.to_owned()));
            }
            parts.push(if param == Some(n) {
                Part::Param
            } else {
                Part::Text(self.root(n, shadow)?.to_owned())
            });
            rest = &rest[close + 1..];
        }
        if rest.contains('}') {
            return None;
        }
        if !rest.is_empty() {
            parts.push(Part::Text(rest.to_owned()));
        }
        Self::valid(
            Place {
                slash: false,
                parts,
            },
            param.is_some(),
        )
    }

    // Each call of the function `f` that hands its parameter `param` (at `pos`, or by keyword) a literal: the literal's start and the
    // path `place` builds from it.
    pub(super) fn calls(
        &self,
        f: &str,
        param: &str,
        pos: Option<usize>,
        place: &Place,
    ) -> Vec<(usize, String)> {
        let handed = self.handed(f, param, pos).into_iter().flatten();
        handed
            .filter_map(|v| Some((v.0 + 1, place.with(self.literal(v)?))))
            .collect()
    }

    // What each use of the function `f` but its `def` hands its parameter `param` (at `pos`, or by keyword): the argument's span, or
    // None where the use is no call (`map(f, x)`) or a call that does not spell the argument (`f(*x)`, one left to its default).
    pub(super) fn handed(
        &self,
        f: &str,
        param: &str,
        pos: Option<usize>,
    ) -> Vec<Option<(usize, usize)>> {
        let mut out = Vec::new();
        for (i, _) in self.mask.match_indices(f) {
            let before = &self.mask[..i];
            let after = self.mask[i + f.len()..].trim_start();
            if before.ends_with(|c: char| word(c) || c == '.')
                || self.mask[i + f.len()..].starts_with(word)
                || before.trim_end().ends_with("def")
            {
                continue;
            }
            let open = self.mask.len() - after.len();
            let close = closing(&self.mask, open).filter(|_| after.starts_with('('));
            let Some(close) = close else {
                out.push(None);
                continue;
            };
            let (mut at, mut given) = (Some(0), None);
            for a in split(&self.mask, (open + 1, close), b",") {
                let (s, e) = trimmed(&self.mask, a);
                let value = match self.assigned((s, e)) {
                    Some((kw, v)) => (kw == param).then_some(v),
                    None if self.text[s..e].starts_with('*') => {
                        at = None;
                        None
                    }
                    None => {
                        let here = at.is_some() && at == pos;
                        at = at.map(|n| n + 1);
                        here.then_some((s, e))
                    }
                };
                given = given.or(value);
            }
            out.push(given);
        }
        out
    }
}
