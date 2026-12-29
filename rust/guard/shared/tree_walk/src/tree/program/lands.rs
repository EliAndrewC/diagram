// Whether every write a program makes lands at a path the program spells, none of them a file the caller asks about. A reader that
// counts each literal naming such a file as one the program could write then has nothing to count: the other literals are data. A
// program that writes a decision's `ident.json` holding `{"tests": "rust/guard/.../make_only_hooks.rs"}` writes no guard file.
//
// It says yes only where nothing is left to guess. Each write's path is a literal, a join of literals and roots, a name bound to
// such alone, or an f-string whose file name is spelled (`f'docs/process/{i}/ident.json'`). A path that a function of the program's own builds
// from its parameter (`def ed(p, a, b): open(p, 'w')`) lands where each call's argument puts it, and each must be such a path. The
// program with those writes taken out must then be one that `py_c` judges to read only, so a writer not followed here (a copy, a
// subprocess, an `open` whose mode is computed) leaves every literal counted as before.
// PROCESS: GUARD_EDIT_STATES_REASON.shell_route

use std::path::Path;

use super::parse::{closing, name, split, top_level, trimmed, word, Def, Program};
use super::{literals, resolve};
use crate::tree::py_c;

// PROCESS: NONE
// The longest mode an `open` takes (`rb+`): CONVENTION, Python's. A longer literal is no mode, so its text is not read.
const MODE: usize = 3;

// Where a write lands: a path the program spells whole, or one with parts it computes, as the texts around them in order.
enum Landing {
    Path(String),
    Holes(Vec<String>),
}

// Whether each write of `body` (the program's code alone), run in `dir`, lands at a path it spells that `wanted` does not take.
pub(super) fn elsewhere(body: &str, dir: Option<&str>, wanted: &dyn Fn(&str) -> bool) -> bool {
    let p = Program::new(body);
    // a program that moves its own directory writes a relative path where this cannot follow
    if p.mask.contains("chdir") {
        return false;
    }
    // a function whose parameters cannot be read (defined twice, `async`) or that a decorator wraps hides what a name in it is
    let defs = p.defs();
    if p.mask.split(|c| !word(c)).filter(|w| *w == "def").count() != defs.len()
        || p.mask
            .lines()
            .any(|line| line.trim_start().starts_with('@'))
    {
        return false;
    }
    // a lambda's parameter hides a name, which matters only where its statement writes or calls a function of the program's
    let hides = |&(s, e): &(usize, usize)| {
        let said = &p.mask[s..e];
        said.find("lambda").is_some_and(|at| {
            let rest = &said[at..];
            let called = |d: &Def| rest.split(|c| !word(c)).any(|w| w == d.name);
            rest.contains("open(") || rest.contains(".write") || defs.iter().any(called)
        })
    };
    if p.statements((0, body.len())).iter().any(hides) {
        return false;
    }
    let writes = p.writes((0, body.len()));
    let at = |path: &str| resolve(path, dir.unwrap_or("/"));
    // the files asked about that the program spells whole: a write under one that is a directory is a write there
    let (asked, others): (Vec<_>, Vec<_>) = literals(body)
        .map(|(_, lit)| lit)
        .partition(|lit| wanted(&at(lit)));
    let under = |path: &str| asked.iter().any(|lit| Path::new(path).starts_with(at(lit)));
    let taken = |path: &str| path.contains('$') || wanted(&at(path)) || under(&at(path));
    let free = |landing: Landing| match landing {
        Landing::Path(path) => !taken(&path),
        // a computed part can be any of the program's other literals (`for i in ['a', 'b']`), so each is tried in its place
        Landing::Holes(pieces) => !others
            .iter()
            .chain(&["_"])
            .any(|lit| taken(&pieces.join(lit))),
    };
    let spelled = |&at: &(usize, usize)| {
        landings(&p, &defs, at, &[]).is_some_and(|lands| lands.into_iter().all(free))
    };
    !writes.is_empty()
        && writes.iter().all(spelled)
        && without_writes(&p, &writes).is_some_and(|rest| py_c::only_reads(&rest, dir))
}

// Every place the path a span names can land: the one it spells or, where the function it stands in builds it from a parameter, the
// one each call's argument makes. `within` holds the functions already followed, so one that calls itself is not followed again.
fn landings(
    p: &Program,
    defs: &[Def],
    span: (usize, usize),
    within: &[&str],
) -> Option<Vec<Landing>> {
    if let Some(spelled) = landing(p, defs, span, true) {
        return Some(spelled);
    }
    let def = around(defs, span).min_by_key(|d| d.body.1 - d.body.0)?;
    // a method, or a function inside another, is called in ways this does not read
    if !top_level(&p.mask, def.at) || within.contains(&def.name) {
        return None;
    }
    let mut params = def.params.iter();
    let (param, pos, place) =
        params.find_map(|&(param, pos)| Some((param, pos, p.place(def, param, span)?)))?;
    let (s, e) = p.unparenthesized(span);
    if [param, &p.text[s..e]]
        .iter()
        .any(|n| unpacked(p, def.body, n))
    {
        return None;
    }
    let handed = p.handed(def.name, param, pos);
    // a parameter bound again may still be as given where the write is made
    let rebound = p.binds(def.body, param) > 0;
    let within = [within, &[def.name]].concat();
    let mut out = Vec::new();
    for arg in &handed {
        for given in landings(p, defs, (*arg)?, &within)? {
            out.push(match &given {
                Landing::Path(path) => Landing::Path(place.with(path)),
                // the holes marked by a byte no path holds, so that the place is built around them
                Landing::Holes(pieces) => {
                    let whole = place.with(&pieces.join("\0"));
                    Landing::Holes(whole.split('\0').map(str::to_owned).collect())
                }
            });
            out.extend(rebound.then_some(given));
        }
    }
    (!out.is_empty()).then_some(out)
}

// The functions whose body a span stands in.
fn around<'d, 'a>(
    defs: &'d [Def<'a>],
    (s, e): (usize, usize),
) -> impl Iterator<Item = &'d Def<'a>> {
    defs.iter().filter(move |d| d.body.0 <= s && e <= d.body.1)
}

// Where the path a span spells lands; a name is followed to each thing it is bound to where `follow`, every one of them read.
fn landing(p: &Program, defs: &[Def], span: (usize, usize), follow: bool) -> Option<Vec<Landing>> {
    // a parameter hides a name only inside its function
    let shadow: Vec<_> = around(defs, span)
        .flat_map(|d| d.params.iter().copied())
        .collect();
    let all = (0, p.text.len());
    let (s, e) = p.unparenthesized(span);
    let t = &p.text[s..e];
    let named = t.chars().all(word);
    if named && (unpacked(p, all, t) || shadow.iter().any(|(n, _)| *n == t)) {
        return None;
    }
    if let Some(place) = p.join((s, e), None, &shadow) {
        return Some(vec![Landing::Path(place.with(""))]);
    }
    if let Some(path) = p.spelled((s, e), &shadow) {
        return Some(vec![Landing::Path(path)]);
    }
    if let Some(path) = under_tmp(p, defs, (s, e)) {
        return Some(vec![Landing::Path(path)]);
    }
    if named && follow {
        let bound = p.statements(all).into_iter();
        let bound = bound.filter_map(|st| p.assigned(st).filter(|(n, _)| *n == t));
        let read: Vec<_> = bound
            .map(|(_, rhs)| landing(p, defs, rhs, false))
            .collect::<Option<_>>()?;
        // a binding that is no statement of its own (`for`, `as`, `+=`) is counted and not read
        let whole = !read.is_empty() && p.binds(all, t) == read.len();
        return whole.then(|| read.into_iter().flatten().collect());
    }
    holes(t).map(|one| vec![one])
}

// A `+` concatenation whose first operand is a path under `/tmp/`, spelled or a name bound once to one, and each other a name or
// a literal: what the program computes lands under it (`d + "/" + n`). A literal holding `..` could climb out, so none may stand.
fn under_tmp(p: &Program, defs: &[Def], span: (usize, usize)) -> Option<String> {
    let parts = split(&p.mask, span, b"+");
    let (&head, rest) = parts.split_first()?;
    // a function's parameter is placed by what each call hands it, above, so none may stand among the parts
    let param = |n: &str| defs.iter().any(|d| d.params.iter().any(|(q, _)| *q == n));
    let plain = |&part: &(usize, usize)| {
        let (s, e) = trimmed(&p.mask, part);
        p.literal((s, e)).is_some() || name(&p.text[s..e]) && !param(&p.text[s..e])
    };
    if rest.is_empty() || !rest.iter().all(plain) || literals(p.text).any(|(_, l)| l.contains(".."))
    {
        return None;
    }
    let (s, e) = trimmed(&p.mask, head);
    let (mut s, mut e) = (s, e);
    let n = &p.text[s..e];
    if name(n) {
        let all = (0, p.text.len());
        if param(n) || p.binds(all, n) != 1 {
            return None;
        }
        let bound = |st| p.assigned(st).filter(|(m, _)| *m == n);
        let (_, rhs) = p.statements(all).into_iter().find_map(bound)?;
        (s, e) = trimmed(&p.mask, rhs);
    }
    // one string alone, plain or an f-string, whose text before any placeholder is under `/tmp/`
    let t = p.text[s..e].trim_start_matches(['f', 'F']);
    let quote = t.chars().next().filter(|q| matches!(q, '\'' | '"'))?;
    let text = t[1..]
        .strip_suffix(quote)
        .filter(|text| !text.contains(quote))?;
    let head = text
        .split('{')
        .next()
        .filter(|head| head.starts_with("/tmp/"))?;
    Some(format!("{head}_"))
}

// The pieces of an f-string that starts with a directory and ends with a file's whole name, its placeholders between them.
fn holes(t: &str) -> Option<Landing> {
    let quoted = t.strip_prefix(['f', 'F'])?;
    let whole = |&(at, lit): &(usize, &str)| at == 1 && lit.len() + 2 == quoted.len();
    let (_, mut rest) = literals(quoted).next().filter(whole)?;
    let mut pieces = Vec::new();
    while let Some((text, after)) = rest.split_once('{') {
        pieces.push(text.to_owned());
        rest = after.split_once('}')?.1;
    }
    let fixed = pieces.first().is_some_and(|text| text.contains('/')) && rest.contains('/');
    pieces.push(rest.to_owned());
    (fixed && !pieces.iter().any(|text| text.contains('}'))).then_some(Landing::Holes(pieces))
}

// Whether a name is bound among others in a span, which `Program::binds` does not count: `for i, p in x`, `p, q = x`.
fn unpacked(p: &Program, span: (usize, usize), n: &str) -> bool {
    let mask = &p.mask[span.0..span.1];
    let holds = |text: &str| text.split(|c: char| !word(c)).any(|w| w == n);
    let looped = |(i, _): (usize, &str)| mask[i + 4..].split(" in ").next().is_some_and(holds);
    mask.match_indices("for ").any(looped)
        || p.statements(span).into_iter().any(|st| {
            let sides = split(&p.mask, st, b"=");
            let left = &p.mask[sides[0].0..sides[0].1];
            sides.len() > 1 && left.contains([',', '(', '[']) && holds(left)
        })
}

// The program with each write its landing was read for renamed to a call that writes nothing, every byte in its place, so what is left
// is judged by the reader of writers; None where a method writes to a receiver that cannot be read. A `.write(` goes with the `open`
// that made its file. The strings' text is blanked, so a word in one is no writer;
// beside a subprocess only a path's is, since the command's own words must be read.
fn without_writes(p: &Program, writes: &[(usize, usize)]) -> Option<String> {
    let mut out = p.text.as_bytes().to_vec();
    let mut put = |at: usize, text: &[u8]| out[at..at + text.len()].copy_from_slice(text);
    for (method, renamed) in [
        (".write_text(", ".wrote"),
        (".write_bytes(", ".wrote"),
        (".write(", ".wrote"),
        (".writelines(", ".wrote"),
        ("json.dump(", "json.dumq"),
        // a directory made holds no text
        (".makedirs(", ".makedirq"),
        (".mkdir(", ".mkdiq"),
    ] {
        for (i, _) in p.mask.match_indices(method) {
            if method.starts_with(".write_") {
                p.receiver(i)?;
            }
            put(i, renamed.as_bytes());
        }
    }
    for &(at, _) in writes {
        let before = p.mask[..at].trim_end();
        if before.ends_with("open(") {
            put(before.len() - 5, b"opem");
        }
    }
    // a string's `replace` takes two arguments, a `Path`'s one
    for (i, _) in p.mask.match_indices(".replace(") {
        let args = closing(&p.mask, i + 8).map_or(0, |c| split(&p.mask, (i + 9, c), b",").len());
        if args > 1 && !p.mask[..i].ends_with("os") {
            put(i, b".replaqe");
        }
    }
    let argv = p.mask.contains("subprocess");
    for (at, lit) in literals(p.text) {
        if lit.len() > MODE && !lit.contains('{') && (!argv || lit.contains('/')) {
            put(at, "~".repeat(lit.len()).as_bytes());
        }
    }
    for (s, e) in shown(p).into_iter().rev() {
        out.splice(s..e, *b"'HEAD'");
    }
    String::from_utf8(out).ok()
}

// Each bare name an argv hands `git show` after the subcommand (`['git', 'show', rev]`), in order: a revision, since `show` writes a
// file only through `--output`, and a program with no string opening with `-` builds no option.
fn shown(p: &Program) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    if p.text.contains("'-") || p.text.contains("\"-") {
        return out;
    }
    for (open, _) in p.mask.match_indices('[') {
        let Some(close) = closing(&p.mask, open) else {
            continue;
        };
        let items: Vec<_> = split(&p.mask, (open + 1, close), b",")
            .into_iter()
            .map(|item| trimmed(&p.mask, item))
            .collect();
        let said = |i: usize| items.get(i).and_then(|&item| p.literal(item));
        if said(0) == Some("git") && said(1) == Some("show") {
            out.extend(items.iter().skip(2).filter(|&&(s, e)| name(&p.text[s..e])));
        }
    }
    out
}

#[cfg(test)]
mod tests;
