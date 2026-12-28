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

use super::parse::{closing, split, top_level, word, Def, Program};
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
    // a program that moves its own directory writes a relative path where this cannot follow, and a lambda's parameter hides a name
    if ["chdir", "lambda"].iter().any(|w| p.mask.contains(w)) {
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
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests;
