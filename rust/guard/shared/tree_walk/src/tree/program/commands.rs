// The command lines a Python program runs, each as the text a shell would be handed: what `os.system('sed -i s/a/b/ Makefile')`, a
// `run(.., shell=True)` and `['bash', '-c', ..]` spell in one string, and an argv, its words quoted. A guard judges each as it judges
// that command in a shell, so a file named inside a string, a directory removed or a copy's `-t` is seen, where `argv` asks only
// whether an argv's program writes one literal.
//
// A word is read through a name bound once, an unpacked list, a `+`, an f-string's field, `.split()`, and the parameter of a function
// of the program's own at each of its calls (`def sh(c): run(c, shell=True)`). One it cannot read is `UNREAD`, a variable the shell
// walk cannot place either.
// PROCESS: GUARD_EDIT_STATES_REASON.shell_route

use super::parse::{closing, name, split, trimmed, word, Def, Program};
use l7r_text::spelled::{command_at, name_of};

// What stands for a word that the reading cannot tell: below an unset variable, since the walk drops a word that is one alone, and a
// `cp Makefile $UNREAD` would then write the Makefile.
const UNREAD: &str = "$UNREAD/_";
// What stands for a directory the program makes for itself: the system's scratch.
const MADE: &str = "/tmp/made-by-the-program";
const MAKERS: [&str; 6] = [
    "tempfile.mkdtemp",
    "mkdtemp",
    "tempfile.TemporaryDirectory",
    "TemporaryDirectory",
    "tempfile.gettempdir",
    "gettempdir",
];
// The functions that take an argv, or a command line under `shell=True`, and those that always take a line: CONVENTION, Python's names.
const RUNS: [&str; 5] = ["run", "call", "check_call", "check_output", "Popen"];
const LINES: [&str; 4] = ["system", "popen", "getoutput", "getstatusoutput"];
const SHELLS: [&str; 5] = ["bash", "sh", "dash", "zsh", "ksh"];
// PROCESS: GUESS
// How many names, calls and brackets deep a word is followed: a guess, past any program seen; it also ends a name bound to itself.
const DEPTH: usize = 8;

type Span = (usize, usize);
// The parameters of the function read, each with the argument one call gives it.
type Env<'a> = [(&'a str, Span)];

// What an expression gives a command: one text, or a list of words.
enum Said {
    Text(String),
    Words(Vec<String>),
}

// Each command line the program `body` runs, once, in order.
#[must_use]
pub fn commands(body: &str) -> Vec<String> {
    if !RUNS
        .iter()
        .chain(&LINES)
        .any(|f| body.contains(&format!("{f}(")))
    {
        return Vec::new();
    }
    let p = Program::new(body);
    let mut out: Vec<String> = Vec::new();
    let mut add = |found: Vec<String>| {
        for line in found {
            if !out.contains(&line) {
                out.push(line);
            }
        }
    };
    add(lines(&p, (0, body.len()), &[]));
    for def in p.defs().into_iter().chain(lambdas(&p)) {
        if runners(&p, def.body).is_empty() {
            continue;
        }
        for open in calls(&p, (0, body.len()), def.name) {
            let mut env = Vec::new();
            for (i, arg) in arguments(&p, open).into_iter().enumerate() {
                let (key, value) = keyword(&p, arg);
                env.extend(
                    def.params
                        .iter()
                        .find(|(n, at)| key.map_or(*at == Some(i), |k| k == *n))
                        .map(|(n, _)| (*n, value)),
                );
            }
            add(lines(&p, def.body, &env));
        }
    }
    out
}

// The functions bound once to a name by a `lambda` (`sh = lambda c: os.system(c)`), each parameter by its name and its place.
fn lambdas<'a>(p: &Program<'a>) -> Vec<Def<'a>> {
    let whole = (0, p.text.len());
    let read = |(at, end): Span| {
        let (n, (s, e)) = p.assigned((at, end))?;
        let from = s + p.mask[s..e].strip_prefix("lambda").map(|_| 6)?;
        let colon = split(&p.mask, (from, e), b":")[0].1;
        let params = parts(p, (from, colon), b",").into_iter().enumerate();
        let params = params.map(|(i, a)| (keyword(p, a).0.unwrap_or(&p.text[a.0..a.1]), Some(i)));
        (colon < e && p.binds(whole, n) == 1).then(|| Def {
            at,
            name: n,
            params: params.collect(),
            body: (colon + 1, e),
        })
    };
    p.statements(whole).into_iter().filter_map(read).collect()
}

// Where the parenthesis of each call of `callee` in a span opens, its `def` apart.
fn calls(p: &Program, (from, to): Span, callee: &str) -> Vec<usize> {
    p.mask[from..to]
        .match_indices(&format!("{callee}("))
        .map(|(i, _)| from + i)
        .filter(|&i| {
            let before = &p.mask[..i];
            !before.ends_with(word) && !before.trim_end().ends_with("def")
        })
        .map(|i| i + callee.len())
        .collect()
}

// Each call in a span that runs a command: where it opens, and whether it always takes a line.
fn runners(p: &Program, span: Span) -> Vec<(usize, bool)> {
    let of = |names: &[&str], line: bool| -> Vec<(usize, bool)> {
        names
            .iter()
            .flat_map(|f| calls(p, span, f))
            .map(|open| (open, line))
            .collect()
    };
    [of(&RUNS, false), of(&LINES, true)].concat()
}

// The arguments of the call that opens at `open`, none empty; none where it never closes.
fn arguments(p: &Program, open: usize) -> Vec<Span> {
    closing(&p.mask, open).map_or_else(Vec::new, |close| parts(p, (open + 1, close), b","))
}

fn parts(p: &Program, span: Span, sep: &[u8]) -> Vec<Span> {
    split(&p.mask, span, sep)
        .into_iter()
        .map(|s| trimmed(&p.mask, s))
        .filter(|(s, e)| s < e)
        .collect()
}

// An argument's keyword, if it is given by one, and its value.
fn keyword<'a>(p: &Program<'a>, arg: Span) -> (Option<&'a str>, Span) {
    p.assigned(arg)
        .map_or((None, arg), |(key, value)| (Some(key), value))
}

// The command lines the calls in a span run, its function's parameters read as `env` gives them.
fn lines(p: &Program, span: Span, env: &Env) -> Vec<String> {
    // each directory the program has gone to before the call, in the order it is written
    let moves = calls(p, (0, p.text.len()), "chdir");
    let line = |(open, always): (usize, bool)| {
        let args = arguments(p, open);
        let given = |key: &str| {
            args.iter()
                .map(|&a| keyword(p, a))
                .find(|(k, _)| *k == Some(key))
                .map(|(_, value)| value)
        };
        let shell = always || given("shell").is_some_and(|(s, e)| &p.text[s..e] == "True");
        let first = given("args").or_else(|| args.first().copied())?;
        let run = match said(p, first, env, DEPTH) {
            Said::Text(text) => Some(text).filter(|_| shell)?,
            // a shell given a list runs its first word
            Said::Words(words) if shell => words.into_iter().next()?,
            Said::Words(words) => spelled(&words),
        };
        let gone = moves.iter().filter(|&&at| at < open);
        let to = gone.filter_map(|&at| arguments(p, at).first().copied());
        let cds = to
            .chain(given("cwd"))
            .map(|at| match said(p, at, env, DEPTH) {
                Said::Text(dir) => format!("cd {}\n", quoted(&dir)),
                Said::Words(_) => format!("cd {UNREAD}\n"),
            });
        Some(cds.collect::<String>() + &run)
    };
    runners(p, span).into_iter().filter_map(line).collect()
}

// An argv as a shell's line: the script a shell is handed by `-c`, else the words, each quoted.
fn spelled(words: &[String]) -> String {
    let own = &words[command_at(words)..];
    if own
        .first()
        .is_some_and(|w| SHELLS.contains(&name_of(w.as_str())))
    {
        let dash_c = |w: &String| w.starts_with('-') && !w.starts_with("--") && w.ends_with('c');
        if let Some(script) = own
            .iter()
            .position(dash_c)
            .and_then(|at| own[at + 1..].first())
        {
            return script.clone();
        }
    }
    words
        .iter()
        .map(|w| quoted(w))
        .collect::<Vec<_>>()
        .join(" ")
}

// A word as the shell takes it whole, `UNREAD` in it left a variable.
fn quoted(w: &str) -> String {
    let plain = |c: char| c.is_alphanumeric() || "_-./=:,+@%".contains(c);
    if !w.is_empty() && w.replace(UNREAD, "").chars().all(plain) {
        w.to_owned()
    } else if w.contains(UNREAD) {
        let inner = w.replace('\\', "\\\\").replace('"', "\\\"");
        format!("\"{inner}\"")
    } else {
        format!("'{}'", w.replace('\'', "'\\''"))
    }
}

// What the expression at `span` gives.
fn said(p: &Program, span: Span, env: &Env, depth: usize) -> Said {
    let unread = || Said::Text(UNREAD.to_owned());
    let (s, e) = trimmed(&p.mask, span);
    if depth == 0 || s == e {
        return unread();
    }
    let read = |at: Span| said(p, at, env, depth - 1);
    let sum = parts(p, (s, e), b"+");
    if sum.len() > 1 {
        return summed(sum.into_iter().map(read).collect());
    }
    let steps = parts(p, (s, e), b"/");
    if steps.len() > 1 {
        return joined(steps.into_iter().map(read).collect());
    }
    let (text, mask) = (&p.text[s..e], &p.mask[s..e]);
    if mask.starts_with(['[', '(']) && closing(&p.mask, s) == Some(e - 1) {
        let inner = (s + 1, e - 1);
        if mask.starts_with('(') && split(&p.mask, inner, b",").len() == 1 {
            return read(inner);
        }
        return Said::Words(listed(p, inner, &read));
    }
    if name(text) {
        if let Some((_, given)) = env.iter().find(|(n, _)| *n == text) {
            // an argument is the caller's: its names are none of this function's parameters
            return said(p, *given, &[], depth - 1);
        }
        let given = bound(p, text);
        if given.len() > 1 {
            // bound more than once: read only where each binding is a directory the program makes
            let made = |at: &Span| matches!(read(*at), Said::Text(t) if t.starts_with(MADE));
            return Said::Text(if given.iter().all(made) { MADE } else { UNREAD }.to_owned());
        }
        let Some(&value) = given.first() else {
            return unread();
        };
        return match read(value) {
            Said::Words(mut words) if grown(p, text) => {
                words.push(UNREAD.to_owned());
                Said::Words(words)
            }
            other => other,
        };
    }
    let joins = ["os.path.join", "join", "Path", "pathlib.Path"];
    if let Some(args) = p.call((s, e), &joins).filter(|a| a.len() > 1) {
        return joined(args.into_iter().map(read).collect());
    }
    if let Some(args) = p.call((s, e), &["str", "Path", "pathlib.Path", "os.fspath"]) {
        return args.first().map_or_else(unread, |&a| read(a));
    }
    // a `dir=` puts it where the program says, which is not read
    if let Some(args) = p.call((s, e), &MAKERS) {
        let placed = args.iter().any(|&a| keyword(p, a).0 == Some("dir")) || args.len() > 2;
        return Said::Text(if placed { UNREAD } else { MADE }.to_owned());
    }
    // the path of a `TemporaryDirectory`
    if let Some(of) = mask.strip_suffix(".name") {
        return read((s, s + of.len()));
    }
    if let Some(args) = p.call((s, e), &["shlex.split"]) {
        return args.first().map_or_else(unread, |&a| cut(read(a)));
    }
    if let Some(cut_at) = mask.strip_suffix(".split()") {
        return cut(read((s, s + cut_at.len())));
    }
    literals(p, (s, e), &|n| match read(n) {
        Said::Text(t) => t,
        Said::Words(_) => UNREAD.to_owned(),
    })
    .map_or_else(unread, Said::Text)
}

// The words a text is split into.
fn cut(said: Said) -> Said {
    match said {
        Said::Text(t) => Said::Words(
            t.split_whitespace()
                .map(|w| w.replace(['\'', '"'], ""))
                .collect(),
        ),
        words @ Said::Words(_) => words,
    }
}

// A sum: of texts one text, of lists one list, an unread operand a word of it.
fn summed(items: Vec<Said>) -> Said {
    let listed = items.iter().any(|i| matches!(i, Said::Words(_)));
    let words = items.into_iter().flat_map(|i| match i {
        Said::Text(t) => vec![t],
        Said::Words(w) => w,
    });
    if listed {
        Said::Words(words.collect())
    } else {
        Said::Text(words.collect())
    }
}

// The path its parts make, an absolute one starting it again.
fn joined(items: Vec<Said>) -> Said {
    let path = items.into_iter().fold(String::new(), |path, item| {
        let part = match item {
            Said::Text(t) => t,
            Said::Words(_) => UNREAD.to_owned(),
        };
        if path.is_empty() || part.starts_with('/') {
            part
        } else {
            format!("{path}/{part}")
        }
    });
    Said::Text(path)
}

// The words of a list or tuple. An unpacked one it cannot read is a word too, but not at the head, where it is a wrapper before the
// tool: `[*pre, 'sed', '-i', ..]`.
fn listed(p: &Program, inner: Span, read: &dyn Fn(Span) -> Said) -> Vec<String> {
    let mut out = Vec::new();
    for (s, e) in parts(p, inner, b",") {
        let star = p.mask[s..e].starts_with('*');
        match read((s + usize::from(star), e)) {
            Said::Words(words) if star => out.extend(words),
            Said::Text(_) if star && out.is_empty() => {}
            Said::Text(text) if !star => out.push(text),
            _ => out.push(UNREAD.to_owned()),
        }
    }
    out
}

// What each statement that binds `n` gives it, a `with`'s call among them (`with TemporaryDirectory() as d`); none where it is bound
// another way too.
fn bound(p: &Program, n: &str) -> Vec<Span> {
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
    if out.len() != p.binds(whole, n) {
        out.clear();
    }
    out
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

// The text of the string literals a span holds side by side, an f-string's field read by `field` where it is a name; what stands after
// them (`% x`, `.format(x)`) is left out. None where the span opens with no string.
fn literals(p: &Program, (s, e): Span, field: &dyn Fn(Span) -> String) -> Option<String> {
    let (mut at, mut out) = (s, None);
    loop {
        at = trimmed(&p.mask, (at, e)).0;
        let open = at + p.mask[at..e].find(['\'', '"'])?;
        let prefix = p.mask[at..open].to_lowercase();
        if prefix.len() > 2 || !prefix.chars().all(|c| "rbuf".contains(c)) {
            return out;
        }
        let quote = &p.mask[open..=open];
        let width = if p.mask[open..e].starts_with(&quote.repeat(3)) {
            3
        } else {
            1
        };
        let start = open + width;
        let end = start + p.mask[start..e].find(quote)?;
        let text = content(
            p,
            (start, end),
            prefix.contains('r'),
            prefix.contains('f'),
            field,
        );
        out.get_or_insert_with(String::new).push_str(&text);
        at = end + width;
        if !p.mask[at..e].contains(['\'', '"']) {
            return out;
        }
    }
}

// A string's content as Python reads it: its escapes, but in a raw one, and an f-string's fields.
fn content(
    p: &Program,
    (start, end): Span,
    raw: bool,
    fields: bool,
    field: &dyn Fn(Span) -> String,
) -> String {
    let (mut out, mut at) = (String::new(), start);
    while let Some(c) = p.text[at..end].chars().next() {
        let next = p.text[at + c.len_utf8()..end].chars().next();
        at += c.len_utf8();
        match (c, next) {
            ('\\', Some(n)) if !raw => {
                at += n.len_utf8();
                match n {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    '\n' => {}
                    '\\' | '\'' | '"' => out.push(n),
                    _ => out.extend([c, n]),
                }
            }
            ('{' | '}', Some(n)) if fields && n == c => {
                at += 1;
                out.push(c);
            }
            ('{', _) if fields => {
                let close = p.text[at..end].find('}').map_or(end, |i| at + i);
                if name(&p.text[at..close]) {
                    out.push_str(&field((at, close)));
                } else {
                    out.push_str(UNREAD);
                }
                at = (close + 1).min(end);
            }
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests;
