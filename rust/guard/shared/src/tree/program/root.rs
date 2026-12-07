//! Where a literal joined onto a root lands, by that root's binding (477 T55, the tier review of lane-257's f327 on 477 T51): a
//! temporary directory the program makes is scratch, so make-only (fail-closed) names nothing for a pair or a tail joined onto it -
//! `d = tempfile.mkdtemp()`, `(Path(d) / '.claude' / 'settings.json').write_text(s)` wrote no guard file, yet was read as
//! `<cwd>/.claude/settings.json`. Every other root is counted by name, as before: the home (`Path.home()`), where
//! `~/.claude/settings.json` is a guard file (`guard_files::named`) and 477 T52 keeps `issue_watch.py install` refused; a function's
//! parameter, which may be that home (`issue_watch.py`'s `install(source, home)`); and a root computed from the repository. Plain code
//! on the program's `mask` behind a gate on the tempfile functions' names: it builds no pattern (the module's note on what it builds).

use super::parse::{closing, name, split, trimmed, word, Program};

/// The `tempfile` functions whose directory is scratch: called with no `dir` of their own, the system's temporary directory or one
/// made inside it, which `guard_file_hooks::scratch` reads as scratch.
const MAKERS: [&str; 4] = [
    "tempfile.mkdtemp",
    "mkdtemp",
    "tempfile.gettempdir",
    "gettempdir",
];
/// `TemporaryDirectory` counts only as a `with` item, where `as` binds its path (assigned, it is an object, not a path).
const WITH_MAKERS: [&str; 2] = ["tempfile.TemporaryDirectory", "TemporaryDirectory"];
/// The keyword arguments that leave a temporary directory in the system's: CONVENTION, the documented ones but `dir`.
const KEYWORDS: [&str; 3] = ["suffix", "prefix", "ignore_cleanup_errors"];
/// How many bindings a root is followed through (`t = Path(d)`, `r = t`): CONVENTION, past any shape the tests hold.
const DEPTH: usize = 4;

/// Whether the literal whose opening quote is at `at` in `body` (`without_text`'s copy) is joined onto a temporary directory the
/// program makes: by `/` (past other literals joined so, `Path(d) / 'a' / 'Makefile'`), or as a later argument of `Path(`,
/// `pathlib.Path(` or `os.path.join(` whose first is that directory.
pub(super) fn scratch_rooted(body: &str, at: usize) -> bool {
    if !MAKERS.iter().chain(&WITH_MAKERS).any(|m| body.contains(m)) {
        return false;
    }
    let p = Program::new(body);
    operand(&p, at).is_some_and(|span| scratch(&p, span, DEPTH))
}

/// The root a literal at `at` is joined onto: the operand before its `/`, walked back past literals; or the first argument of the
/// call whose later argument it is. None where an absolute literal is joined - this one, one walked past, or any later argument of
/// the call: pathlib and `os.path.join` drop the root at an absolute part, so the write lands where that literal names (477 T58).
fn operand(p: &Program, mut at: usize) -> Option<(usize, usize)> {
    let absolute = |(s, e)| p.literal((s, e)).is_some_and(|l| l.starts_with('/'));
    loop {
        if p.text[at + 1..].starts_with('/') {
            return None;
        }
        let before = p.mask[..at].trim_end();
        if let Some(rest) = before.strip_suffix('/') {
            let end = rest.trim_end().len();
            let start = start_of(&p.mask, end)?;
            if p.literal((start, end)).is_none() {
                return Some((start, end));
            }
            at = start;
        } else if before.ends_with(',') {
            let open = unclosed(&p.mask, before.len())?;
            let callee = p.text[..open].trim_end();
            let head = callee.rsplit(|c: char| !(word(c) || c == '.')).next()?;
            let args = split(&p.mask, (open + 1, closing(&p.mask, open)?), b",");
            let first = *args.first()?;
            return (matches!(head, "Path" | "pathlib.Path" | "os.path.join")
                && !args[1..].iter().any(|&arg| absolute(trimmed(&p.mask, arg))))
            .then(|| trimmed(&p.mask, first));
        } else {
            return None;
        }
    }
}

/// Where the operand ending at `end` starts: a literal, or a run of names, `.` and bracketed groups.
fn start_of(mask: &str, end: usize) -> Option<usize> {
    let b = mask.as_bytes();
    let last = *b.get(end.checked_sub(1)?)?;
    if matches!(last, b'\'' | b'"') {
        return mask[..end - 1].rfind(last as char);
    }
    let mut i = end;
    while let Some(&c) = i.checked_sub(1).and_then(|j| b.get(j)) {
        if matches!(c, b')' | b']') {
            i = opening(b, i - 1)?;
        } else if c.is_ascii_alphanumeric() || c == b'_' || c == b'.' || c >= 0x80 {
            i -= 1;
        } else {
            break;
        }
    }
    (i < end).then_some(i)
}

/// The index of the bracket opening the one closing at `close`.
fn opening(b: &[u8], close: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, c) in b[..=close].iter().enumerate().rev() {
        match c {
            b')' | b']' | b'}' => depth += 1,
            b'(' | b'[' | b'{' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// The innermost bracket still open at `at`, if it is a `(`.
fn unclosed(mask: &str, at: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, c) in mask.as_bytes()[..at].iter().enumerate().rev() {
        match c {
            b')' | b']' | b'}' => depth += 1,
            b'(' | b'[' | b'{' if depth == 0 => return (*c == b'(').then_some(i),
            b'(' | b'[' | b'{' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// Whether the span is a temporary directory the program makes: a maker's call, `Path(..)` of one, or a name bound once - to one,
/// or as a `with` item's `as` - that is no function's parameter.
fn scratch(p: &Program, span: (usize, usize), depth: usize) -> bool {
    if depth == 0 {
        return false;
    }
    if made(p, span, &MAKERS) {
        return true;
    }
    if let Some(args) = p.call(span, &["Path", "pathlib.Path"]) {
        return args.len() == 1 && scratch(p, args[0], depth - 1);
    }
    let n = &p.text[span.0..span.1];
    if !name(n)
        || p.binds((0, p.text.len()), n) != 1
        || p.defs()
            .iter()
            .any(|d| d.params.iter().any(|(q, _)| *q == n))
    {
        return false;
    }
    p.statements((0, p.text.len())).into_iter().any(|stmt| {
        p.assigned(stmt)
            .is_some_and(|(m, rhs)| m == n && scratch(p, rhs, depth - 1))
            || with_item(p, stmt, n)
    })
}

/// Whether a statement is a `with` one of whose items, `<maker>(..) as name`, binds `name`.
fn with_item(p: &Program, (start, stop): (usize, usize), name: &str) -> bool {
    if !p.mask[start..stop].starts_with("with ") {
        return false;
    }
    let end = p.mask[start..stop]
        .find(':')
        .map_or(stop, |colon| start + colon);
    split(&p.mask, (start + 5, end), b",")
        .into_iter()
        .any(|item| {
            let (from, to) = trimmed(&p.mask, item);
            p.mask[from..to]
                .rsplit_once(" as ")
                .is_some_and(|(call, bound)| {
                    bound.trim() == name
                        && made(p, trimmed(&p.mask, (from, from + call.len())), &WITH_MAKERS)
                })
        })
}

/// Whether the span is wholly a call of one of `makers`, each argument a keyword of `KEYWORDS`.
fn made(p: &Program, span: (usize, usize), makers: &[&str]) -> bool {
    p.call(span, makers).is_some_and(|args| {
        args.iter().filter(|(a, b)| a < b).all(|&(a, b)| {
            p.mask[a..b]
                .split_once('=')
                .is_some_and(|(k, _)| KEYWORDS.contains(&k.trim()))
        })
    })
}
