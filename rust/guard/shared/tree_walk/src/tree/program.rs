// The files a Python program's string literals name, resolved where it runs, read by the event log and by the guards alike
// (make-only's guard file, readme's README, gate-write's file the gate would see). The walk places a Python program's write where the
// shell stands, a directory, so without this `cd <dir> && python3 - <<'EOF' ... p='a.rs' ... open(p,'w')` rewrites a file that no guard
// and no log names.
//
// The body is the one `karo_tree_walk::tree`'s target carries; `py_c` has already judged it a writer. A literal joined to the next by `/`
// or `,` (`Path('.settings') / 'switches.toml'`, `os.path.join(...)`) is read as one path. A literal whose every use is a read - `open(L)`,
// `open(L, 'r')`, `Path(L).read_text()` - names nothing written (`reads`), so a program that reads one file and writes another
// names the other alone. Where it cannot tell, it counts the name, as `py_c` does: a literal bound to a name counts unless every
// use of the name is one that `uses.rs` follows (`name_read`, `loop_read`, `display_run`), and a glob counts except under `placed`
// (`shaped`); a caller that wants fewer names takes only those its `wanted` keeps. A literal handed to a function the program defines,
// whose parameter that function writes joined onto a module-level literal (`root='<dir>/'; def sub(path):
// open(root+path, 'w')`; `sub('a.rs')`), is placed at that join too (`bound`), and one whose parameter it writes as given
// (`def edit(p): open(p, 'w')`), where the program stands.
//
// Three shapes are reads, or text, not writes: a path joined by `/` and read whole, `(root / 'scripts' / 'a.sh').read_text()`
// (`chain_read`); a literal in an argv list bound to a name only run, `old = ['<hook>', ...]` then `subprocess.run(old)`
// (`display_run`); and a literal a test reads, `'plan.md' in cmd` (`tested`). For make-only the last holds only where the program writes
// no path it computes (`writes_computed`): in one that does, the tested literal could name where the write lands. A write through a
// join stays a write.
//
// What it builds: a hook event is a process of its own, so each pattern is built anew in every one that reaches it, at 0.26 to 6.1 ms a
// pattern. So each is a `regex::Lazy`, built only for a text that could match it - its gate a necessary condition, most on the end or
// the start of the window a scan asks of it - and a program's literals, and each literal's uses, are read by plain code.

use std::cell::OnceCell;

use fancy_regex::Regex;

use super::normpath;
use karo_text::regex::Lazy;
use karo_text::shape::triple_quoted_spans;

mod argv;
pub mod commands;
mod joins;
mod lands;
mod parse;
mod root;
mod uses;

use parse::{closing, name, split, top_level, trimmed, word, Program};
use root::scratch_rooted;
use uses::{chain_read, only_read, tested};

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{pattern}: {e}"))
}

// Each string literal of a program (one line, no whitespace inside: a path), in order, its text and where that starts: what
// `(['"])([^'"\s\\]+)\1` would find - a quote, one or more characters that are no quote, no whitespace (Unicode's `White_Space`, as
// `\s` and `char::is_whitespace` read it) and no backslash, then the same quote. It is read as plain code, since every program holding
// a quote reaches it and would build that pattern.
fn literals(body: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut at = 0;
    std::iter::from_fn(move || {
        while let Some(open) = body[at..].find(['\'', '"']).map(|i| at + i) {
            let start = open + 1;
            let end = body[start..]
                .find(|c: char| !in_literal(c))
                .map_or(body.len(), |i| start + i);
            // no match at a quote whose run ends otherwise, and none inside the run: the next try is where it ended
            at = end;
            if end > start && body[end..].starts_with(&body[open..start]) {
                at = end + 1;
                return Some((start, &body[start..end]));
            }
        }
        None
    })
}

// Each run of two or more literals joined into one path, in order, each literal's start and text: a literal joined to the next by
// `/` past a closing `)` (`Path('a') / 'b'`), or a literal argument of a `join(` (`os.path.join`) to the next argument when that is
// a literal too - a bare `'a', 'b'` is an argument list (`open(p, 'w')`), not a path. Read as plain code on the literals `literals`
// finds, so runs of any length are followed (`Path(x) / '/w' / '.claude' / 'settings.json'`), and a `join(` need not open with a
// literal.
fn chains(body: &str) -> Vec<Vec<(usize, &str)>> {
    let lits: Vec<_> = literals(body).collect();
    // linked[i]: the literal i is joined to the literal i + 1
    let mut linked: Vec<bool> = lits
        .windows(2)
        .map(|w| {
            let gap = body[w[0].0 + w[0].1.len() + 1..w[1].0 - 1].trim();
            let slash = gap.strip_prefix(')').map_or(gap, str::trim_start) == "/";
            // a `join(`'s first argument and its second, read on the text as the literals are
            let first = body[..w[0].0 - 1]
                .trim_end()
                .strip_suffix("join(")
                .is_some_and(|b| !b.ends_with(word));
            slash || (first && gap == ",")
        })
        .collect();
    // a later argument of a `join(` and the next, read on the program's mask (its brackets, past any first argument)
    if body.contains("join(") {
        let mask = parse::mask(body);
        let index = |start: usize| lits.binary_search_by_key(&start, |&(s, _)| s).ok();
        for (i, _) in mask.match_indices("join(") {
            if mask[..i].ends_with(word) {
                continue;
            }
            let Some(close) = closing(&mask, i + 4) else {
                continue;
            };
            // each argument that is wholly a literal, as the index of that literal
            let args: Vec<Option<usize>> = split(&mask, (i + 5, close), b",")
                .into_iter()
                .map(|arg| {
                    let (s, e) = trimmed(&mask, arg);
                    (literal_at(&body[s..e]) == Some(e - s))
                        .then(|| index(s + 1))
                        .flatten()
                })
                .collect();
            for pair in args.windows(2) {
                if let [Some(a), Some(b)] = *pair {
                    if b == a + 1 {
                        linked[a] = true;
                    }
                }
            }
        }
    }
    let mut out: Vec<Vec<(usize, &str)>> = Vec::new();
    for (i, lit) in lits.iter().enumerate() {
        match out.last_mut() {
            Some(run) if i > 0 && linked[i - 1] => run.push(*lit),
            _ => out.push(vec![*lit]),
        }
    }
    out.retain(|run| run.len() > 1);
    out
}

// Whether `c` can be inside a literal: no quote, no whitespace, no backslash (`literals`' reading).
fn in_literal(c: char) -> bool {
    !matches!(c, '\'' | '"' | '\\') && !c.is_whitespace()
}

// The length of the literal `s` starts with - a quote, one or more characters `in_literal`, the same quote - if it starts with one.
fn literal_at(s: &str) -> Option<usize> {
    let quote = s.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
    let run = s[1..].find(|c: char| !in_literal(c)).unwrap_or(s.len() - 1);
    (run > 0 && s[1 + run..].starts_with(quote)).then_some(run + 2)
}

// A literal resolved where the program runs.
fn resolve(lit: &str, base: &str) -> String {
    if lit.starts_with('/') {
        normpath(lit)
    } else {
        normpath(&format!("{base}/{lit}"))
    }
}

// The program with its triple-quoted strings blanked: text a program carries (a suite's body being written, a docstring) names files
// it does not open. The strings are shape's `triple_quoted_spans`, a scan and not a pattern, since the pattern for them tries 2^n
// readings of the n escapes after a triple quote nothing closes, and forty escapes would hold every guard past 10 s.
fn without_text(body: &str) -> String {
    let (mut text, mut from) = (String::with_capacity(body.len()), 0);
    for (open, close) in triple_quoted_spans(body) {
        text.push_str(&body[from..open]);
        text.push_str("\"\"");
        from = close + 1;
    }
    text + &body[from..]
}

// A Python program as its code alone, byte for byte: each comment, and each string's content but a plain literal's (one line, no
// whitespace, quote or backslash: a path, as `literals` reads one), blanked, so the Python patterns read a call only where the program
// makes it, and a path where the program spells it. `literals` starts at any quote, so without this a path that a string or a comment
// only quotes (`"see open('a.md','w')"`) would be read as one the program names, and a program writing a plan that quotes such a call
// be refused as a guard write.
#[must_use]
pub fn code(body: &str) -> String {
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
                let start = i + if triple { 3 } else { 1 };
                let (mut j, mut close) = (start, None);
                while let Some(&c) = b.get(j) {
                    if c == q && (!triple || b.get(j + 1..j + 3) == Some(&[q, q][..])) {
                        close = Some(j);
                        break;
                    }
                    if !triple && c == b'\n' {
                        break;
                    }
                    j += if c == b'\\' { 2 } else { 1 };
                }
                let stop = close.unwrap_or(b.len()).min(j);
                let plain = !triple
                    && close.is_some()
                    && b[start..stop]
                        .iter()
                        .all(|c| !c.is_ascii_whitespace() && !matches!(c, b'\\' | b'\'' | b'"'));
                if !plain {
                    for o in out[start..stop].iter_mut().filter(|o| **o != b'\n') {
                        *o = b' ';
                    }
                }
                i = close.map_or(stop, |e| e + if triple { 3 } else { 1 });
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    // a blanked run starts and ends at an ASCII quote, so whole characters are blanked and the copy stays UTF-8
    String::from_utf8_lossy(&out).into_owned()
}

// Whether a literal can be a file's path as the program spells it: an f-string's placeholder (`{C}/x.py`), a glob, a URL, an anchor
// (`a.md#fn-3`) and the text between two literals (`)[0].split(`) are not, and none is a write where the shell stands.
fn shaped(lit: &str) -> bool {
    lit.chars()
        .all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '.' | '/' | '~' | '@' | '+' | '-'))
}

// Whether the literal at `at` is joined onto a base the program computes (`Path(sys.argv[1]) / 'spec.md'`, `d / 'a.py'`,
// `R + '/x.html'`, `Path(RESEARCH_DIR, 'SOURCES.html')`): where it lands is not where the shell stands. A base that is itself a
// literal is for `chains`. A literal a regex or a string method takes is text, and answers the same (`TAIL_BEFORE`).
fn joined_on(body: &str, at: usize) -> bool {
    let from = body[..at]
        .char_indices()
        .rev()
        .nth(199)
        .map_or(0, |(i, _)| i);
    TAIL_BEFORE.is_match(&body[from..at])
}

// Whether the literal `lit` at `at` is absolute and joined as a path's part - after `/`, or a later argument of `Path(` or `join(`
// (past a `,`, its call's parenthesis open on the same line): pathlib and `os.path.join` drop what stands before an absolute part,
// so it lands where it names whatever its base. After `+`, a string's concatenation, it stays `joined_on`'s tail.
fn absolute_part(body: &str, at: usize, lit: &str) -> bool {
    if !lit.starts_with('/') {
        return false;
    }
    let t = body[..at].trim_end();
    if t.ends_with('/') {
        return true;
    }
    let line = t.rsplit('\n').next().unwrap_or(t);
    t.ends_with(',')
        && line
            .rfind('(')
            .filter(|&i| !line[i..].contains(')'))
            .is_some_and(|i| line[..i].ends_with("Path") || line[..i].ends_with("join"))
}

// Each `..._BEFORE` pattern ends at `$` past `\s*`, Unicode's `White_Space` as `str::trim_end` drops it, and each `..._AFTER` starts at
// `^`: so each gate reads the end, or the start, of the window it is asked of.
static OPEN_BEFORE: Lazy = Lazy::new(|t| t.trim_end().ends_with("open("), || re(r"\bopen\(\s*$"));
static OPEN_AFTER: Lazy = Lazy::new(
    |t| t.trim_start().starts_with([')', ',']),
    || {
        re(
            r#"^\s*(?:,\s*(?:errors|encoding|newline)\s*=\s*['"][\w-]*['"]\s*)*(?:\)|,\s*(?:mode\s*=\s*)?['"]r[bt]?['"]\s*[,)])"#,
        )
    },
);
static PATH_BEFORE: Lazy = Lazy::new(|t| t.trim_end().ends_with("Path("), || re(r"\bPath\(\s*$"));
static PATH_AFTER: Lazy = Lazy::new(
    |t| t.trim_start().starts_with(')'),
    || re(r"^\s*\)\s*\.read_(?:text|bytes)\("),
);
// Inside the argv list a subprocess call opens, no `]` since: the last line holds a `[` past its last `]`.
static ARGV_BEFORE: Lazy = Lazy::new(
    |t| {
        let line = t.rsplit('\n').next().unwrap_or(t);
        line.rfind('[') > line.rfind(']')
    },
    || re(r"\b(?:run|call|check_call|check_output|Popen)\(\s*\[[^\]\n]*$"),
);
// A dict's value: `'key': ` before it.
static VALUE_BEFORE: Lazy = Lazy::new(
    |t| t.trim_end().ends_with(':'),
    || re(r#"['"][\w-]+['"]\s*:\s*$"#),
);
// A module's file, loaded to run (`spec_from_file_location('m', 'specs/.../measure.py')`), which is a read.
static SPEC_BEFORE: Lazy = Lazy::new(
    |t| t.trim_end().ends_with(',') && t.contains("spec_from_file_location("),
    || re(r#"\bspec_from_file_location\(\s*['"][^'"]*['"]\s*,\s*$"#),
);
// A literal after `/` or `+`, or a later argument of `Path(`/`join(` (no parenthesis between); or text, not a path: the first
// argument of a `re.` function or of a string method (`re.findall(r"summary.only", ...)`, `f.endswith(".html")`, a `replace`'s
// words), or a comparison's (`f == "SOURCES.html"`).
static TAIL_BEFORE: Lazy = Lazy::new(tail_could, || {
    re(&format!(
        r"(?:[/+]\s*|[=!]=\s*|\b(?:Path|join)\([^()\n]*,\s*|(?:\bre\.\w+|\.(?:{}))\([^()\n]*?[rbu]?)$",
        METHODS.join("|")
    ))
});
// The string methods whose first argument is text, not a path: `TAIL_BEFORE`'s, one list for its pattern and its gate.
const METHODS: [&str; 15] = [
    "endswith",
    "startswith",
    "replace",
    "split",
    "rsplit",
    "index",
    "rindex",
    "find",
    "rfind",
    "count",
    "strip",
    "lstrip",
    "rstrip",
    "removeprefix",
    "removesuffix",
];

// Whether `TAIL_BEFORE` could match `text`: its end a `/`, `+`, `==` or `!=`, or its last line's last parenthesis an open one - a
// call's argument begun, `Path(`'s or `join(`'s past a `,`, a string method's, or a `re.` function's (`re.` and a word: no
// whitespace and no ASCII punctuation but `_`, as `\w` holds none).
fn tail_could(text: &str) -> bool {
    let t = text.trim_end();
    if t.ends_with(['/', '+']) || t.ends_with("==") || t.ends_with("!=") {
        return true;
    }
    let line = t.rsplit('\n').next().unwrap_or(t);
    let Some(open) = line.rfind('(').filter(|&i| !line[i..].contains(')')) else {
        return false;
    };
    let name = &line[..open];
    let word = |w: &str| {
        !w.is_empty()
            && !w.contains(|c: char| c.is_whitespace() || (c.is_ascii_punctuation() && c != '_'))
    };
    (t.ends_with(',') && (name.ends_with("Path") || name.ends_with("join")))
        || METHODS
            .iter()
            .any(|m| name.strip_suffix(m).is_some_and(|n| n.ends_with('.')))
        || name.rsplit_once("re.").is_some_and(|(_, w)| word(w))
}

// Each path a program's literals name, resolved in `dir` (`/` when unknown), that `wanted` takes, handed to `found` in order - every
// single literal, then every joined pair, then every literal a function of the program's own writes onto a root (`bound`) - until
// `found` answers false. `wanted` is asked before a literal's uses are read, so a caller's cheap test spares the scan.
//
// `placed` (gate-write's and the event log's) takes only a literal that is a path where the shell stands: `shaped`, and not `joined_on`
// a base the program computes unless it is an `absolute_part` of the path, which lands where it names. Such a reader lets pass a path
// it cannot resolve, where make-only counts any literal naming a guard file. `placed` also names a literal that `bound` places only
// where it places it, not where the shell stands too, and those placements come first: a root's own literal (`R = Path('karo')`) is a
// directory beside a computed write, which a caller may take, and named first it would hide the file the write reaches (`put('x/a.py')`
// writes `karo/x/a.py`, not `karo`).
fn each(
    body: &str,
    dir: Option<&str>,
    reads: bool,
    placed: bool,
    wanted: &dyn Fn(&str) -> bool,
    found: &mut dyn FnMut(String) -> bool,
) {
    // the program's code alone: a path a string or a comment only quotes is none it names
    let (base, body) = (dir.unwrap_or("/"), without_text(&code(body)));
    // where the caller asks what the program writes, a name is one only if some write could land there: asked at the first name, so a
    // program naming no wanted file is not read for its writes
    let elsewhere = OnceCell::new();
    let found = &mut |at: String| {
        !(reads && *elsewhere.get_or_init(|| lands::elsewhere(&body, dir, wanted))) && found(at)
    };
    // a literal holding `$` is a shell variable's text, which the program never expands (and could not be resolved here if it did)
    let path = |lit: &str| !lit.contains('$') && (!placed || shaped(lit));
    let bound = bound(&body);
    // the program with its strings' content and comments blanked, made only when a plain scan asks for it
    let masked = OnceCell::new();
    // a tested literal is text under `placed`; for the other callers it is a read (`reads`) only where the program writes no computed
    // path it could be the landing of (`f.startswith('rust/guard/src/')` in a program writing nothing)
    let computed = OnceCell::new();
    let text = |quoted| {
        tested(&body, &masked, quoted)
            && (placed || reads && !*computed.get_or_init(|| writes_computed(&body)))
    };
    // each placement `bound` makes, while `found` answers true: whether every one was handed on
    let placements = |found: &mut dyn FnMut(String) -> bool| {
        bound
            .iter()
            .map(|(_, made)| (resolve(made, base), made))
            .all(|(at, made)| !(path(made) && wanted(&at)) || found(at))
    };
    if placed && !placements(found) {
        return;
    }
    for (start, lit) in literals(&body) {
        // `dd` names the file it writes in its operand (`of=Makefile`)
        let at = resolve(lit.strip_prefix("of=").unwrap_or(lit), base);
        let quoted = (start - 1, start + lit.len() + 1);
        // the caller's test before the two scans, so a literal naming no file reaches neither scan's patterns: `joined_on` asked
        // first reached `TAIL_BEFORE` on nearly every literal of every program (see the module's note on what it builds)
        if path(lit)
            && !(placed && bound.iter().any(|(at, _)| *at == start))
            && wanted(&at)
            && !(placed && !absolute_part(&body, start - 1, lit) && joined_on(&body, start - 1))
            && (placed || !scratch_rooted(&body, start - 1))
            && !text(quoted)
            && !(reads && only_read(&body, lit, &masked))
            && !found(at)
        {
            return;
        }
    }
    // each run of joined literals names the path of its first two, its first three and so on, started again at an absolute part, which
    // drops what stands before it in pathlib and `os.path.join` alike; an absolute part alone is a single literal's name
    for run in chains(&body) {
        let mut head = 0;
        for k in 1..run.len() {
            let (start, lit) = run[k];
            if lit.starts_with('/') {
                head = k;
                continue;
            }
            let parts = &run[head..=k];
            let at = resolve(
                &parts.iter().map(|&(_, l)| l).collect::<Vec<_>>().join("/"),
                base,
            );
            // the path read whole through its join is a read
            let quoted = (start - 1, start + lit.len() + 1);
            // a path whose first literal is itself a tail on a computed base (`home / '.claude' / 'settings.json'`) lands under that
            // base, not where the shell stands: under `placed` it is unplaced, as a single tail is. That is asked last, so a program
            // whose paths name no wanted file, or only read, builds no `TAIL_BEFORE`. For the other callers it is read by its root's
            // binding, and names nothing only on a temporary directory the program makes (`root`); a path starting at an absolute
            // literal lands where that names, whatever stands before it
            let (first, head_lit) = run[head];
            let rooted = !head_lit.starts_with('/');
            if parts.iter().all(|&(_, l)| path(l))
                && wanted(&at)
                && !(reads && chain_read(&body, &masked, quoted))
                && !(rooted && placed && joined_on(&body, first - 1))
                && (placed || !rooted || !scratch_rooted(&body, first - 1))
                && !found(at)
            {
                return;
            }
        }
    }
    if !placed {
        placements(found);
    }
}

// Each string literal a call hands to a function the program defines once, whose parameter that function writes joined onto a
// module-level literal root - or as given, `P` or `Path(P)` - and the path it writes: its start in `body` (as `literals` gives it) and
// the path as the program builds it, unresolved.
//
// The forms: the root a top-level `NAME = '<literal>'` (or `Path('<literal>')`) the program binds nowhere else; the join `+` (the
// string's own concatenation), `/` (a path's join, as `Path` joins), `os.path.join(..)`, `Path(.., ..)`, or an f-string whose every
// placeholder is the root or the parameter, each operand the root, the parameter or a literal; the write `open(X, <a mode holding w, a
// or x>)`, `X.write_text(`, `X.write_bytes(` or `Path(X).write_..(`, X that join or a name the body assigns it once. Everything else
// gets no placement here, and `each` reads its literal as any other: a root the program computes or binds twice, a function defined
// twice, a `*args` parameter, a parameter the body rebinds to anything but its join or hands on to another function, another sink.
//
// Beside them, each write whose path joins a root and literals alone (`open(root+'docs/a.md', 'w')`), which `joined_on` drops as a tail
// on a base it cannot see. It is plain code, building no pattern, behind a gate: a `def `, or a top-level line that could bind a root.
fn bound(body: &str) -> Vec<(usize, String)> {
    // the gate reads a top-level line's statements after a `;` too, as `Program::statements` does
    // (`python3 -c "import sys; r = sys.argv[1]; ..."`, its root rewritten by `argv_rooted`)
    let could = |line: &str| {
        let mut parts = line.split(';');
        parts.next().is_some_and(could_root) || parts.any(|p| could_root(p.trim_start()))
    };
    if !body.contains("def ") && !body.lines().any(could) {
        return Vec::new();
    }
    let p = Program::new(body);
    let mut out = Vec::new();
    let defs = p.defs();
    for def in &defs {
        for (param, pos) in &def.params {
            for place in p.places(def, param) {
                out.extend(p.calls(def.name, param, *pos, &place));
            }
        }
    }
    // a root any function's parameter shadows is no root of a write the scan cannot place inside or outside that function
    let shadow: Vec<_> = defs.iter().flat_map(|d| d.params.iter().copied()).collect();
    out.extend(p.constants(&shadow));
    out.sort_by_key(|(at, _)| *at);
    out
}

// The span of the content of each literal a call hands to a function of the program's own that writes it - as given or joined onto
// a root, the literals `bound` places - read on `body` itself, not `without_text`'s copy, so a caller can keep these in its own text
// (gate-write's `own_args` blanks every other literal of such a call). A write with no parameter (`constants`) starts at no literal of
// a call and is none.
#[must_use]
pub fn bound_literals(body: &str) -> Vec<(usize, usize)> {
    bound(body)
        .into_iter()
        .filter_map(|(start, _)| {
            let len = literal_at(body.get(start.checked_sub(1)?..)?)?;
            Some((start, start + len - 2))
        })
        .collect()
}

// The program with each root it takes from its shell arguments read as the literal the command passes: a top-level statement of its
// own, `NAME = sys.argv[N]`, `Path(sys.argv[N])` or `pathlib.Path(sys.argv[N])`, its `sys.argv[N]` written as `'<word>'`, the word
// `argv(N)` gives - the command's word placed as the walk places a path - so `bound` reads it as a root as it reads a literal. A word
// that is no literal's text (a quote, a blank, a backslash), one `argv` cannot give, and a root bound any other way are left as written,
// and so name nothing. A statement is read on the program's mask (`Program::statements`), so one after `;` on a top-level line is read
// as one on a line of its own and a `;` inside a string splits nothing; a line indented under a block is no top level.
#[must_use]
pub fn argv_rooted<'b>(
    body: &'b str,
    argv: &dyn Fn(usize) -> Option<String>,
) -> std::borrow::Cow<'b, str> {
    if !body.contains("sys.argv[") {
        return body.into();
    }
    let mut out = String::with_capacity(body.len());
    let mut done = 0;
    for (s, e) in Program::new(body).statements((0, body.len())) {
        let Some((at, len, word)) = top_level(body, s)
            .then(|| argv_root(&body[s..e]))
            .flatten()
            .and_then(|(at, len, n)| Some((s + at, len, argv(n)?)))
        else {
            continue;
        };
        if !word.is_empty() && word.chars().all(in_literal) {
            out.push_str(&body[done..at]);
            out.push('\'');
            out.push_str(&word);
            out.push('\'');
            done = at + len;
        }
    }
    if done == 0 {
        return body.into();
    }
    out.push_str(&body[done..]);
    out.into()
}

// Where a line's `sys.argv[N]` starts, its length and N, where the line is a top-level root's binding from it (`argv_rooted`).
fn argv_root(line: &str) -> Option<(usize, usize, usize)> {
    let (lhs, rhs) = line.split_once('=')?;
    let value = rhs.trim();
    let inner = ["pathlib.Path(", "Path("]
        .iter()
        .find_map(|p| value.strip_prefix(p)?.strip_suffix(')'))
        .unwrap_or(value);
    let n = inner.strip_prefix("sys.argv[")?.strip_suffix(']')?;
    let ok = name(lhs.trim_end())
        && !rhs.starts_with('=')
        && !n.is_empty()
        && n.bytes().all(|b| b.is_ascii_digit());
    ok.then(|| {
        (
            lhs.len() + 1 + rhs.find(inner).unwrap_or(0),
            inner.len(),
            n.parse().ok(),
        )
    })
    .and_then(|(at, len, n)| Some((at, len, n?)))
}

// Whether a line could bind a root: a name at its start, then `=` and a quote or a `Path`.
fn could_root(line: &str) -> bool {
    line.split_once('=').is_some_and(|(n, v)| {
        name(n.trim_end()) && v.trim_start().starts_with(['\'', '"', 'P', 'p'])
    })
}

// The first path a program's literals name, resolved in `dir`, that `wanted` takes - the make-only guard's guard file, readme's
// README, the gate-write guard's file the gate would see; `reads` exempts the literals it only reads, `placed` as [`each`]. Where no
// literal names one and `placed` is not asked, the paths the program joins from pieces are read as well (`joins`). That reading tries
// every literal in a computed piece's place, a function's parameter among them, so it is not heard where every write lands elsewhere.
#[must_use]
pub fn program_names(
    body: &str,
    dir: Option<&str>,
    reads: bool,
    placed: bool,
    wanted: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let find = |text: &str| {
        let mut first = None;
        each(text, dir, reads, placed, wanted, &mut |at| {
            first = Some(at);
            false
        });
        first
    };
    let elsewhere = || reads && lands::elsewhere(&without_text(&code(body)), dir, wanted);
    let joined = || find(&joined(body, dir, wanted)?).filter(|_| !elsewhere());
    find(body).or_else(|| (!placed).then(joined).flatten())
}

// Whether every write of the program, run in `dir`, lands at a path it spells that `wanted` does not take; no where one cannot be told.
pub(super) fn lands_elsewhere(body: &str, dir: &str, wanted: &dyn Fn(&str) -> bool) -> bool {
    lands::elsewhere(&without_text(&code(body)), Some(dir), wanted)
}

// The program with each path it joins from pieces written as the path they make (`joins`); None where it joins none.
#[must_use]
pub fn joined(body: &str, dir: Option<&str>, wanted: &dyn Fn(&str) -> bool) -> Option<String> {
    joins::folded(&without_text(&code(body)), dir, wanted)
}

// Whether a program writes a path it computes: the target of a write `Program::writes` reads (`open(X, <w, a or x>)`, `X.write_text(`,
// `X.write_bytes(`) holding a name, or a method write whose receiver it cannot read (`a.b.write_text(`) - so a directory the program
// names can hold that write (`R = pathlib.Path("research")`, `p = R / path`, `p.write_text(..)`, or
// `for p in pathlib.Path("karo").rglob("*.py"): p.write_text(new)`). Those are true writes into the tree, which gate-write refuses only
// by the directory's literal. A writer it does not read - one of `UNREAD_WRITERS`, a dotted `open` with a write mode - counts as one,
// since it may be (`shutil.copy(a, 'karo/')` beside a directory literal); an `open` whose mode is computed does not.
// PROCESS: HOOK_EVENTS_LOGGED.computed_write_counted
#[must_use]
pub fn writes_computed(body: &str) -> bool {
    let body = without_text(body);
    let unread = |text: &str| UNREAD_WRITERS.iter().any(|w| text.contains(w));
    if !body.contains("open(") && !body.contains(".write_") && !unread(&body) {
        return false;
    }
    let p = Program::new(&body);
    if unread(&p.mask) || dotted_open_writes(&p) {
        return true;
    }
    let methods = p
        .mask
        .match_indices(".write_text(")
        .chain(p.mask.match_indices(".write_bytes("))
        .any(|(i, _)| p.receiver(i).is_none_or(|at| holds_name(&p, at)));
    methods
        || p.writes((0, body.len()))
            .into_iter()
            .any(|at| holds_name(&p, at))
}

// The writers whose destination [`writes_computed`] does not read, each a computed write wherever it writes: a copy, a move, a
// rename, an archive's extraction, a link - CONVENTION, Python's own names, read on the mask so a string naming one is none.
const UNREAD_WRITERS: [&str; 10] = [
    "shutil.copy",
    "shutil.move",
    "copytree(",
    "copyfile(",
    "os.replace(",
    "os.rename(",
    "os.renames(",
    ".extractall(",
    ".rename(",
    ".symlink_to(",
];

// Whether a dotted `open` takes a literal write mode - `io.open(P, "w")`, `gzip.open(p, 'wt')`, `Path(p).open('w')`, which
// `Program::writes` leaves to its module - counted a computed write whatever its path (a literal of mode letters alone, with `w`,
// `a` or `x`: a path holding them, `'/tmp/wax.gz'`, is none).
fn dotted_open_writes(p: &Program) -> bool {
    p.mask.match_indices(".open(").any(|(i, _)| {
        closing(&p.mask, i + 5).is_some_and(|close| {
            split(&p.mask, (i + 6, close), b",").into_iter().any(|at| {
                let (s, e) = trimmed(&p.mask, at);
                let arg = p.text[s..e]
                    .strip_prefix("mode")
                    .map_or(&p.text[s..e], |r| {
                        r.trim_start().trim_start_matches('=').trim_start()
                    });
                let mode = literal_at(arg)
                    .filter(|&n| n == arg.len())
                    .map(|n| &arg[1..n - 1]);
                mode.is_some_and(|m| {
                    m.chars().all(|c| "rwaxbt+".contains(c)) && m.contains(['w', 'a', 'x'])
                })
            })
        })
    })
}

// Whether a span of a program holds a name, read on its mask: `Path` and `pathlib` are none, nor a string's prefix (`r'..'`,
// `b'..'`) unless an f-string's whose text holds a placeholder (`f"{M}/x"`; a `{{` is read as one, the safe side).
fn holds_name(program: &Program, (start, end): (usize, usize)) -> bool {
    let span = &program.mask[start..end];
    let mut from = 0;
    while let Some(off) = span[from..].find(word) {
        let first = from + off;
        let after = span[first..]
            .find(|c: char| !word(c))
            .map_or(span.len(), |n| first + n);
        let run = &span[first..after];
        let quote = span[after..]
            .chars()
            .next()
            .filter(|&c| c == '\'' || c == '"');
        let prefix = run.len() <= 2 && run.chars().all(|c| "rRbBuUfF".contains(c));
        let name = match quote.filter(|_| prefix) {
            Some(quote) => {
                let opened = start + after + 1;
                let close = span[after + 1..]
                    .find(quote)
                    .unwrap_or(span.len() - after - 1);
                run.contains(['f', 'F']) && program.text[opened..opened + close].contains('{')
            }
            None => !matches!(run, "Path" | "pathlib"),
        };
        if name {
            return true;
        }
        from = after;
    }
    false
}

// Every path [`program_names`] would name, once each, in its order, for the event log's `writes`.
// PROCESS: HOOK_EVENTS_LOGGED.program_writes_named
#[must_use]
pub fn all_program_names(
    body: &str,
    dir: Option<&str>,
    reads: bool,
    placed: bool,
    wanted: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    each(body, dir, reads, placed, wanted, &mut |at| {
        if !all.contains(&at) {
            all.push(at);
        }
        true
    });
    all
}

// Each path [`all_program_names`] names that a write of the program, run in `dir`, may land at: where every write lands at a path the
// program spells, a file it only reads, tests or puts into a text is none (S2632).
pub(super) fn written_names(body: &str, dir: &str, wanted: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut all = all_program_names(body, Some(dir), true, true, wanted);
    all.retain(|name| !lands_elsewhere(body, dir, &|p| p == name));
    all
}

#[cfg(test)]
mod tests;
