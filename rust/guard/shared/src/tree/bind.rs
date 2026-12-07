//! What a command's own text binds its variables to (451 T79's second round; its plan review, BLOCKED 2026-11-21, found the walk
//! reading a write word of which it knew nothing as not the mirror's, which let `echo x > $n.txt` and `for i in 1 2; do echo x >
//! $i.txt; done` write the mirror standing in it). Before the walk reads a command, each variable it reads is bound as bash binds
//! it where the text says how: a loop's literal values, each in a binding of its own; a name the command assigns twice, at each
//! read the value straight-line code gives it there (451 T91: `D=<mirror>/x; D=/s/y; touch $D/f` writes scratch), else - a branch,
//! a loop, a condition or a subshell between - each value in a binding of its own; a name no one assigns, empty (its value in the environment where that sets it; `CLAUDE_PROJECT_DIR`
//! and `OLDPWD` are unset in the Bash tool's shell, read 2026-11-21). A name given its value where the walk cannot read it - by
//! `read`, a loop over a substitution, a function's parameter, a sourced file - stays unknown, so the walk's one rule reads it
//! where the shell was last known (spec 204's D6). A single quote and a `\$` keep a `$` literal, as bash does.

use std::collections::{HashMap, HashSet};

use super::marks::{mark, split_of, Split};
use super::{assignments, expand, is_word, look_refuses, re, strip_quote_chars, Env};
use crate::regex::Lazy;
use crate::shape::shlex;

/// The most bindings the walk reads one command in where several names are many-valued: past it, the names that would multiply
/// them further are unknown (a loop's nine values inside another's, 81, is past it). A product is never walked at one value of a
/// name while another's are tried: `cd $a; touch $b` writes the mirror at one pair alone.
const MAX_BINDINGS: usize = 64;

/// The most bindings for a command's one many-valued name, each of its values in turn (451 T91: T79's 64 read a 65-value scratch
/// loop's variable as unknown, D6's mirror). A CONVENTION, the walk's cost bound: each binding is a walk of the whole command, and
/// the command grows with its values, so the cost is quadratic - a lone loop of 64 values 10.8 ms, 128 values 44.7 ms, 256 values
/// 171 ms, measured 2026-11-22 (T83's timer, release, load near 30, `/tmp/t91/out/time.capprobe.fix.tsv`); past it the name is
/// unknown, as before. No corpus loop is past 31 values (T79's ux, bx and tx corpora, measured 2026-11-22).
pub(super) const MAX_VALUES: usize = 128;

/// A value the walk cannot know: a name no command assigns, so every word holding it is unresolved.
pub(super) const UNREAD: &str = "$__unread__";

/// The words that lead a loop's, an `if`'s or a `while`'s body without being its command (451 T79's second round: `for f in a; do
/// cp /tmp/a <mirror>/x; done` and `if true; then touch <mirror>/y; fi` passed from `/tmp` at HEAD, their writes unseen).
pub(super) const KEYWORDS: [&str; 8] = ["do", "then", "else", "elif", "if", "while", "until", "!"];

/// A segment from its command on, its leading `KEYWORDS` dropped, so a guard reading a target's segment reads its command first
/// (451 T79's third round: `for F in a; do make append FILE=$F LINE=b; done` in a gated tree showed `do` as its head, and gate-write
/// refused a make it leaves to its target rule - 38 of the ux replay's commands, measured 2026-11-21).
pub(super) fn from_command(seg: &str) -> &str {
    let mut rest = seg.trim_start();
    while let Some((word, after)) = rest.split_once(char::is_whitespace) {
        if !KEYWORDS.contains(&word) {
            break;
        }
        rest = after.trim_start();
    }
    rest
}

/// Names bash sets itself as it runs, whatever the environment holds: unknown, never empty.
const BASH_SETS: [&str; 18] = [
    "BASHPID",
    "BASH_REMATCH",
    "BASH_SOURCE",
    "BASH_SUBSHELL",
    "DIRSTACK",
    "EPOCHREALTIME",
    "EPOCHSECONDS",
    "EUID",
    "FUNCNAME",
    "LINENO",
    "MAPFILE",
    "OPTARG",
    "OPTIND",
    "PIPESTATUS",
    "PPID",
    "RANDOM",
    "REPLY",
    "SECONDS",
];

// Each pattern built only for a text that could match it (`Lazy`, 451 T97): its gate the literals one of which every match holds.
/// A `NAME+=` or `NAME[...]+=`, which appends to a value: unknown (467 T41: the element's was read as no assignment).
static APPEND: Lazy = Lazy::new(
    |t| t.contains("+="),
    || re(r"(?:^|[^\w$])([A-Za-z_]\w*)(?:\[[^\]\n]*\])?\+="),
);
/// An array element's assignment, `NAME[...]=`, where `ASSIGN` finds an assignment: `$NAME` is `${NAME[0]}`, so it may give the name
/// its value (467 T41: `D=/s/y; D=/s/z; D[0]=<mirror>/x; touch $D/f` from `/tmp` writes the mirror's `x/f`, read as `/s/z/f`).
static ELEMENT: Lazy = Lazy::new(
    |t| t.contains("]="),
    || {
        re(
            r"(?:^|[;&|\n(]|\{|(?:do|then|else)\s)\s*(?:(?:export|local|declare|typeset|readonly)\s+(?:-\w+\s+)*)?([A-Za-z_]\w*)\[[^\]\n]*\]=",
        )
    },
);

/// Each array element's assignment of `text`, its name and where the name stands, as `assignments` reads `ASSIGN`'s: a match the
/// look before its start refuses tried again a character on.
fn elements(text: &str) -> Vec<(String, usize)> {
    let mut found = Vec::new();
    let Some(r) = ELEMENT.on(text) else {
        return found;
    };
    let mut at = 0;
    while let Some(c) = r.captures_from_pos(text, at).ok().flatten() {
        let whole = c.get(0).map_or(text.len()..text.len(), |m| m.range());
        if look_refuses(text, whole.start, true) {
            at = whole.start + 1;
            continue;
        }
        found.extend(c.get(1).map(|m| (m.as_str().to_owned(), m.start())));
        at = whole.end;
    }
    found
}

/// The end of the name an assignment at `at` assigns, past its `[...]` where it is an array element's.
fn name_end(text: &str, at: usize, name: &str) -> usize {
    let end = at + name.len();
    if text[end..].starts_with('[') {
        text[end..].find(']').map_or(end, |k| end + k + 1)
    } else {
        end
    }
}
/// The next assignment of a chain after an assignment (`A=1 B=2`): `ASSIGN` reads only the first, so the rest are unknown. A
/// `NAME=` after a command's first word is its argument, never the shell's (`make plan-verdict F=413`, bx#31033's, measured
/// 2026-11-21: read as an assignment, it made the scratch `$F` before it unknown).
static CHAIN: Lazy = Lazy::new(
    |t| t.starts_with([' ', '\t']) && t.contains('='),
    || re(r#"^[ \t]+([A-Za-z_]\w*)=(?:"[^"\n]*"|'[^'\n]*'|[^\s;&|)]*)"#),
);
/// The words after `read`, `mapfile`, `readarray` and `getopts`, each name among them bound from input.
static READS: Lazy = Lazy::new(
    |t| t.contains("read") || t.contains("mapfile") || t.contains("getopts"),
    || re(r"(?:^|[^\w-])(?:read|mapfile|readarray|getopts)\s([^;&|\n)]*)"),
);
/// A `printf -v` name. It was `\bprintf...`: the `\b` is read by `printf_v_names`, so the pattern runs in the regex crate's
/// automaton (451 T129).
pub(super) static PRINTF_V: Lazy = Lazy::new(
    |t| t.contains("printf"),
    || re(r"printf\s+-v\s+([A-Za-z_]\w*)"),
);

/// Each `printf -v` name of `text` and where it stands, as `PRINTF_V` with its `\b` read it: a match a word character precedes
/// tried again a character on (its first is the `p` of `printf`, one byte).
pub(super) fn printf_v_names(text: &str) -> Vec<(String, usize)> {
    let mut found = Vec::new();
    let Some(r) = PRINTF_V.on(text) else {
        return found;
    };
    let mut at = 0;
    while let Some(c) = r.captures_from_pos(text, at).ok().flatten() {
        let whole = c.get(0).map_or(text.len()..text.len(), |m| m.range());
        if text[..whole.start].chars().next_back().is_some_and(is_word) {
            at = whole.start + 1;
            continue;
        }
        found.extend(c.get(1).map(|m| (m.as_str().to_owned(), m.start())));
        at = whole.end;
    }
    found
}
/// A `for` or `select` header: its name, and its word list where it has one (none iterates `"$@"`).
static LOOP: Lazy = Lazy::new(
    |t| t.contains("for") || t.contains("select"),
    || re(r"\b(?:for|select)\s+([A-Za-z_]\w*)(?:\s+in\b([^;\n]*))?"),
);
/// A file sourced or a string evaluated: any name may be set there. It was `(?:^|[;&|\n({]|\b(?:do|then|else))` and the rest: the
/// `\b` is read by `sourced`, so the pattern runs in the regex crate's automaton (451 T129).
pub(super) static SOURCED: Lazy = Lazy::new(
    |t| t.contains('.') || t.contains("source") || t.contains("eval"),
    || re(r"(?:^|[;&|\n({]|(?:do|then|else))\s*(?:source|\.|eval)\s"),
);

/// Whether `text` sources a file or evaluates a string, as `SOURCED` with its `\b` read it: a match a word character before its
/// `do`, `then` or `else` refuses tried again a character on.
pub(super) fn sourced(text: &str) -> bool {
    let Some(r) = SOURCED.on(text) else {
        return false;
    };
    let mut at = 0;
    while let Some(m) = r.find_from_pos(text, at).ok().flatten() {
        if !look_refuses(text, m.start(), false) {
            return true;
        }
        at = m.start() + 1;
    }
    false
}

/// How a read name is bound.
#[derive(Debug, Clone)]
enum Bound {
    /// Left for the walk: the command assigns it once (`env_from`), or the walk sets it (`HOME`, `PWD`, `OLDPWD`, a placeholder).
    Kept,
    /// Each of a loop's literal values, word-safe, with how bash splits it read bare (467 T18).
    Values(Vec<(String, Split)>),
    /// Assigned more than once: each assignment (its name's offset) a binding of its own, the reads renamed to it.
    Assigned(Vec<usize>),
    /// Assigned more than once in straight-line code (`straight`): one binding, each assignment (its name's offset and end) renamed
    /// apart and each read to the one last before it; a read before any, the environment's value or empty (451 T91).
    Straight(Vec<(usize, usize)>, String, Split),
    Unknown,
    /// No one assigns it: the environment's value, or empty.
    Unset(String, Split),
}

/// One `$NAME` or `${NAME...}` the shell expands: its span, its name, braced, what follows the name inside the braces, and whether
/// it stands inside double quotes, where bash splits no value (467 T18).
struct Read {
    start: usize,
    end: usize,
    name: String,
    op: Option<String>,
    quoted: bool,
}

/// The spans of every name the shell expands in `text`: past a single-quoted span, a `\`-escaped character and `$$`.
fn reads(text: &str) -> Vec<Read> {
    let b = text.as_bytes();
    let (mut out, mut i, mut single, mut double) = (Vec::new(), 0, false, false);
    while i < b.len() {
        match b[i] {
            b'\'' if !double => single = !single,
            b'"' if !single => double = !double,
            b'\\' if !single => i += 1,
            b'$' if b.get(i + 1) == Some(&b'$') && !single => i += 1,
            b'$' if !single => {
                let braced = b.get(i + 1) == Some(&b'{');
                let at = (i + 1 + usize::from(braced)).min(b.len());
                let len = b[at..]
                    .iter()
                    .take_while(|c| c.is_ascii_alphanumeric() || **c == b'_')
                    .count();
                if len > 0 && !b[at].is_ascii_digit() {
                    let close = if braced {
                        text[at..].find('}').map_or(b.len(), |k| at + k)
                    } else {
                        at + len
                    };
                    let end = (close + usize::from(braced)).min(b.len());
                    let op = braced.then(|| text[at + len..close].to_owned());
                    out.push(Read {
                        start: i,
                        end,
                        name: text[at..at + len].to_owned(),
                        op,
                        quoted: double,
                    });
                    i = end;
                    continue;
                }
            }
            _ => {}
        }
        i += 1;
    }
    out
}

/// A value as one word of a path: its blanks and shell characters `_` (a loop's `"sweet potato"` is one word), cut at a glob or a
/// brace, past which the walk knows only that it goes on.
fn word_safe(value: &str) -> String {
    let safe: String = value
        .chars()
        .map(|c| {
            if c.is_whitespace() || ";&|<>()'\"`".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    match safe.find(['*', '?', '[', '{']) {
        Some(k) => format!("{}{UNREAD}", &safe[..k]),
        None => safe,
    }
}

/// A loop's word list as its values, each with how bash splits it read bare, or None where a word is a substitution or the list
/// does not split.
fn loop_values(list: &str) -> Option<Vec<(String, Split)>> {
    let words = shlex(list).filter(|w| !w.is_empty())?;
    words
        .iter()
        .map(|w| (!w.contains("$(") && !w.contains('`')).then(|| (word_safe(w), split_of(w))))
        .collect()
}

/// A name's value in the environment, word-safe, with how bash splits it read bare; empty where it is unset.
fn from_env(name: &str) -> (String, Split) {
    crate::env::opt(name).map_or((String::new(), Split::No), |v| {
        (word_safe(&v), split_of(&v))
    })
}

/// An assignment's name, start and end.
type Span = (String, usize, usize);

/// Each assignment's span in the text's order, and the array elements' assignments among them. An array element's assignment is one
/// of its name's (467 T41), its end its word's; a name it assigns is never straight, since `D[1]=` leaves `$D` as it was. (Split from
/// `bindings` by lane-111's fix-up r159, clippy's 100-line bar.)
fn spans(text: &str, assigned: &[fancy_regex::Captures<'_>]) -> (Vec<Span>, Vec<(String, usize)>) {
    let mut clean: Vec<Span> = assigned
        .iter()
        .filter_map(|c| {
            let m = c.get(1)?;
            Some((m.as_str().to_owned(), m.start(), c.get(0)?.end()))
        })
        .collect();
    let element = elements(text);
    clean.extend(element.iter().map(|(n, at)| {
        let end = text[*at..]
            .find(|c: char| c.is_whitespace() || c == ';')
            .map_or(text.len(), |k| at + k);
        (n.clone(), *at, end)
    }));
    clean.sort_by_key(|(_, at, _)| *at);
    (clean, element)
}

/// How each name `text` reads is bound.
// GUARD_EDIT_OK: fix-up r162 - develop's too_many_lines expect dropped, unfulfilled once r159's `spans` split brought it under the bar
fn bindings(text: &str, read: &[Read]) -> HashMap<String, Bound> {
    // 477 T86: a loop, a read, an append or a `printf -v` counts only where the shell reads it, bare - one inside a quoted string
    // binds nothing (477 T84's `f=Makefile && sed -i 's|... for f in .*$|...|' $f`, its `$f` read as unknown, wrote the Makefile
    // past make-only); a READS match is placed by the blank before its words, as a word may open with a quote (`read "F"`)
    let st = stands(text);
    let bare = |at: usize| st.get(at) == Some(&Stands::Bare);
    let names = |p: &Lazy| -> Vec<(String, usize)> {
        p.captures_iter(text)
            .map_while(Result::ok)
            .filter_map(|c| c.get(1).map(|m| (m.as_str().to_owned(), m.start())))
            .collect()
    };
    // the text's assignments scanned once, for their names and for the chains after them (451 T129)
    let assigned: Vec<_> = assignments(text).collect();
    let (clean, element) = spans(text, &assigned);
    let mut unknown: HashSet<String> = names(&APPEND)
        .into_iter()
        .chain(printf_v_names(text))
        .filter(|(_, at)| bare(*at))
        .map(|(n, _)| n)
        .collect();
    for c in &assigned {
        let mut at = c.get(0).map_or(text.len(), |m| m.end());
        while let Some(m) = CHAIN.captures(&text[at..]) {
            unknown.extend(m.get(1).map(|n| n.as_str().to_owned()));
            at += m.get(0).map_or(text.len() - at, |m| m.end());
        }
    }
    for (words, _) in names(&READS)
        .into_iter()
        .filter(|(_, at)| at.checked_sub(1).is_some_and(bare))
    {
        unknown.extend(words.split_whitespace().map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric() && c != '_')
                .to_owned()
        }));
    }
    let mut values: HashMap<String, Vec<(String, Split)>> = HashMap::new();
    for c in LOOP
        .captures_iter(text)
        .map_while(Result::ok)
        .filter(|c| c.get(0).is_some_and(|m| bare(m.start())))
    {
        let name = c.get(1).map_or("", |m| m.as_str()).to_owned();
        if let Some(v) = c.get(2).and_then(|l| loop_values(l.as_str())) {
            values.entry(name).or_default().extend(v);
        } else {
            unknown.insert(name);
        }
    }
    let sourced = sourced(text);
    let mut out = HashMap::new();
    for r in read {
        let n = r.name.as_str();
        if out.contains_key(n) {
            continue; // a name read again is bound as at its first read
        }
        let all: Vec<(usize, usize)> = clean
            .iter()
            .filter(|(m, _, _)| m == n)
            .map(|(_, at, end)| (*at, *end))
            .collect();
        // an assignment that reads its own name gives it no value of its own: it follows the one before, as the walk's assignments
        // read in order (451 T79's third round: `S=/tmp/q; S=$S/sub; touch $S/f` read S from itself in the binding picking it)
        let at: Vec<usize> = all
            .iter()
            .map(|(k, _)| *k)
            .filter(|k| !reads_itself(text, *k, n))
            .collect();
        let bound = if n.starts_with("__") || matches!(n, "HOME" | "PWD" | "OLDPWD") {
            Bound::Kept
        } else if unknown.contains(n) || BASH_SETS.contains(&n) {
            Bound::Unknown
        } else if let Some(v) = values.get(n) {
            // a loop's variable also assigned takes each literal value it is assigned beside its loop's (451 T79's third round:
            // ux#752's `f=research/...; sed -i ... $f` beside a `for f in ...` was read as unknown, its write of a gated tree unseen)
            let assigned: Option<Vec<String>> =
                all.iter().map(|k| literal_value(text, k.0, n)).collect();
            // a value repeated is one binding: its text is the same (451 T91)
            let mut seen = HashSet::new();
            assigned.map_or(Bound::Unknown, |a| {
                Bound::Values(
                    v.iter()
                        .cloned()
                        .chain(a.into_iter().map(|x| (x, Split::No)))
                        .filter(|x| seen.insert(x.0.clone()))
                        .collect(),
                )
            })
        } else if !at.is_empty() && element.iter().any(|(m, _)| m == n) {
            Bound::Assigned(at)
        } else if at.len() > 1 && distinct_values(text, &at) {
            straight(text, n, read, &all).map_or(Bound::Assigned(at), |bare| {
                let (value, split) = from_env(n);
                Bound::Straight(bare, value, split)
            })
        } else if !all.is_empty() {
            Bound::Kept
        } else if sourced {
            Bound::Unknown
        } else {
            let (value, split) = from_env(n);
            Bound::Unset(value, split)
        };
        out.insert(r.name.clone(), bound);
    }
    out
}

/// Each assignment in a segment whose value reads `$PWD` or `$OLDPWD`, read where the walk stands at it, not at the command's start
/// (451 T79's third round: `cd <clone> && WT=$PWD; touch $WT/f` standing in the mirror was refused at HEAD, measured 2026-11-21).
pub(super) fn read_where_it_stands(seg: &str, env: &mut Env, home: &str) {
    for c in assignments(seg) {
        let value = (2..=4).find_map(|i| c.get(i)).map_or("", |v| v.as_str());
        if let (Some(name), true) = (c.get(1), value.contains("PWD")) {
            if let Some(v) = expand(value, env, home) {
                env.insert(name.as_str().to_owned(), v);
            }
        }
    }
}

/// The value the assignment of `name` at this offset gives as written, its quotes off, where it is literal; None where it holds
/// a variable, a substitution, a glob, a brace, a quote inside or a blank.
fn literal_value(text: &str, at: usize, name: &str) -> Option<String> {
    let token = text[at..]
        .split(|c: char| c.is_whitespace() || c == ';')
        .next()
        .unwrap_or("");
    let v = token.get(name_end(text, at, name) - at + 1..)?;
    let inner = ['"', '\'']
        .iter()
        .find_map(|q| v.strip_prefix(*q).and_then(|w| w.strip_suffix(*q)))
        .unwrap_or(v);
    (!inner.contains([
        '$', '`', '*', '?', '[', '{', '"', '\'', '(', ')', '&', '|', '<', '>',
    ]))
    .then(|| inner.to_owned())
}

/// Whether the assignment of `name` at this offset reads the name itself (`S=$S/sub`, `S=${S}/a`, a prefix `S=$S cmd`).
fn reads_itself(text: &str, at: usize, name: &str) -> bool {
    let token = text[at..]
        .split(|c: char| c.is_whitespace() || c == ';')
        .next()
        .unwrap_or("");
    let value = token.get(name.len()..).unwrap_or("");
    [format!("${name}"), format!("${{{name}")].iter().any(|r| {
        value.match_indices(r.as_str()).any(|(i, _)| {
            !value[i + r.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_')
        })
    })
}

/// Whether the assignments at these offsets give their name more than one value as written.
fn distinct_values(text: &str, at: &[usize]) -> bool {
    let value = |k: usize| {
        text[k..]
            .split(|c: char| c.is_whitespace() || c == ';')
            .next()
            .unwrap_or("")
    };
    at.iter().any(|k| value(*k) != value(at[0]))
}

/// Where each byte of a command stands for the shell (451 T91): bare, or inside a quote, a comment or a `\` escape.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stands {
    Bare,
    Quoted(u8),
    Comment,
    Escaped,
}

fn stands(text: &str) -> Vec<Stands> {
    let b = text.as_bytes();
    let mut out = vec![Stands::Bare; b.len()];
    let (mut now, mut i) = (Stands::Bare, 0);
    while i < b.len() {
        let c = b[i];
        out[i] = match (now, c) {
            (Stands::Quoted(q), _) if c == q => {
                now = Stands::Bare;
                Stands::Quoted(q) // a closing quote stands inside its quote
            }
            (Stands::Quoted(b'"') | Stands::Bare, b'\\') => {
                let at = if now == Stands::Bare {
                    Stands::Escaped
                } else {
                    now
                };
                if let Some(next) = out.get_mut(i + 1) {
                    *next = at;
                }
                i += 1;
                at
            }
            (Stands::Comment, b'\n') => {
                now = Stands::Bare;
                Stands::Bare
            }
            (Stands::Bare, b'\'' | b'"') => {
                now = Stands::Quoted(c);
                now
            }
            (Stands::Bare, b'#')
                if i == 0 || (out[i - 1] == Stands::Bare && b" \t\n;&|(".contains(&b[i - 1])) =>
            {
                now = Stands::Comment;
                now
            }
            _ => now,
        };
        i += 1;
    }
    out
}

/// The words of `text[from..to]` as the shell splits them, their quotes and escapes off; a comment is no word.
fn words(text: &str, st: &[Stands], from: usize, to: usize) -> Vec<String> {
    let b = text.as_bytes();
    let mut out = vec![String::new()];
    for i in from..to {
        if st[i] == Stands::Comment || (st[i] == Stands::Bare && b" \t\n;()|&<>".contains(&b[i])) {
            out.push(String::new());
        } else if let (false, Some(w)) = (matches!(b[i], b'\'' | b'"' | b'\\'), out.last_mut()) {
            w.push(char::from(b[i]));
        }
    }
    out
}

/// The words no straight line holds anywhere in the command: a function's, and a builtin that changes how a name holds
/// (`readonly D` makes a later `D=` fail; `local` outside a function sets nothing). A sourced file or an evaluated string is
/// `sourced`'s, read where it runs, since `.` is also a word (`cd .`).
const NEVER_STRAIGHT: [&str; 6] = [
    "function", "readonly", "declare", "typeset", "local", "unset",
];

/// The words that end a straight stretch: a compound command's.
const COMPOUND: [&str; 14] = [
    "if", "then", "elif", "else", "fi", "case", "esac", "for", "select", "while", "until", "do",
    "done", "coproc",
];

/// Whether `text[from..to]` is one straight stretch of the shell's commands for `name`: no compound command's word, `${...}`
/// holding more than a name, its operator and a word of text and command substitutions, arithmetic inside double quotes, a brace
/// group that assigns `name` or that the stretch starts inside, or `)` closing what opened before it. A command substitution -
/// `$(...)` or a backtick's - runs in a subshell, and a comment runs nothing: neither changes `name`, so each is read past (467
/// T20: ``D=<mirror>/x; D=/s/y; X=`date`; touch $D/f`` from the mirror was refused, where bash writes `/s/y/f`). A brace group
/// runs in this shell: one that assigns `name` (`D=`, `D+=`, `D[0]=`) may change it, piped or not, so the stretch is not straight.
fn flat(text: &str, st: &[Stands], from: usize, to: usize, name: &str) -> bool {
    let b = text.as_bytes();
    let (mut depth, mut groups, mut i) = (0usize, Vec::new(), from);
    while i < to {
        let bare = st[i] == Stands::Bare;
        let open = bare || st[i] == Stands::Quoted(b'"');
        if open && matches!(b[i], b'`' | b'$') {
            if let Some(end) = substitution(text, i) {
                i = end;
                continue;
            }
            // a bare `$((...))` is walked as before, its parentheses counted
            let arithmetic = bare && b.get(i + 1) == Some(&b'(');
            if !arithmetic && (b[i] == b'`' || matches!(b.get(i + 1), Some(b'(' | b'{'))) {
                return false;
            }
        }
        match b[i] {
            b'{' if bare => groups.push(i),
            b'}' if bare => match groups.pop() {
                Some(g) if !assigns_in(text, st, g + 1, i, name) => {}
                _ => return false,
            },
            b'(' if bare => depth += 1,
            b')' if bare => match depth.checked_sub(1) {
                Some(d) => depth = d,
                None => return false,
            },
            _ => {}
        }
        i += 1;
    }
    // a group the read stands in (`{ touch $D/f; }`) runs in this shell: its text before the read was scanned as the stretch's
    !words(text, st, from, to.min(b.len()))
        .iter()
        .any(|w| COMPOUND.contains(&w.as_str()))
}

/// Whether a word of `text[from..to]` assigns `name`: `D=`, `D+=` or `D[0]=`.
fn assigns_in(text: &str, st: &[Stands], from: usize, to: usize, name: &str) -> bool {
    words(text, st, from, to).iter().any(|w| {
        w.strip_prefix(name)
            .is_some_and(|r| r.starts_with(['=', '[']) || r.starts_with("+="))
    })
}

/// The end of what opens at `at` and leaves the shell's names as they were: a command substitution - `$(...)`, not arithmetic's
/// `$((`, or a backtick's - or a `${...}` whose word holds only text, plain reads and command substitutions; None for anything
/// else - a nested `${`, which may assign (`${D:=W}`), arithmetic, which may too, or an unclosed one.
fn substitution(text: &str, at: usize) -> Option<usize> {
    let b = text.as_bytes();
    match (b.get(at)?, b.get(at + 1), b.get(at + 2)) {
        (b'`', _, _) => {
            let mut i = at + 1;
            while i < b.len() {
                match b[i] {
                    b'\\' => i += 1,
                    b'`' => return Some(i + 1),
                    _ => {}
                }
                i += 1;
            }
            None
        }
        (b'$', Some(b'('), Some(b'(')) => None,
        (b'$', Some(b'('), _) => closing(text, at + 2, b'(', b')'),
        (b'$', Some(b'{'), _) => {
            let end = closing(text, at + 2, b'{', b'}')?;
            let mut i = at + 2;
            while i + 1 < end {
                i = match (b[i], b.get(i + 1)) {
                    (b'\\', _) => i + 2,
                    (b'$', Some(b'(')) | (b'`', _) => substitution(text, i)?,
                    (b'$', Some(b'{')) => return None,
                    _ => i + 1,
                };
            }
            (i < end).then_some(end)
        }
        _ => None,
    }
}

/// The end, past its `close`, of what opened just before `from`: `open` nested, quotes and `\` escapes read as bash reads them.
fn closing(text: &str, from: usize, open: u8, close: u8) -> Option<usize> {
    let b = text.as_bytes();
    let (mut depth, mut quote, mut i) = (1usize, None, from);
    while i < b.len() {
        let c = b[i];
        match quote {
            Some(b'\'') if c == b'\'' => quote = None,
            Some(b'\'') => {}
            _ if c == b'\\' => i += 1,
            Some(q) if c == q => quote = None,
            None if c == b'\'' || c == b'"' => quote = Some(c),
            None if c == open => depth += 1,
            None if c == close => {
                depth -= 1;
                if depth == 0 {
                    return Some(i + 1);
                }
            }
            Some(_) | None => {}
        }
        i += 1;
    }
    None
}

/// Whether the assignment at `s..e` holds for the commands after it: it stands bare at its command's start - after the text's
/// start, a `;`, a newline, a `(`, a `{`, a `do`, a `then` or an `else`, an `export` between - and alone on it, only blanks and
/// then the end, a `;`, a newline, a comment, `&&` or `||` after it. A prefix `D=a cmd` holds for its command alone; one after `&&` or `||`
/// may not run; one in a pipe or a background runs in a subshell.
fn held(text: &str, st: &[Stands], s: usize, e: usize) -> bool {
    let blank = [' ', '\t'];
    let before = text[..s].trim_end_matches(blank);
    let before = before
        .strip_suffix("export")
        .map_or(before, |b| b.trim_end_matches(blank));
    let opens = before.is_empty()
        || (st[before.len() - 1] == Stands::Bare
            && (before.ends_with([';', '\n', '(', '{'])
                || ["do", "then", "else"].iter().any(|k| before.ends_with(*k))));
    let after = text[e..].trim_start_matches(blank);
    // a comment after it runs nothing (467 T20: `D=/s/y # a note`)
    let alone = after.is_empty()
        || st[text.len() - after.len()] == Stands::Comment
        || after.starts_with([';', '\n'])
        || after.starts_with("&&")
        || after.starts_with("||");
    st[s] == Stands::Bare && opens && alone
}

/// The assignment of `at` last before a read at `start`, its index.
fn last_before(at: &[(usize, usize)], start: usize) -> Option<usize> {
    at.iter().rposition(|(_, e)| *e <= start)
}

/// Whether each read of `name` takes the value of its assignment last before it (451 T91; T79's second plan review found
/// `D=<mirror>/x; D=/s/y; touch $D/f` refused, judged at each value): no function and no `NEVER_STRAIGHT` word anywhere in the
/// command; each read's assignment `held` and the stretch from it to the read `flat` - from the command's start for a read before
/// any, so no loop brings a later value round; and no read that assigns (`${D:=W}`) or whose word turns on the value (`${D:-W}`, `${D+W}`). Anything else is judged at each value, as
/// before: a branch, a loop, a condition or a subshell between may leave any of them. Where straight, its assignments that stand
/// bare, the ones bash makes: a `a=...` inside a quoted program is no assignment, and is not renamed (bx#50157's `python3 -c`).
fn straight(
    text: &str,
    name: &str,
    read: &[Read],
    at: &[(usize, usize)],
) -> Option<Vec<(usize, usize)>> {
    let st = stands(text);
    let b = text.as_bytes();
    let defines = (0..b.len()).any(|i| {
        b[i] == b'(' && st[i] == Stands::Bare && text[i + 1..].trim_start().starts_with(')')
    });
    if defines
        || sourced(text)
        || words(text, &st, 0, b.len())
            .iter()
            .any(|w| NEVER_STRAIGHT.contains(&w.as_str()))
    {
        return None;
    }
    let each = read.iter().filter(|r| r.name == name).all(|r| {
        // a read that assigns (`${D:=W}`), or whose word turns on the value (`${D:-W}`, `${D+W}`): T91's review found
        // `D=<mirror>/x; D=; touch ${D:-<mirror>/z}/f` read as `/f`, where bash writes the default
        let assigns = r.op.as_deref().is_some_and(|o| {
            let o = o.strip_prefix(':').unwrap_or(o);
            o.starts_with(['=', '-', '+'])
        });
        let from = match last_before(at, r.start) {
            Some(k) if held(text, &st, at[k].0, at[k].1) => at[k].0,
            Some(_) => return false,
            None => 0,
        };
        !assigns && flat(text, &st, from, r.start, name)
    });
    each.then(|| {
        at.iter()
            .copied()
            .filter(|(s, _)| st[*s] == Stands::Bare)
            .collect()
    })
}

/// What a read becomes in one binding, `pick` the index of its name's value or assignment there; None where it stays as written.
/// `${NAME:?}` is NAME; `${NAME:-WORD}` WORD where no one assigns NAME; `${NAME%SUFFIX}`, a literal suffix holding no `/`, lies in
/// NAME's directory (bx#31289's `"${f%.xls}.txt"`, measured 2026-11-21); any other expansion is unknown. A read outside double
/// quotes carries the mark of how bash may split its value (467 T18, `marks`): its value's own, a glob's where it was cut at one,
/// and `SPLITS` where the walk cannot read it; an empty value carries none, as bash drops it.
fn replaced(r: &Read, bound: &Bound, pick: usize, text: &str) -> Option<String> {
    let op = r.op.as_deref().unwrap_or("");
    let plain = op.is_empty() || op.starts_with('?') || op.starts_with(":?");
    let default = ["-", ":-", "=", ":="]
        .iter()
        .find_map(|p| op.strip_prefix(p));
    let cut = op
        .strip_prefix('%')
        .is_some_and(|p| !p.contains(['/', '*', '?', '[']));
    let (value, split) = match bound {
        Bound::Values(v) => (Some(v[pick].0.clone()), v[pick].1.clone()),
        Bound::Unset(v, s) => (Some(v.clone()), s.clone()),
        Bound::Straight(at, unset, s) if last_before(at, r.start).is_none() => {
            (Some(unset.clone()), s.clone())
        }
        _ => (None, Split::No),
    };
    let name = match bound {
        Bound::Assigned(_) => format!("__v_{}", r.name),
        Bound::Straight(at, _, _) => {
            format!("__s{}_{}", last_before(at, r.start).unwrap_or(0), r.name)
        }
        _ => r.name.clone(),
    };
    let new = match (bound, value) {
        (Bound::Unknown, _) => UNREAD.to_owned(),
        (_, Some(v)) if v.is_empty() => default.map_or_else(
            || {
                if plain || cut {
                    String::new()
                } else {
                    UNREAD.to_owned()
                }
            },
            |d| strip_quote_chars(d).to_owned(),
        ),
        _ if !plain && !cut && default.is_none() => UNREAD.to_owned(),
        (_, Some(v)) if cut => v
            .rsplit_once('/')
            .map_or_else(|| UNREAD.to_owned(), |(d, _)| format!("{d}/{UNREAD}")),
        (_, Some(v)) => v,
        _ if cut => format!("$(dirname ${{{name}}})/{UNREAD}"),
        (Bound::Kept, _) if op.is_empty() => return None,
        // a default kept for the walk to judge by the value it holds (467 T19): dropping it read `D=; echo x > ${D:-<mirror>/x}/f`
        // as `/f`, where bash writes the mirror's `x/f`; `substituted` takes it as bash does
        _ if default.is_some() => format!("${{{name}{op}}}"),
        _ => format!("${{{name}}}"),
    };
    let split = match split {
        Split::Glob(_) | Split::May => split,
        Split::No if new.contains(UNREAD) => Split::May,
        Split::No => Split::No,
    };
    let new = if r.quoted || new.is_empty() {
        new
    } else {
        new + &mark(&split)
    };
    (new != text[r.start..r.end]).then_some(new)
}

/// The command's text once a binding: each many-valued name it reads at one of its values (every combination, up to
/// `MAX_BINDINGS`; a lone one's, up to `MAX_VALUES`), each straight-line assignment apart, each name no one assigns empty, each it
/// cannot know `UNREAD`. One text where nothing it reads is many-valued.
pub(super) fn bound_texts(text: &str) -> Vec<String> {
    let read = reads(text);
    if read.is_empty() {
        return vec![text.to_owned()];
    }
    let mut bound = bindings(text, &read);
    let mut many: Vec<(String, usize)> = Vec::new();
    for r in &read {
        let size = match &bound[&r.name] {
            Bound::Values(v) => v.len(),
            Bound::Assigned(a) => a.len(),
            _ => continue,
        };
        if !many.iter().any(|(n, _)| *n == r.name) {
            many.push((r.name.clone(), size));
        }
    }
    // the command's one many-valued name is read at each of its values, up to MAX_VALUES (451 T91)
    let cap = if many.len() == 1 {
        MAX_VALUES
    } else {
        MAX_BINDINGS
    };
    let mut radix: Vec<(String, usize)> = Vec::new();
    for (n, size) in many {
        if radix.iter().map(|(_, s)| s).product::<usize>() * size > cap {
            bound.insert(n, Bound::Unknown);
        } else {
            radix.push((n, size));
        }
    }
    // each straight-line assignment renamed apart, the same in every binding
    let apart: Vec<(usize, usize, String)> = bound
        .iter()
        .filter_map(|(n, b)| match b {
            Bound::Straight(at, _, _) => Some(
                at.iter()
                    .enumerate()
                    .map(move |(k, (s, _))| (*s, s + n.len(), format!("__s{k}_{n}"))),
            ),
            _ => None,
        })
        .flatten()
        .collect();
    let total: usize = radix.iter().map(|(_, s)| s).product();
    (0..total)
        .map(|mut k| {
            let mut pick = HashMap::new();
            for (n, s) in &radix {
                pick.insert(n.as_str(), k % s);
                k /= s;
            }
            let mut edits: Vec<(usize, usize, String)> = read
                .iter()
                .filter_map(|r| {
                    let p = pick.get(r.name.as_str()).copied().unwrap_or(0);
                    replaced(r, &bound[&r.name], p, text).map(|new| (r.start, r.end, new))
                })
                .collect();
            for (n, p) in &pick {
                if let Bound::Assigned(at) = &bound[*n] {
                    edits.push((at[*p], name_end(text, at[*p], n), format!("__v_{n}")));
                }
            }
            edits.extend(apart.iter().cloned());
            edits.sort_by_key(|e| e.0);
            let mut out = String::with_capacity(text.len());
            let mut from = 0;
            for (s, e, new) in edits {
                out.push_str(&text[from..s]);
                out.push_str(&new);
                from = e;
            }
            out.push_str(&text[from..]);
            out
        })
        .collect()
}

/// Where `$(dirname X)` or `$(basename X [SUFFIX])` lands, X known whole (451 T79's second round: `mkdir -p $(dirname $F)` with F a
/// scratch path, bx#31033, #33626 and #55610, was read as nothing known); None for any other text or an X the walk cannot resolve.
pub(super) fn dir_base(inner: &str, env: &Env, home: &str) -> Option<String> {
    let words: Vec<&str> = inner.split_whitespace().collect();
    let base_of = match *words.first()? {
        "dirname" => false,
        "basename" => true,
        _ => return None,
    };
    if words.len() > 2 + usize::from(base_of) || words[1..].iter().any(|w| w.starts_with('-')) {
        return None;
    }
    let x = expand(strip_quote_chars(words.get(1)?), env, home).filter(|x| !x.is_empty())?;
    let t = x.trim_end_matches('/');
    if t.is_empty() {
        return Some("/".to_owned()); // `dirname /` and `basename /` alike
    }
    let (dir, base) = match t.rfind('/') {
        Some(k) => (if k == 0 { "/" } else { &t[..k] }, &t[k + 1..]),
        None => (".", t),
    };
    if !base_of {
        return Some(dir.to_owned());
    }
    let suffix = words.get(2).map_or("", |s| strip_quote_chars(s));
    Some(
        base.strip_suffix(suffix)
            .filter(|b| !b.is_empty())
            .unwrap_or(base)
            .to_owned(),
    )
}

#[cfg(test)]
mod tests;
