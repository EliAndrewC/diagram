//! How a literal of a Python program is used - read whole (opened, `Path(..).read_text()`, a `/` join read whole), run (an
//! element of a subprocess argv, a list bound to a name only run) or tested (`'x' in s`, `.endswith((..))`) - each naming no file
//! the program writes (451 T96, T118; split out of `program.rs` by 451 T118, file-scale's 1,000-line bar).

use std::cell::OnceCell;

use super::parse::{mask, name, split, word};
use super::{
    ARGV_BEFORE, OPEN_AFTER, OPEN_BEFORE, PATH_AFTER, PATH_BEFORE, SPEC_BEFORE, VALUE_BEFORE,
};

/// Whether every use of the literal `lit` in `body` is a read: opened to read, read through `Path`, an element of a subprocess's
/// argv (a hook RUN, not written: window#56, #299, #312, each running `scripts/hooks/house-style-hooks.sh` - refused on T33's first
/// replay, measured 2026-11-20), or a value in a dict (a hook payload's `file_path`: window#267). Each use is `'lit'` or `"lit"`,
/// found as two plain searches where a pattern was built for each literal on every call (451 T96): what `(['"])lit\1` finds, as a
/// literal holds no quote and so no use of the one kind overlaps one of the other. A part of a path joined by `/` and read whole
/// (`chain_read`) and an element of an argv list bound to a name only run (`display_run`) are reads too (451 T118), read as plain code
/// on the program's `mask`, made once a program and only when one of them is asked.
pub(super) fn only_read(body: &str, lit: &str, masked: &OnceCell<String>) -> bool {
    let (single, double) = (format!("'{lit}'"), format!("\"{lit}\""));
    body.match_indices(&single)
        .chain(body.match_indices(&double))
        .all(|(start, m)| {
            // the 300 characters before it are context enough, and keep each scan short on a long program
            let from = body[..start]
                .char_indices()
                .rev()
                .nth(299)
                .map_or(0, |(i, _)| i);
            let (before, after) = (&body[from..start], &body[start + m.len()..]);
            (OPEN_BEFORE.is_match(before) && OPEN_AFTER.is_match(after))
                || (PATH_BEFORE.is_match(before) && PATH_AFTER.is_match(after))
                || ARGV_BEFORE.is_match(before)
                || VALUE_BEFORE.is_match(before)
                || SPEC_BEFORE.is_match(before)
                || chain_read(body, masked, (start, start + m.len()))
                || display_run(body, masked, start, false)
                || copy_source(before, after)
                || wrapper_run(body, masked, start)
                || name_read(body, masked, start)
                || loop_read(body, masked, start)
        })
}

/// Whether the text `before` a literal ends with a name's affix keyword, `prefix=` or `suffix=` (tempfile's and its kin's) - a piece
/// of a name the call makes, text and never a path (467 T17: t79's stdin probe, `tempfile.mkdtemp(prefix="run.", dir="/tmp/t79")`,
/// refused by gate-write as a write of `run.` where the shell stands).
fn affix_keyword(before: &str) -> bool {
    let Some(head) = before.trim_end().strip_suffix('=') else {
        return false;
    };
    let head = head.trim_end();
    ["prefix", "suffix"]
        .iter()
        .any(|k| head.strip_suffix(k).is_some_and(|x| !x.ends_with(word)))
}

/// The copies whose first argument is the source, read: shutil's - CONVENTION, Python's own names.
const COPIES: [&str; 6] = [
    "copytree", "copyfile", "copy2", "copy", "copymode", "copystat",
];

/// Whether a literal, `before` and `after` it, is a copy's source: the first argument of one of `COPIES`, another after it
/// (`shutil.copytree("scripts", d)` - 467 T17, as T33's window#68 and #69: the source read whole, refused by gate-write as a write
/// of `scripts` beside the copy's computed destination). The destination is no source, and a copy stays a computed write.
fn copy_source(before: &str, after: &str) -> bool {
    let call = before.trim_end().strip_suffix('(').map(str::trim_end);
    call.is_some_and(|f| {
        COPIES
            .iter()
            .any(|c| f.strip_suffix(c).is_some_and(|x| !x.ends_with(word)))
    }) && after.trim_start().starts_with(',')
}

/// The name a call whose parenthesis stands at `open` calls, read on the mask: a whole name, no `.` before it.
fn callee(mask: &str, open: usize) -> Option<&str> {
    let head = mask[..open].trim_end();
    let start = head.rfind(|c: char| !word(c)).map_or(0, |i| i + 1);
    let n = &head[start..];
    (name(n) && !head[..start].ends_with('.')).then_some(n)
}

/// Each line of the mask binding the name `n` (`n = ..`, not `n == ..`): the text after its `=`.
fn bindings<'m>(mask: &'m str, n: &'m str) -> impl Iterator<Item = &'m str> + 'm {
    mask.lines().filter_map(move |l| {
        let v = l
            .trim_start()
            .strip_prefix(n)?
            .trim_start()
            .strip_prefix('=')?;
        (!v.starts_with('=')).then_some(v)
    })
}

/// Whether the literal quoted at `from` is an argument of a call to a local wrapper of a subprocess - a name bound once to a lambda
/// whose body runs one of `RUNS` and writes nothing (`git = lambda *a: subprocess.run(["git", *a])`, `git("-C", MAIN, "add",
/// ".gitignore")`): its argv, a command RUN as `ARGV_BEFORE`'s (467 T17: t79's stdin probe, refused by gate-write as a write of the
/// `.gitignore` where the shell stands, which the program adds in another tree, and listed by the event log as one). A wrapper by
/// `def`, bound twice, or whose body opens or writes, is not read here and fails closed.
fn wrapper_run(body: &str, masked: &OnceCell<String>, from: usize) -> bool {
    if !body.contains("lambda") {
        return false;
    }
    let mask = masked.get_or_init(|| mask(body));
    let Some(n) = open_at(mask, from)
        .filter(|&o| mask.as_bytes()[o] == b'(')
        .and_then(|o| callee(mask, o))
    else {
        return false;
    };
    let mut bound = bindings(mask, n);
    let (Some(v), None) = (bound.next(), bound.next()) else {
        return false;
    };
    let run = v
        .trim_start()
        .strip_prefix("lambda")
        .filter(|r| !r.starts_with(word))
        .and_then(|r| r.split_once(':'))
        .map_or("", |(_, run)| run);
    let runs = RUNS.iter().any(|r| {
        run.match_indices(&format!("{r}("))
            .any(|(i, _)| !run[..i].ends_with(word))
    });
    runs && !run.contains("open(") && !run.contains(".write")
}

/// Whether the literal quoted at `from` is bound alone to a name (`FX = 'tests/hooks/fixtures'`, nothing else on its line) whose
/// every other use is a read: the name, or an f-string holding it as a placeholder, opened to read or read through `Path`
/// (`open(f"{FX}/x.json")`) - 467 T17: t79's stdin probe, a directory refused by gate-write beside the program's computed writes
/// (`open(f"{MAIN}/.gitignore", "w")`), which a directory only read cannot hold. A name bound twice, written, joined or handed on is
/// not read here and fails closed.
fn name_read(body: &str, masked: &OnceCell<String>, from: usize) -> bool {
    let line_at = body[..from].rfind('\n').map_or(0, |i| i + 1);
    let Some((lhs, rhs)) = body[line_at..from].split_once('=') else {
        return false;
    };
    let n = lhs.trim();
    if !name(n) || !rhs.trim().is_empty() || rhs.starts_with('=') {
        return false;
    }
    let mask = masked.get_or_init(|| mask(body));
    // nothing after the literal's close on its line; a literal the mask never closes fails closed
    let alone = mask[from + 1..].find(['\'', '"']).is_some_and(|i| {
        mask[from + 2 + i..]
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .is_empty()
    });
    if !alone {
        return false;
    }
    let bind = line_at + lhs.len() - lhs.trim_start().len();
    // at least one use read: a name never used again fails closed, as a bound literal did (`q = 'b.rs'`)
    let used = std::cell::Cell::new(false);
    let read = |span| {
        used.set(true);
        read_whole(body, span)
    };
    let all = uses(mask, n).all(|at| at == bind || read((at, at + n.len())))
        && body.match_indices(n).all(|(i, _)| {
            if mask.as_bytes()[i] != b'~' {
                return true;
            }
            let open = mask[..i].rfind(|c: char| c != '~').unwrap_or(0);
            // the name's text in a string is text, but not in an f-string's placeholder: a `{` with no `}` after it before the name
            let inside = &body[open + 1..i];
            if inside.rfind('{').is_none_or(|o| inside[o..].contains('}')) {
                return true;
            }
            let close = mask[i..]
                .find(|c: char| c != '~')
                .map_or(mask.len(), |j| i + j);
            let prefix =
                mask[..open].len() - mask[..open].trim_end_matches(['f', 'F', 'r', 'R']).len();
            read((open - prefix, (close + 1).min(body.len())))
        });
    all && used.get()
}

/// Whether the span `(s, e)` of `body` - a name, or the string holding it - is read whole: opened to read or read through `Path`.
fn read_whole(body: &str, (s, e): (usize, usize)) -> bool {
    let back = body[..s]
        .char_indices()
        .rev()
        .nth(299)
        .map_or(0, |(i, _)| i);
    let (before, after) = (&body[back..s], &body[e..]);
    (OPEN_BEFORE.is_match(before) && OPEN_AFTER.is_match(after))
        || (PATH_BEFORE.is_match(before) && PATH_AFTER.is_match(after))
}

/// Whether the literal quoted at `from` is an element of the list or tuple a `for` iterates (`for path in ['x.jsonl', ...]:`, or a
/// comprehension's), its variable bound nowhere else and every other use of it read whole (`read_whole`): 470 T23, 470 T06's replay
/// (agent a40c2e70, 2026-12-01), `for path in ["/home/agent/.claude/projects/x.jsonl"]: open(path)` beside `json.dump(out,
/// open("t.json","w"))`, refused by builder-confine as a write of the transcript. The variable written, rebound, handed on, never
/// used or in an f-string's placeholder, or the display wrapped in a call, is not read here and fails closed.
fn loop_read(body: &str, masked: &OnceCell<String>, from: usize) -> bool {
    if !body.contains("for") {
        return false;
    }
    let mask = masked.get_or_init(|| mask(body));
    let Some((v, bind)) = open_at(mask, from)
        .filter(|&o| matches!(mask.as_bytes()[o], b'(' | b'['))
        .and_then(|o| for_head(mask, o))
    else {
        return false;
    };
    let mut used = false;
    uses(mask, v).all(|at| {
        at == bind || {
            used = true;
            read_whole(body, (at, at + v.len()))
        }
    }) && used
        && !placeholder(body, mask, v)
}

/// The innermost bracket open at `at` on its line, read on the mask: where it stands.
fn open_at(mask: &str, at: usize) -> Option<usize> {
    let mut depth = 0_usize;
    for (i, c) in mask.as_bytes()[..at].iter().enumerate().rev() {
        match c {
            b'\n' => return None,
            b')' | b']' | b'}' => depth += 1,
            b'(' | b'[' | b'{' if depth == 0 => return Some(i),
            b'(' | b'[' | b'{' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// The bracket closing the one at `open`, on its line, read on the mask.
fn close_at(mask: &str, open: usize) -> Option<usize> {
    let mut depth = 0_usize;
    for (i, c) in mask.bytes().enumerate().skip(open) {
        match c {
            b'\n' => return None,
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

/// Whether the literal quoted at `(from, to)` (its quotes too) is a part of a path joined by `/` and read whole: the join alone in
/// its own parenthesis or `Path(`'s, on one line, closed by `.read_text(` or `.read_bytes(` - `(root / 'scripts' /
/// 'house-style-hooks.sh').read_text()` (451 T118: window#305, #306 and #309 read the house-style hook so, refused by make-only and
/// gate-write as its write). A join bound to a name, opened, written, or in a tuple is not read here, and fails closed as before.
pub(super) fn chain_read(
    body: &str,
    masked: &OnceCell<String>,
    (from, to): (usize, usize),
) -> bool {
    // the gate: a `/` beside the literal
    if !(body[..from].trim_end().ends_with('/') || body[to..].trim_start().starts_with('/')) {
        return false;
    }
    let mask = masked.get_or_init(|| mask(body));
    let Some(open) = open_at(mask, from).filter(|&o| mask.as_bytes()[o] == b'(') else {
        return false;
    };
    let Some(close) = close_at(mask, open) else {
        return false;
    };
    let callee = mask[..open].trim_end();
    let grouped = !callee.ends_with(|c: char| word(c) || c == '.');
    let path = callee
        .strip_suffix("Path")
        .is_some_and(|n| !n.ends_with(word));
    let read = body[close + 1..]
        .trim_start()
        .strip_prefix('.')
        .is_some_and(|r| r.starts_with("read_text(") || r.starts_with("read_bytes("));
    let inner = (open + 1, close);
    (grouped || path)
        && read
        && split(mask, inner, b",").len() == 1
        && split(mask, inner, b"/").len() > 1
}

/// The functions whose first argument is a subprocess's argv: `ARGV_BEFORE`'s.
const RUNS: [&str; 5] = ["run", "call", "check_call", "check_output", "Popen"];

/// Each place the name `n` stands in the mask as a whole name: no name character, or a `.`, before it; no name character after.
fn uses<'m>(mask: &'m str, n: &'m str) -> impl Iterator<Item = usize> + 'm {
    mask.match_indices(n).map(|(i, _)| i).filter(move |&i| {
        !mask[..i].ends_with(|c: char| word(c) || c == '.')
            && !mask[i + n.len()..].starts_with(word)
    })
}

/// Whether the name `n` at `at` is a subprocess's whole argv: the first argument of one of `RUNS` (`subprocess.run(old, ...)`).
fn run_arg(mask: &str, at: usize, n: &str) -> bool {
    let run = mask[..at].trim_end().strip_suffix('(').is_some_and(|f| {
        RUNS.iter()
            .any(|r| f.strip_suffix(r).is_some_and(|x| !x.ends_with(word)))
    });
    run && mask[at + n.len()..].trim_start().starts_with([',', ')'])
}

/// Whether `x` ends with a `for`'s targets (`for a`, `for a, b`), so an `in` after it iterates and tests nothing.
fn for_targets(x: &str) -> bool {
    let mut y = x.trim_end();
    loop {
        let z = y.trim_end_matches(word);
        if z.len() == y.len() {
            return false;
        }
        let z = z.trim_end();
        match z.strip_suffix(',') {
            Some(w) => y = w,
            None => return z.strip_suffix("for").is_some_and(|p| !p.ends_with(word)),
        }
    }
}

/// Whether `before` ends with a membership test's `in` (`w in`, `w not in`), not a `for`'s (`for w in`).
fn tests_in(before: &str) -> bool {
    before
        .trim_end()
        .strip_suffix("in")
        .filter(|x| x.ends_with(char::is_whitespace))
        .is_some_and(|x| !for_targets(x))
}

/// The variable of the `for` iterating a tuple or list on one line, its elements names alone, that holds the name `n` at `at`, and
/// where the variable stands: `g` of `for g in (old, new)`.
fn for_var<'m>(mask: &'m str, at: usize, n: &str) -> Option<(&'m str, usize)> {
    let open = open_at(mask, at).filter(|&o| matches!(mask.as_bytes()[o], b'(' | b'['))?;
    let close = close_at(mask, open)?;
    let names = &mask[open + 1..close];
    if !names.contains(n)
        || !names
            .chars()
            .all(|c| word(c) || c == ',' || c.is_whitespace())
    {
        return None;
    }
    for_head(mask, open)
}

/// The variable of the `for` whose `in` stands just before the bracket at `open` (`g` of `for g in (`), and where it stands.
fn for_head(mask: &str, open: usize) -> Option<(&str, usize)> {
    let head = mask[..open]
        .trim_end()
        .strip_suffix("in")
        .filter(|h| h.ends_with(char::is_whitespace))?
        .trim_end();
    let start = head.rfind(|c: char| !word(c)).map_or(0, |i| i + 1);
    let v = &head[start..];
    let keyword = head[..start]
        .trim_end()
        .strip_suffix("for")
        .is_some_and(|p| !p.ends_with(word));
    (name(v) && keyword).then_some((v, start))
}

/// Whether the name `n` stands in a string's `{` with no `}` after it before the name: an f-string's placeholder, code the mask blanks.
fn placeholder(body: &str, mask: &str, n: &str) -> bool {
    body.match_indices(n).any(|(i, _)| {
        mask.as_bytes()[i] == b'~' && {
            let quote = mask[..i].rfind(|c: char| c != '~').unwrap_or(0);
            let inside = &body[quote + 1..i];
            inside
                .rfind('{')
                .is_some_and(|o| !inside[o..].contains('}'))
        }
    })
}

/// Whether every use of the name `n`, bound at `bind`, is a subprocess's argv - `run_arg`, or an element of what a `for` iterates
/// whose variable is only so used (`for g in (old, new)` and `run(g, ...)`, one level) - or, with `tests`, what `in` tests (`w in
/// AB`); a program that never uses it again uses it for nothing. Its text in a string is text, but not in an f-string's placeholder.
/// A name bound again, or used any other way - an element taken, the list grown, handed on - is not.
fn only_run(body: &str, mask: &str, (n, bind): (&str, usize), tests: bool, deep: bool) -> bool {
    uses(mask, n).all(|at| {
        at == bind
            || run_arg(mask, at, n)
            || (tests && tests_in(&mask[..at]))
            || (!deep
                && for_var(mask, at, n).is_some_and(|var| only_run(body, mask, var, false, true)))
    }) && !placeholder(body, mask, n)
}

/// The name a display holding the literal quoted at `from` is bound to - `NAME = [`, `(` or `{` on its line, the literal among the
/// display's elements on that line with no bracket, `:` or `=` between - and where the name stands.
fn display_name(mask: &str, from: usize) -> Option<(&str, usize)> {
    let line = mask[..from].rfind('\n').map_or(0, |i| i + 1);
    let (lhs, rhs) = mask[line..from].split_once('=')?;
    let inner = rhs.trim_start().strip_prefix(['[', '(', '{'])?;
    let n = lhs.trim();
    (name(n) && !rhs.starts_with('=') && !inner.contains(['[', ']', '(', ')', '{', '}', ':', '=']))
        .then(|| (n, line + lhs.len() - lhs.trim_start().len()))
}

/// Whether the literal quoted at `from` is an element of a display bound to a name only run as a subprocess's argv or, with `tests`,
/// only tested (`only_run`): `old = ['<clone>/scripts/hooks/l7r-guard.sh', '--only', ...]` then `subprocess.run(old, ...)` (451 T118:
/// t67's `corpus.py` and `replay-log.py`, 12 rows of T93's corpus on T51's script route, refused by make-only and gate-write as the
/// hook's write), read as plain code behind a gate: an `=` and an open bracket on the line before it.
fn display_run(body: &str, masked: &OnceCell<String>, from: usize, tests: bool) -> bool {
    let line = &body[body[..from].rfind('\n').map_or(0, |i| i + 1)..from];
    if !line.contains('=') || !line.contains(['[', '(', '{']) {
        return false;
    }
    let mask = masked.get_or_init(|| mask(body));
    display_name(mask, from).is_some_and(|bound| only_run(body, mask, bound, tests, false))
}

/// Whether the literal quoted at `(from, to)` is what a test reads, text and not a path (451 T118, found by T51 on 2026-11-21: T93's
/// `moved.py`, `variants.py`, `reds.py`, `measure.py` and `resid.py` and T33's window#305 and #309, each refused by gate-write as the
/// write of a dotted word): `'plan.md' in cmd`, `'static.log' not in t`, an element of the display `in` tests (`w in {"e.g", ...}`) or
/// of a tuple `endswith` or `startswith` tests (`s.endswith(('.log', '.out'))`), on its line with no bracket between; or an element
/// of a display bound to a name only tested, run or never used (`display_run`). A `for`'s `in` iterates, and tests nothing. Placed
/// alone: make-only, fail-closed, counts a literal tested, as it counts one compared, since the name tested may be the name written.
pub(super) fn tested(body: &str, masked: &OnceCell<String>, (from, to): (usize, usize)) -> bool {
    if affix_keyword(&body[..from]) {
        return true;
    }
    let after = body[to..].trim_start();
    let after = after
        .strip_prefix("not")
        .filter(|r| r.starts_with(char::is_whitespace))
        .map_or(after, str::trim_start);
    if after
        .strip_prefix("in")
        .is_some_and(|r| !r.starts_with(word))
    {
        return true;
    }
    let line = &body[body[..from].rfind('\n').map_or(0, |i| i + 1)..from];
    let display = line
        .rfind(['[', '(', '{'])
        .filter(|&o| !line[o + 1..].contains(['[', ']', '(', ')', '{', '}']));
    // an affix test: the literal an argument of `.startswith(`/`.endswith(` (451 T118's plan review: T58's `commits.py`,
    // `f.startswith('rust/guard/src/')`), or an element of the tuple one takes
    let affix = |f: &str| {
        let f = f.trim_end();
        f.ends_with(".endswith") || f.ends_with(".startswith")
    };
    let tests = display.is_some_and(|o| {
        let head = line[..o].trim_end();
        tests_in(head)
            || (line[o..].starts_with('(') && affix(head))
            || head.strip_suffix('(').is_some_and(affix)
    });
    tests || display_run(body, masked, from, true)
}
