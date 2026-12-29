// How a literal of a Python program is used: read whole (opened, `Path(..).read_text()`, a `/` join read whole), run (an element
// of a subprocess's argv, or of a list bound to a name that is only run, whose program writes no file
// it is handed: `argv`) or tested (`'x' in s`, `.endswith((..))`). The first two name no file the program writes; a tested literal is text, though it may name one (`tested`).

use std::cell::OnceCell;

use super::argv;
use super::parse::{mask, name, split, word};
use super::{
    ARGV_BEFORE, OPEN_AFTER, OPEN_BEFORE, PATH_AFTER, PATH_BEFORE, SPEC_BEFORE, VALUE_BEFORE,
};

// Whether every use of the literal `lit` in `body` is a read: opened to read, read through `Path`, an element of a subprocess's
// argv (a hook that is run, not written; the file a `sed -i` or a `cp` is handed is written, `argv_read`), a
// value in a dict (a hook payload's `file_path`), a module's file loaded to run, or one of the uses told by `chain_read`, `display_run`, `copy_source`, `wrapper_run`, `name_read` and `loop_read`.
//
// Each use is `'lit'` or `"lit"`, found by two plain searches, since a pattern would have to be built anew for each literal. They
// find what `(['"])lit\1` finds: a literal holds no quote, so no use of the one kind overlaps one of the other. The program's
// `mask` is made once, and only when a function that reads it is asked.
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
                || argv_read(body, masked, (from, start))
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

// Whether the literal quoted at `at` stands in the argv list a subprocess call opens, one whose program does not write it. `from` is
// where the text searched for the call begins.
fn argv_read(body: &str, masked: &OnceCell<String>, (from, at): (usize, usize)) -> bool {
    let Some(call) = ARGV_BEFORE
        .captures(&body[from..at])
        .and_then(|c| c.get(0).map(|m| (m.start(), m.as_str().find('['))))
    else {
        return false;
    };
    let open = from + call.0 + call.1.unwrap_or(0);
    let mask = masked.get_or_init(|| mask(body));
    !argv::writes(body, &argv::elements(mask, open), at)
}

// Whether the text `before` a literal ends with a name's affix keyword, `prefix=` or `suffix=` (tempfile's and its kin's). Such a
// literal is a piece of a name the call makes, never a path: `tempfile.mkdtemp(prefix="run.", dir="/tmp/x")` writes no `run.`.
fn affix_keyword(before: &str) -> bool {
    let Some(head) = before.trim_end().strip_suffix('=') else {
        return false;
    };
    let head = head.trim_end();
    ["prefix", "suffix"]
        .iter()
        .any(|k| head.strip_suffix(k).is_some_and(|x| !x.ends_with(word)))
}

// The copies whose first argument is the source, read: shutil's - CONVENTION, Python's own names.
const COPIES: [&str; 6] = [
    "copytree", "copyfile", "copy2", "copy", "copymode", "copystat",
];

// Whether a literal, `before` and `after` it, is a copy's source: the first argument of one of `COPIES`, followed by another
// (`shutil.copytree("scripts", d)`). The copy only reads it. The destination is no source, and a `shutil.` copy, `copytree(` or
// `copyfile(` still counts as a computed write.
fn copy_source(before: &str, after: &str) -> bool {
    let call = before.trim_end().strip_suffix('(').map(str::trim_end);
    call.is_some_and(|f| {
        COPIES
            .iter()
            .any(|c| f.strip_suffix(c).is_some_and(|x| !x.ends_with(word)))
    }) && after.trim_start().starts_with(',')
}

// The name a call whose parenthesis stands at `open` calls, read on the mask: a whole name, no `.` before it.
fn callee(mask: &str, open: usize) -> Option<&str> {
    let head = mask[..open].trim_end();
    let start = head.rfind(|c: char| !word(c)).map_or(0, |i| i + 1);
    let n = &head[start..];
    (name(n) && !head[..start].ends_with('.')).then_some(n)
}

// Each line of the mask that opens by binding the name `n` (`n = ..`, not `n == ..`): where the text after its `=` stands, and that text.
fn bindings<'m>(mask: &'m str, n: &'m str) -> impl Iterator<Item = (usize, &'m str)> + 'm {
    let mut end = 0;
    mask.split_inclusive('\n').filter_map(move |l| {
        end += l.len();
        let v = l
            .trim_start()
            .strip_prefix(n)?
            .trim_start()
            .strip_prefix('=')?;
        (!v.starts_with('=')).then_some((end - v.len(), v))
    })
}

// Whether the literal quoted at `from` is an argument of a call to a local wrapper of a subprocess: a name bound once to a lambda
// whose body runs one of `RUNS` and writes nothing (`git = lambda *a: subprocess.run(["git", *a])`, then `git("-C", MAIN, "add",
// ".gitignore")`). It is part of a command's argv, as after `ARGV_BEFORE`, and no file this program writes, unless the command does: the
// words the lambda's own list spells, then the call's (`sed = lambda *a: run(["sed", "-i", *a])`). A wrapper made by
// `def`, bound twice, or whose body opens or writes is not read here, so its literals still count as written.
fn wrapper_run(body: &str, masked: &OnceCell<String>, from: usize) -> bool {
    if !body.contains("lambda") {
        return false;
    }
    let mask = masked.get_or_init(|| mask(body));
    let Some((open, n)) = open_at(mask, from)
        .filter(|&o| mask.as_bytes()[o] == b'(')
        .and_then(|o| Some((o, callee(mask, o)?)))
    else {
        return false;
    };
    let mut bound = bindings(mask, n);
    let (Some((at, v)), None) = (bound.next(), bound.next()) else {
        return false;
    };
    let run = v
        .trim_start()
        .strip_prefix("lambda")
        .filter(|r| !r.starts_with(word))
        .and_then(|r| r.split_once(':'))
        .map_or("", |(_, run)| run);
    let ran = RUNS.iter().find_map(|r| {
        run.match_indices(&format!("{r}("))
            .find(|(i, _)| !run[..*i].ends_with(word))
            .map(|(i, call)| i + call.len())
    });
    let Some(ran) = ran.filter(|_| !run.contains("open(") && !run.contains(".write")) else {
        return false;
    };
    // the words the lambda's list spells itself; what it takes from its parameters are the call's
    let list = at + v.len() - run.len() + ran;
    let mut items = if mask[list..].starts_with('[') {
        argv::elements(mask, list)
    } else {
        Vec::new()
    };
    items.retain(|&(s, e)| mask[s..e].contains(['\'', '"']));
    items.extend(argv::elements(mask, open));
    !argv::writes(body, &items, from)
}

// Whether the literal quoted at `from` is bound alone to a name (`FX = 'tests/hooks/fixtures'`, nothing else on its line) whose
// every other use is a read: the name, or an f-string holding it as a placeholder, opened to read or read through `Path`
// (`open(f"{FX}/x.json")`). Without this a directory the program only reads would count as written beside a computed write. A
// name bound twice, written, joined or handed on is not read here, so its literal still counts.
fn name_read(body: &str, masked: &OnceCell<String>, from: usize) -> bool {
    // the statement's start: its line's, or after a `;` on it
    let line_at = body[..from].rfind(['\n', ';']).map_or(0, |i| i + 1);
    let Some((lhs, rhs)) = body[line_at..from].split_once('=') else {
        return false;
    };
    let names: Vec<&str> = lhs.split(',').map(str::trim).collect();
    if !names.iter().all(|n| name(n)) || rhs.starts_with('=') {
        return false;
    }
    let mask = masked.get_or_init(|| mask(body));
    // a `;` in a string starts no statement
    if line_at > 0 && !matches!(mask.as_bytes()[line_at - 1], b'\n' | b';') {
        return false;
    }
    // `a, P = x, 'lit'`: the literal is bound to the name at its place among the top-level parts
    let before = split(mask, (line_at + lhs.len() + 1, from), b",");
    let place = before.len() - 1;
    let lead = before
        .last()
        .is_some_and(|&(s, e)| body[s..e].trim().is_empty());
    let Some(&n) = names.get(place).filter(|_| lead) else {
        return false;
    };
    // nothing stands after the literal's close on its line; a literal whose close the mask does not show still counts
    let alone = mask[from + 1..].find(['\'', '"']).is_some_and(|i| {
        let rest = mask[from + 2 + i..].lines().next().unwrap_or("").trim();
        rest.is_empty() || rest.starts_with(';') || (names.len() > 1 && rest.starts_with(','))
    });
    if !alone {
        return false;
    }
    // where the name itself stands in the left side
    let bind = lhs
        .split(',')
        .take(place)
        .map(|s| s.len() + 1)
        .sum::<usize>();
    let own = lhs.split(',').nth(place).unwrap_or(lhs);
    let bind = line_at + bind + own.len() - own.trim_start().len();
    // at least one use is a read: a literal bound to a name never used again (`q = 'b.rs'`) still counts
    let used = std::cell::Cell::new(false);
    let read = |span| {
        used.set(true);
        read_whole(body, span) || argv_element(body, mask, span)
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

// Whether the span `(s, e)` of `body` is a whole element of the argv list of a run that only reads the names it is handed: a
// project script (`scripts/..sh`), or the program named on the command line (`sys.argv[N]`), given a subcommand word first
// (`[G, 'land', .., P]`). Any other program may write what it is handed (`sed -i`, `cp`, `tee`), so its names still count.
fn argv_element(body: &str, mask: &str, (s, e): (usize, usize)) -> bool {
    let before = body[..s].trim_end();
    let whole = (before.ends_with('[') || before.ends_with(','))
        && body[e..].trim_start().starts_with([',', ']']);
    if !whole || !ARGV_BEFORE.is_match(&body[..s]) {
        return false;
    }
    let Some(open) = mask[..s].rfind('[') else {
        return false;
    };
    let Some(close) = mask[s..].find(']').map(|i| s + i) else {
        return false;
    };
    let items = split(mask, (open + 1, close), b",");
    let item = |i: usize| items.get(i).map(|&(s, e)| body[s..e].trim());
    let word = |w: &str| {
        let inner = w
            .strip_prefix(['\'', '"'])
            .and_then(|w| w.strip_suffix(['\'', '"']));
        inner.is_some_and(|w| {
            !w.is_empty()
                && w.chars().all(|c| c.is_ascii_lowercase() || c == '-')
                && !w.starts_with('-')
        })
    };
    let runs_it = |head: &str| {
        let value = if name(head) {
            bound_once(body, mask, head)
        } else {
            Some(head)
        };
        value.is_some_and(|v| {
            v.starts_with("sys.argv[")
                || v.strip_prefix(['\'', '"'])
                    .and_then(|v| v.strip_suffix(['\'', '"']))
                    .is_some_and(|path| path.starts_with("scripts/") && path.ends_with(".sh"))
        })
    };
    item(0).is_some_and(runs_it) && item(1).is_some_and(word)
}

// What the one statement that assigns `n` gives it, alone or among others (`a, n = x, y`); None where none does, or several.
fn bound_once<'a>(body: &'a str, mask: &str, n: &str) -> Option<&'a str> {
    let mut found = split(mask, (0, mask.len()), b"\n;")
        .into_iter()
        .filter_map(|(s, e)| {
            let eq = s + mask[s..e].find('=')?;
            let place = body[s..eq].split(',').position(|l| l.trim() == n)?;
            let &(from, to) = split(mask, (eq + 1, e), b",").get(place)?;
            Some(body[from..to].trim())
        });
    let one = found.next();
    one.filter(|_| found.next().is_none())
}

// Whether the span `(s, e)` of `body` - a name, or the string holding it - is read whole: opened to read or read through `Path`.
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

// Whether the literal quoted at `from` is an element of the list or tuple a `for` iterates (`for path in ['x.jsonl', ...]:`, or a
// comprehension's), its variable bound nowhere else and every other use of it read whole (`read_whole`). So `for path in
// ["x.jsonl"]: open(path)` beside `json.dump(out, open("t.json","w"))` does not write `x.jsonl`. Where the variable is written,
// rebound, handed on, never used or in an f-string's placeholder, or the list is wrapped in a call, the literal still counts.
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

// The innermost bracket open at `at` on its line, read on the mask: where it stands.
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

// The bracket closing the one at `open`, on its line, read on the mask.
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

// Whether the literal quoted at `(from, to)` (its quotes included) is a part of a path joined by `/` and read whole: the join
// alone in its own parenthesis or `Path(`'s, on one line, followed by `.read_text(` or `.read_bytes(`, as in `(root / 'scripts' /
// 'house-style-hooks.sh').read_text()`. The literals of a join bound to a name, opened, written or in a tuple still count.
pub(super) fn chain_read(
    body: &str,
    masked: &OnceCell<String>,
    (from, to): (usize, usize),
) -> bool {
    // asked first, since it needs no mask: a `/` beside the literal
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

// The functions whose first argument is a subprocess's argv: `ARGV_BEFORE`'s.
const RUNS: [&str; 5] = ["run", "call", "check_call", "check_output", "Popen"];

// Each place the name `n` stands in the mask as a whole name: no name character, or a `.`, before it; no name character after, nor a
// quote, which makes it a string's prefix (`f'..'`).
fn uses<'m>(mask: &'m str, n: &'m str) -> impl Iterator<Item = usize> + 'm {
    mask.match_indices(n).map(|(i, _)| i).filter(move |&i| {
        !mask[..i].ends_with(|c: char| word(c) || c == '.')
            && !mask[i + n.len()..].starts_with(|c: char| word(c) || matches!(c, '\'' | '"'))
    })
}

// Whether the name `n` at `at` is a subprocess's whole argv: the first argument of one of `RUNS` (`subprocess.run(old, ...)`).
fn run_arg(mask: &str, at: usize, n: &str) -> bool {
    let run = mask[..at].trim_end().strip_suffix('(').is_some_and(|f| {
        RUNS.iter()
            .any(|r| f.strip_suffix(r).is_some_and(|x| !x.ends_with(word)))
    });
    run && mask[at + n.len()..].trim_start().starts_with([',', ')'])
}

// Whether `x` ends with a `for`'s targets (`for a`, `for a, b`), so an `in` after it iterates and tests nothing.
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

// Whether `before` ends with a membership test's `in` (`w in`, `w not in`), not a `for`'s (`for w in`).
fn tests_in(before: &str) -> bool {
    before
        .trim_end()
        .strip_suffix("in")
        .filter(|x| x.ends_with(char::is_whitespace))
        .is_some_and(|x| !for_targets(x))
}

// The variable of the `for` iterating a tuple or list on one line, its elements names alone, that holds the name `n` at `at`, and
// where the variable stands: `g` of `for g in (old, new)`.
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

// The variable of the `for` whose `in` stands just before the bracket at `open` (`g` of `for g in (`), and where it stands.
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

// Whether the name `n` stands in a string's `{` with no `}` after it before the name: an f-string's placeholder, code the mask blanks.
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

// Whether every use of the name `n`, bound at `bind`, is a subprocess's whole argv (`run_arg`), an element of what a `for`
// iterates whose variable is only used so (`for g in (old, new)` and `run(g, ...)`, one level deep) or, with `tests`, what an
// `in` tests (`w in AB`). A name never used again passes. The name's text in a string is text, but not in an f-string's
// placeholder. A name bound again, or used in any other way (an element taken, the list grown, the name handed on), does not
// pass.
fn only_run(body: &str, mask: &str, (n, bind): (&str, usize), tests: bool, deep: bool) -> bool {
    uses(mask, n).all(|at| {
        at == bind
            || run_arg(mask, at, n)
            || (tests && tests_in(&mask[..at]))
            || (!deep
                && for_var(mask, at, n).is_some_and(|var| only_run(body, mask, var, false, true)))
    }) && !placeholder(body, mask, n)
}

// The name that a list, tuple or set holding the literal quoted at `from` is bound to, and where the name stands: `NAME = [`, `(`
// or `{` on the literal's line, with no bracket, `:` or `=` between that and the literal.
fn display_name(mask: &str, from: usize) -> Option<(&str, usize)> {
    let line = mask[..from].rfind('\n').map_or(0, |i| i + 1);
    let (lhs, rhs) = mask[line..from].split_once('=')?;
    let inner = rhs.trim_start().strip_prefix(['[', '(', '{'])?;
    let n = lhs.trim();
    (name(n) && !rhs.starts_with('=') && !inner.contains(['[', ']', '(', ')', '{', '}', ':', '=']))
        .then(|| (n, line + lhs.len() - lhs.trim_start().len()))
}

// Whether the literal quoted at `from` is an element of a list, tuple or set bound to a name that is only run as a subprocess's
// argv or, with `tests`, only tested (`only_run`): `old = ['<clone>/scripts/hooks/karo-guard.sh', '--only', ...]`, then
// `subprocess.run(old, ...)`. One that is run by a program that writes the file the literal names (`argv`) is none.
// The mask is made only where an `=` and an open bracket stand before the literal on its line.
fn display_run(body: &str, masked: &OnceCell<String>, from: usize, tests: bool) -> bool {
    let line = &body[body[..from].rfind('\n').map_or(0, |i| i + 1)..from];
    if !line.contains('=') || !line.contains(['[', '(', '{']) {
        return false;
    }
    let mask = masked.get_or_init(|| mask(body));
    let Some((n, bind)) = display_name(mask, from) else {
        return false;
    };
    let writes = || {
        // a list only tested is no command, whatever its first word is
        let run = uses(mask, n).any(|at| at != bind && !tests_in(&mask[..at]));
        let open = bind + mask[bind..from].find(['[', '(', '{']).unwrap_or(0);
        run && argv::writes(body, &argv::elements(mask, open), from)
    };
    only_run(body, mask, (n, bind), tests, false) && !writes()
}

// Whether the literal quoted at `(from, to)` is text the program tests or builds a name from, and not a path:
//
// - a tempfile's affix (`affix_keyword`);
// - what an `in` looks for: `'plan.md' in cmd`, `'static.log' not in t`;
// - an element of the list, tuple or set an `in` tests against (`w in {"e.g", ...}`), but not of one a `for` iterates;
// - what `startswith` or `endswith` takes, alone or in a tuple (`s.endswith(('.log', '.out'))`);
// - an element of a list, tuple or set bound to a name that is only tested, run or never used (`display_run`).
//
// The last three are read only where the list, tuple, set or call opens on the literal's own line. A caller that fails closed
// takes the answer only where the program writes no path it computes, since the text tested may name the file written.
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
    // an affix test: the literal is an argument of `.startswith(` or `.endswith(`, or an element of the tuple one takes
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
