// The command lines a Python program runs, each as the text a shell would be handed: what `os.system('sed -i s/a/b/ Makefile')`, a
// `run(.., shell=True)` and `['bash', '-c', ..]` spell in one string, and an argv, its words quoted. A guard judges each as it judges
// that command in a shell, so a file named inside a string, a directory removed or a copy's `-t` is seen, where `argv` asks only
// whether an argv's program writes one literal.
//
// A word is read through a name (each binding that can reach the use, each word of a `for` that binds it), an unpacked list, a `+`,
// an f-string's field, `.format`, `%`, `join`, `.split()`, and the parameter of a function of the program's own at each of its calls
// (`def sh(c): run(c, shell=True)`). One it cannot read is `UNREAD`, a variable the shell walk cannot place either.
// PROCESS: GUARD_EDIT_STATES_REASON.shell_route

mod built;
mod names;

use super::parse::{closing, name, split, trimmed, word, Def, Program};
use karo_text::spelled::{command_at, name_of};
use names::{loops, Loop, Picks};
use std::cell::RefCell;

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
const RUNS: [&str; 6] = [
    "run",
    "call",
    "check_call",
    "check_output",
    "Popen",
    "pty.spawn",
];
const LINES: [&str; 5] = [
    "system",
    "popen",
    "getoutput",
    "getstatusoutput",
    "create_subprocess_shell",
];
// The calls that take the program's words one an argument, or as a list: CONVENTION, Python's names. Each with how many arguments
// stand before the program's path, and whether the words after it are a list (`execv`) or arguments (`execl`).
// PROCESS: NONE
const EXECS: [(&str, usize, bool); 19] = [
    ("execv", 0, true),
    ("execve", 0, true),
    ("execvp", 0, true),
    ("execvpe", 0, true),
    ("posix_spawn", 0, true),
    ("posix_spawnp", 0, true),
    ("spawnv", 1, true),
    ("spawnve", 1, true),
    ("spawnvp", 1, true),
    ("spawnvpe", 1, true),
    ("execl", 0, false),
    ("execle", 0, false),
    ("execlp", 0, false),
    ("execlpe", 0, false),
    ("spawnl", 1, false),
    ("spawnle", 1, false),
    ("spawnlp", 1, false),
    ("spawnlpe", 1, false),
    // the program is its first word
    ("create_subprocess_exec", 0, false),
];
const SHELLS: [&str; 5] = ["bash", "sh", "dash", "zsh", "ksh"];
// PROCESS: GUESS
// How many names, calls and brackets deep a word is followed: a guess, past any program seen; it also ends a name bound to itself.
const DEPTH: usize = 8;
// PROCESS: GUESS
// How many lines one call is read into, one for each choice of the names that can hold more than one word.
const CHOICES: usize = 64;

type Span = (usize, usize);
// The parameters of the function read, each with the argument one call gives it.
type Env<'a> = [(&'a str, Span)];

// How a call takes its command.
#[derive(Clone, Copy)]
enum Takes {
    // an argv, or a line under `shell=True`
    Argv,
    Line,
    // as `EXECS` says
    Words(&'static str, usize, bool),
}

// What one reading of a call goes by: the program whose names are looked up, a function's parameters, and the choice taken for each
// name that can hold more than one word.
#[derive(Clone, Copy)]
struct Reader<'r, 'a> {
    p: &'r Program<'a>,
    env: &'r Env<'r>,
    loops: &'r [Loop<'a>],
    picks: &'r RefCell<Picks>,
}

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
        .chain(EXECS.iter().map(|(f, ..)| f))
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

// Each call in a span that runs a command: where it opens, and how it takes it.
fn runners(p: &Program, span: Span) -> Vec<(usize, Takes)> {
    let of = |names: &[&str], takes: Takes| -> Vec<(usize, Takes)> {
        names
            .iter()
            .flat_map(|f| calls(p, span, f))
            .map(|open| (open, takes))
            .collect()
    };
    let mut out = [of(&RUNS, Takes::Argv), of(&LINES, Takes::Line)].concat();
    for (f, before, list) in EXECS {
        out.extend(of(&[f], Takes::Words(f, before, list)));
    }
    out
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
    let held = loops(p);
    let mut out = Vec::new();
    for (open, takes) in runners(p, span) {
        let picks = RefCell::new(Picks::default());
        let reader = Reader {
            p,
            env,
            loops: &held,
            picks: &picks,
        };
        for _ in 0..CHOICES {
            out.extend(reader.line(&moves, open, takes));
            if !picks.borrow_mut().advance() {
                break;
            }
        }
    }
    out
}

impl Reader<'_, '_> {
    // The line the call that opens at `open` runs.
    fn line(&self, moves: &[usize], open: usize, takes: Takes) -> Option<String> {
        let p = self.p;
        let args = arguments(p, open);
        let given = |key: &str| {
            args.iter()
                .map(|&a| keyword(p, a))
                .find(|(k, _)| *k == Some(key))
                .map(|(_, value)| value)
        };
        let run = match takes {
            Takes::Words(f, before, list) => self.spread(&args, f, before, list)?,
            Takes::Argv | Takes::Line => {
                let shell = matches!(takes, Takes::Line)
                    || given("shell").is_some_and(|(s, e)| &p.text[s..e] == "True");
                let first = given("args").or_else(|| args.first().copied())?;
                match self.at(first) {
                    Said::Text(text) => Some(text).filter(|_| shell)?,
                    // a shell given a list runs its first word
                    Said::Words(words) if shell => words.into_iter().next()?,
                    Said::Words(words) => spelled(&words),
                }
            }
        };
        let gone = moves.iter().filter(|&&at| at < open);
        let to = gone.filter_map(|&at| arguments(p, at).first().copied());
        let cds = to.chain(given("cwd")).map(|at| match self.at(at) {
            Said::Text(dir) => format!("cd {}\n", quoted(&dir)),
            Said::Words(_) => format!("cd {UNREAD}\n"),
        });
        Some(cds.collect::<String>() + &run)
    }

    // The argv of an `exec` or `spawn` call as a shell's line: the program it names, then its words past the first, which is the
    // name the program is told.
    fn spread(&self, args: &[Span], f: &str, before: usize, list: bool) -> Option<String> {
        let args: Vec<Span> = args
            .iter()
            .copied()
            .filter(|&a| keyword(self.p, a).0.is_none())
            .skip(before)
            .collect();
        if f == "create_subprocess_exec" {
            return (!args.is_empty()).then(|| spelled(&self.listed(self.p, &args, 0, DEPTH)));
        }
        let (&path, rest) = args.split_first()?;
        let mut words = if list {
            match rest.first().map(|&a| self.at(a)) {
                Some(Said::Words(words)) => words,
                _ => vec![UNREAD.to_owned(); 2],
            }
        } else {
            // the last argument of an `..e` call is its environment
            let own = rest.len().saturating_sub(usize::from(f.ends_with('e')));
            self.listed(self.p, &rest[..own], 0, DEPTH)
        };
        let path = match self.at(path) {
            Said::Text(text) => text,
            Said::Words(_) => UNREAD.to_owned(),
        };
        match words.first_mut() {
            Some(first) => *first = path,
            None => words.push(path),
        }
        Some(spelled(&words))
    }

    // What the expression at `span` of the program itself gives.
    fn at(&self, span: Span) -> Said {
        self.said(self.p, span, span.0, DEPTH)
    }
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

impl Reader<'_, '_> {
    // What the expression at `span` of `src` gives, `src` the program or an f-string's field of it; a name in it is looked up as
    // it stands at `at` of the program.
    fn said(&self, src: &Program, span: Span, at: usize, depth: usize) -> Said {
        let unread = || Said::Text(UNREAD.to_owned());
        let (s, e) = trimmed(&src.mask, span);
        if depth == 0 || s == e {
            return unread();
        }
        let read = |of: Span| self.said(src, of, at, depth - 1);
        let sum = parts(src, (s, e), b"+");
        if sum.len() > 1 {
            return summed(sum.into_iter().map(read).collect());
        }
        let steps = parts(src, (s, e), b"/");
        if steps.len() > 1 {
            return joined(steps.into_iter().map(read).collect());
        }
        if let Some(said) = self.built(src, (s, e), at, depth) {
            return said;
        }
        let (text, mask) = (&src.text[s..e], &src.mask[s..e]);
        if mask.starts_with(['[', '(']) && closing(&src.mask, s) == Some(e - 1) {
            let inner = (s + 1, e - 1);
            if mask.starts_with('(') && split(&src.mask, inner, b",").len() == 1 {
                return read(inner);
            }
            return Said::Words(self.listed(src, &parts(src, inner, b","), at, depth));
        }
        if name(text) {
            return self.named(text, at, depth);
        }
        let joins = ["os.path.join", "join", "Path", "pathlib.Path"];
        if let Some(args) = src.call((s, e), &joins).filter(|a| a.len() > 1) {
            return joined(args.into_iter().map(read).collect());
        }
        if let Some(args) = src.call((s, e), &["str", "Path", "pathlib.Path", "os.fspath"]) {
            return args.first().map_or_else(unread, |&a| read(a));
        }
        // a `dir=` puts it where the program says, which is not read
        if let Some(args) = src.call((s, e), &MAKERS) {
            let placed = args.iter().any(|&a| keyword(src, a).0 == Some("dir")) || args.len() > 2;
            return Said::Text(if placed { UNREAD } else { MADE }.to_owned());
        }
        // the path of a `TemporaryDirectory`
        if let Some(of) = mask.strip_suffix(".name") {
            return read((s, s + of.len()));
        }
        if let Some(args) = src.call((s, e), &["shlex.split"]) {
            return args.first().map_or_else(unread, |&a| cut(read(a)));
        }
        if let Some(cut_at) = mask.strip_suffix(".split()") {
            return cut(read((s, s + cut_at.len())));
        }
        // a field is an expression of its own, its names the program's
        let field = |(from, to): Span| {
            let inner = Program::new(&src.text[from..to]);
            let value = split(&inner.mask, (0, to - from), b":!")[0];
            match self.said(&inner, value, at, depth - 1) {
                Said::Text(t) => t,
                Said::Words(_) => UNREAD.to_owned(),
            }
        };
        literals(src, (s, e), &field).map_or_else(unread, Said::Text)
    }

    // The words of the elements of a list or tuple, or of a call's arguments. An unpacked one it cannot read is a word too, but not
    // at the head, where it is a wrapper before the tool: `[*pre, 'sed', '-i', ..]`.
    fn listed(&self, src: &Program, items: &[Span], at: usize, depth: usize) -> Vec<String> {
        let mut out = Vec::new();
        for &(s, e) in items {
            let star = src.mask[s..e].starts_with('*');
            match self.said(src, (s + usize::from(star), e), at, depth - 1) {
                Said::Words(words) if star => out.extend(words),
                Said::Text(_) if star && out.is_empty() => {}
                Said::Text(text) if !star => out.push(text),
                _ => out.push(UNREAD.to_owned()),
            }
        }
        out
    }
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

// The text of the string literals a span holds side by side, an f-string's field read by `field`; what stands after them is left out. None where the span opens with no string.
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
                out.push_str(&field((at, close)));
                at = (close + 1).min(end);
            }
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests;
