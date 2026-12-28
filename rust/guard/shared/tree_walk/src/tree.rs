// Where a command's writes land: the effective directory walked through the command's own `cd`s, variables and subshells, every write
// classified by where it lands - the mirror, a clone or elsewhere - and a write that lands in the mirror by where the shell stands
// rewritten into the session's clone, the rewrite judged again so that it never returns a command it would refuse.

use std::collections::HashMap;

use fancy_regex::{Captures, Regex};

use l7r_text::regex::Lazy;
use l7r_text::room::Room;
use l7r_text::shape::strip_heredocs;

mod bind;
mod carried;
mod cdpath;
mod class;
mod git;
mod git_run;
mod make_dir;
mod marks;
mod moves;
mod posix;
pub mod program;
mod py_c;
mod python;
mod quoted;
mod redirect;
mod settled;
mod split;
mod step;
mod steps;
mod unsure;
mod verdict;
pub mod written;

pub use carried::fed_by;
pub use class::classify;
use class::{class_under, TREE_DIRS};
pub use git::{git_valued, git_writes_a_file};
pub use git_run::GitRun;
use git_run::Runs;
pub use marks::glob_is;
pub use posix::normpath;
use posix::{join, relpath};
pub use py_c::files::changes_files;
use python::{
    carry_heredocs, program_of, program_reads, python_c, stdin_dash, with_argv, Judge, Program,
    Stdin, HEREDOC_WORD, PYTHON,
};
use quoted::{assigned_word, blanked, quotes_to_paths, strip_quote_chars, unheld};
use redirect::{no_file_out, redirects};
pub use settled::settled_words;
use split::{segments, Piece};
use step::{cd_step, run_program};
pub use steps::{printed, steps, uncommented, Step};
pub use verdict::{context_line, explain, judge, Verdict};
#[cfg(test)]
use {
    python::PYTHON_C_BEFORE,
    quoted::{held, nested_spans, plain_quote_body},
};

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("a guard's own pattern: {e}"))
}

const FILE_TOOLS_ALL: [&str; 12] = [
    "vim", "vi", "nano", "emacs", "tee", "touch", "mkdir", "rmdir", "rm", "mv", "chmod", "chown",
];
// The tools whose last argument is what they write.
const FILE_TOOLS_LAST: [&str; 4] = ["cp", "ln", "install", "rsync"];

// Each pattern of the walk is built only for a text that could match it (`Lazy`): its gate is a literal every match holds.
// `ASSIGN` is an assignment at a command's start, a loop's, an `if`'s and a function's body's too, behind `export`, `local`,
// `declare`, `typeset` or `readonly` alike. It should also ask that no `$` stands before its `{` and that `do`, `then` and `else` are
// whole words, but a lookaround or a word boundary would put it on fancy-regex's slow backtracking machine instead of the regex
// crate's automaton, so `assignments` asks both of each match (`tests/looks.rs` holds the two equal).
static ASSIGN: Lazy = Lazy::new(
    |t| t.contains('='),
    || {
        re(
            r#"(?:^|[;&|\n(]|\{|(?:do|then|else)\s)\s*(?:(?:export|local|declare|typeset|readonly)\s+(?:-\w+\s+)*)?([A-Za-z_]\w*)=(?:"([^"\n]*)"|'([^'\n]*)'|([^\s;&|)]*))"#,
        )
    },
);

// Each assignment of `text`, in order: the leftmost match of `ASSIGN` from where the last ended. A match that the look before its
// start refuses is tried again a character on (its first character is a `{`, `d`, `t` or `e`, one byte).
pub(super) fn assignments(text: &str) -> impl Iterator<Item = Captures<'_>> {
    let r = ASSIGN.on(text);
    let mut at = 0;
    std::iter::from_fn(move || {
        while let Some(c) = r?.captures_from_pos(text, at).ok().flatten() {
            let whole = c.get(0).map_or(text.len()..text.len(), |m| m.range());
            if look_refuses(text, whole.start, true) {
                at = whole.start + 1;
                continue;
            }
            at = whole.end;
            return Some(c);
        }
        None
    })
}

// Whether what stands before a match's start refuses it, for a pattern that opens with a separator, a `{` or a `do`, `then` or
// `else`, told apart by the match's first character: a word is refused behind a word character, as `\b` would, and with `brace` a
// `{` is refused behind a `$`, as `(?<!\$)` would. The text's first character has nothing before it, so nothing refuses there.
pub(super) fn look_refuses(text: &str, start: usize, brace: bool) -> bool {
    let before = text[..start].chars().next_back();
    match text.as_bytes().get(start) {
        Some(b'{') => brace && before == Some('$'),
        Some(b'd' | b't' | b'e') => before.is_some_and(is_word),
        _ => false,
    }
}

// A word character as a pattern's `\w` and `\b` read it - Unicode's, so `é` and a combining mark are and `²` is not.
pub(super) fn is_word(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_alphanumeric() || c == '_'
    } else {
        WORD.is_match(c.encode_utf8(&mut [0; 4]))
    }
}
// A word character beyond ASCII. It has no gate: `is_word` hands it a single character, so there is nothing to spare.
static WORD: Lazy = Lazy::new(|_| true, || re(r"^\w$"));
// A read: `${NAME}`, `$NAME` or `${NAME<op>WORD}` with a default op `-`, `:-`, `=`, `:=` (groups 3 to 5). Its word is one the walk
// holds whole, with no brace, `$` or backquote, since a nested read is resolved by the pass before.
static VAR: Lazy = Lazy::new(
    |t| t.contains('$'),
    || re(r"\$\{(\w+)\}|\$(\w+)|\$\{(\w+)(:?[-=])([^{}$`]*)\}"),
);
// A `\` and the newline after it, which bash drops so the line goes on, past an even run of `\` before it: an escaped backslash,
// after which the newline ends the command. Unread, `cp /tmp/a \` and the mirror's `b` on the next line are two commands, and the
// write of `b` is unseen. That no `\` precedes the match is read by `joined`, so the pattern stays on the regex crate's automaton.
static CONTINUED: Lazy = Lazy::new(|t| t.contains("\\\n"), || re(r"((?:\\\\)*)\\\n"));
// An assignment's value that is a `$(mktemp ...)` (or backquoted), its arguments the capture. That `mktemp` ends its word is read by
// `mktemp_call`, so the pattern stays on the regex crate's automaton.
static MKTEMP: Lazy = Lazy::new(
    |t| t.contains("mktemp"),
    || re(r#"^["']?(?:\$\(|`)\s*mktemp([^()`\n]*?)\s*(?:\)|`)"#),
);

// The `$(mktemp ...)` a value opens with, or None where a word character follows `mktemp`. The pattern can match at one place only,
// so a refused match needs no second try.
fn mktemp_call(value: &str) -> Option<Captures<'_>> {
    let c = MKTEMP.captures(value)?;
    let after = c.get(1).and_then(|m| value[m.start()..].chars().next());
    (!after.is_some_and(is_word)).then_some(c)
}
// An assignment's value that is a `$(dirname ...)` or `$(basename ...)`, its text the capture.
static DIR_BASE: Lazy = Lazy::new(
    |t| t.contains("dirname") || t.contains("basename"),
    || re(r#"^["']?(?:\$\(|`)\s*((?:dirname|basename)\s[^()`\n]*?)\s*(?:\)|`)"#),
);
static FUNCTION_DEF: Lazy = Lazy::new(|t| t.contains('('), || re(r"^\s*[\w-]+\s*\(\s*\)"));
static ASSIGNMENT_WORD: Lazy = Lazy::new(|t| t.contains('='), || re(r"^[A-Za-z_]\w*="));
// A chmod mode: octal, or symbolic clauses (`u+x`, `go-w,a+r`, `-x`). It has no gate: only a chmod's words reach it.
static CHMOD_MODE: Lazy = Lazy::new(
    |_| true,
    || re(r"^(?:[0-7]{1,4}|[ugoa]*[-+=][rwxXstugo]*(?:,[ugoa]*[-+=][rwxXstugo]*)*)$"),
);
// A command whose heredoc bodies are carried out (`carry_heredocs`) as the walk splits it.
fn sanitize(carried: &str, programs: Vec<Program>) -> (String, Vec<Program>) {
    let (text, programs) = quotes_to_paths(carried, programs);
    // after the heredoc bodies and the quoted strings are out of the text, so a `\` at the end of a body's line is the body's
    let text = joined(&text);
    (no_file_out(&text), programs)
}

// The text with each `\`-continued line joined to the next, as bash reads it: each match of `CONTINUED` with no `\` before it gives
// way to its run of escaped backslashes, and one with a `\` before it is tried again a character on.
fn joined(text: &str) -> String {
    let Some(r) = CONTINUED.on(text) else {
        return text.to_owned();
    };
    let (mut out, mut from, mut at) = (String::new(), 0, 0);
    while let Some(c) = r.captures_from_pos(text, at).ok().flatten() {
        let whole = c.get(0).map_or(text.len()..text.len(), |m| m.range());
        if text[..whole.start].ends_with('\\') {
            at = whole.start + 1;
            continue;
        }
        out.push_str(&text[from..whole.start]);
        out.push_str(c.get(1).map_or("", |m| m.as_str()));
        (from, at) = (whole.end, whole.end);
    }
    out + &text[from..]
}

type Env = HashMap<String, String>;

// Where `mktemp` with these arguments makes its file or directory, as coreutils does it: in the temp directory - `$TMPDIR`, the
// command's own or the process's, else `/tmp` - or in the one `-p DIR` or `--tmpdir=DIR` names (`-t` prefers `$TMPDIR` to `-p`); a
// template given without `-p`, `-t` or `--tmpdir`, bare or with a directory, is itself the path. None where that path is relative: it
// lands where the shell stands as mktemp runs, which the reading of an assignment does not know.
fn mktemp_place(args: &str, env: &Env, home: &str) -> Option<String> {
    let mut words = args.split_whitespace().map(strip_quote_chars);
    let (mut dir, mut tmpdir, mut t_flag, mut template) = (None, false, false, None);
    while let Some(w) = words.next() {
        if let Some(d) = w.strip_prefix("--tmpdir=") {
            (dir, tmpdir) = (Some(d), true);
        } else if w == "--tmpdir" {
            tmpdir = true;
        } else if w.starts_with("--") {
        } else if let Some(cluster) = w.strip_prefix('-').filter(|c| !c.is_empty()) {
            t_flag |= cluster.contains('t');
            if let Some(k) = cluster.find('p') {
                let glued = &cluster[k + 1..];
                dir = if glued.is_empty() {
                    words.next()
                } else {
                    Some(glued)
                };
                tmpdir = true;
            }
        } else {
            template = Some(w);
        }
    }
    let temp = env
        .get("TMPDIR")
        .cloned()
        .or_else(|| l7r_text::env::opt("TMPDIR"))
        .filter(|d| !d.is_empty());
    let dir = dir.map(str::to_owned);
    let base = if t_flag { temp.or(dir) } else { dir.or(temp) };
    let place = match template {
        Some(t) if !tmpdir && !t_flag => t.to_owned(),
        t => join(
            &base.unwrap_or_else(|| "/tmp".to_owned()),
            t.unwrap_or("tmp.XXXXXXXXXX"),
        ),
    };
    expand(&place, env, home)
        .filter(|p| p.starts_with('/'))
        .map(|p| normpath(&p))
}

// A token with its variables and `~` substituted, or None where something in it cannot be.
fn expand(token: &str, env: &Env, home: &str) -> Option<String> {
    let token = substituted(token, env, home);
    (!token.contains('$') && !token.contains('`')).then_some(token)
}

// A token with every variable the command sets, and `~`, substituted; the rest left as written.
fn substituted(token: &str, env: &Env, home: &str) -> String {
    let word = unheld(token);
    let word = marks::unmarked(&word); // drops the split marks of a bare read, which only `py_c` reads
    let token: &str = &word;
    let mut token = token
        .strip_prefix('~')
        .map_or_else(|| token.to_owned(), |rest| format!("{home}{rest}"));
    let mut room = Room::default();
    for _ in 0..6 {
        if !token.contains('$') {
            break;
        }
        token = VAR
            .replace_all(&token, |c: &Captures| {
                let read = c.get(0).map_or("", |m| m.as_str());
                // every reading of VAR names its variable in group 1, 2 or 3
                let name = c.get(1).or_else(|| c.get(2)).or_else(|| c.get(3));
                let Some(value) = name.and_then(|n| env.get(n.as_str())) else {
                    return read.to_owned();
                };
                // a default: `:-` and `:=` take it for an empty value, `-` and `=` only for an unset one, as bash does
                match (c.get(4), c.get(5)) {
                    (Some(op), Some(word)) if value.is_empty() && op.as_str().starts_with(':') => {
                        strip_quote_chars(word.as_str()).to_owned()
                    }
                    _ if room.fits(value.len()) => value.clone(),
                    _ => read.to_owned(),
                }
            })
            .into_owned();
    }
    token
}

// What the walk knows of a place it cannot resolve, for `settled`; a resolved place carries `Shell`, which is never read.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Known {
    // Its word is whole and relative: only where the shell stands is unknown (after a `cd` the walk cannot read).
    Shell,
    // The start of it, absolute, up to the first part the walk cannot read: `$R/out.$n` with `R=/tmp/r` is `/tmp/r/out.`.
    Under(String),
    // Nothing: its word begins with what the walk cannot read (`$X/b`, a loop's variable, `$(dirname $F)`).
    Nothing,
}

// What the walk knows of a write word it cannot resolve: its part before the first variable the command does not set, a relative
// one resolved where the shell stands.
fn known_place(token: &str, env: &Env, home: &str, eff: Option<&str>) -> Known {
    let word = substituted(strip_quote_chars(token), env, home);
    let Some(cut) = word.find(['$', '`']) else {
        return Known::Shell;
    };
    let literal = &word[..cut];
    if literal.is_empty() {
        return Known::Nothing;
    }
    let (dir, partial) = literal.rsplit_once('/').map_or((".", literal), |(d, p)| {
        (if d.is_empty() { "/" } else { d }, p)
    });
    match resolve(dir, env, home, eff) {
        Some(d) if d == "/" => Known::Under(format!("/{partial}")),
        Some(d) => Known::Under(format!("{d}/{partial}")),
        None => Known::Shell,
    }
}

// The one rule for a place the walk cannot resolve, the same for every tool, a redirect's, a `cp`'s and a git form's alike: what the
// walk knows of it decides. A place it knows the start of lies where that start does. One it knows nothing of - a word led by a
// substitution it cannot run, a name read from input, a start the mirror lies under (`/$X`) - is the mirror's where the shell was last
// known to be in the mirror, and elsewhere otherwise, in a clone too. Read as never the mirror's, it would be a way past the guards:
// `cd $(somewhere) && git commit`, or `R=$(git rev-parse --show-toplevel); echo x > $R/f` standing in the mirror. What can be read
// from the text is resolved before this rule is needed (`bind`: a loop's values, a name no one assigns read as empty, `$(dirname X)`).
// PROCESS: SESSION_WRITES_IN_OWN_TREE.unknown_last_known
fn settled(path: Option<&str>, known: &Known, hint: &'static str, main: &str) -> &'static str {
    let last_known = if hint == "main" { "main" } else { "elsewhere" };
    match (classify(path, main), known) {
        ("unknown", Known::Under(start)) => class_under(start, main).unwrap_or(last_known),
        ("unknown", _) => last_known,
        (class, _) => class,
    }
}

// The start of a write the walk cannot place, absolute, up to the first part it cannot read, dots standing for the rest:
// `/tmp/f-...`. None for a placed write, and where nothing is known of the word or only its `/`.
fn begins(path: Option<&str>, known: &Known) -> Option<String> {
    match (path, known) {
        (None, Known::Under(start)) if start != "/" => Some(format!("{start}...")),
        _ => None,
    }
}

// Where a `cd` leaves the shell, for the hint: the class of the place it resolves to, else of the start the walk knows, or None where
// nothing is known, which leaves the hint where the shell was last known.
fn cd_class(eff: Option<&str>, known: Option<Known>, main: &str) -> Option<&'static str> {
    match (eff, known) {
        (Some(_), _) => Some(classify(eff, main)),
        (None, Some(Known::Under(start))) => class_under(&start, main),
        _ => None,
    }
}

// `NAME=value` assignments at command positions, resolved through each other in order.
fn env_from(cmd: &str, start: Option<&str>, home: &str) -> Env {
    // `OLDPWD` is unset in the Bash tool's shell until a `cd` sets it, which the walk does
    let mut env = Env::from([
        ("HOME".to_owned(), home.to_owned()),
        ("OLDPWD".to_owned(), String::new()),
    ]);
    // the environment's `CDPATH`, which a `cd` reads as the command's own; an assignment below overrides it
    if let Some(cdpath) = l7r_text::env::opt("CDPATH") {
        env.insert("CDPATH".to_owned(), cdpath);
    }
    if let Some(c) = start {
        env.insert("PWD".to_owned(), c.to_owned());
    }
    // the heredoc pattern is built only where a heredoc could open: every match of it holds `<<`
    let text = joined(&if cmd.contains("<<") {
        strip_heredocs(cmd)
    } else {
        cmd.to_owned()
    });
    for c in assignments(&text) {
        let Some(named) = c.get(1) else { continue };
        // the shell's word from the `=` on, its quoted parts held as the walk holds them, so a quoted blank does not cut it
        let value = assigned_word(&text[named.end() + 1..]);
        // a `$(mktemp ...)` is the place mktemp makes: unread, `T=$(mktemp -d); git clone -q . $T/clone` standing in the mirror
        // would be a write of the mirror
        let made = mktemp_call(&text[named.end() + 1..])
            .and_then(|k| mktemp_place(k.get(1).map_or("", |m| m.as_str()), &env, home))
            .or_else(|| {
                DIR_BASE
                    .captures(&text[named.end() + 1..])
                    .and_then(|k| bind::dir_base(k.get(1).map_or("", |m| m.as_str()), &env, home))
            });
        let expanded = made.unwrap_or_else(|| {
            expand(&value, &env, home).unwrap_or_else(|| unheld(&value).into_owned())
        });
        env.insert(named.as_str().to_owned(), expanded);
    }
    env
}

// Each `$(mktemp ...)`, `$(dirname ...)` or `$(basename ...)` that stands inside a word, its place under the name of the
// `$__sub_<n>__` that stands for it.
fn mktemp_words(env: &mut Env, subs: &[String], home: &str) {
    for (n, sub) in subs.iter().enumerate() {
        let args = sub
            .trim_start()
            .strip_prefix("mktemp")
            .filter(|a| a.is_empty() || a.starts_with(char::is_whitespace));
        let place = args.map_or_else(
            || bind::dir_base(sub, env, home),
            |a| mktemp_place(a, env, home),
        );
        if let Some(place) = place {
            env.insert(format!("__sub_{n}__"), place);
        }
    }
}

// A path token as an absolute, normalized path, or None where it cannot be known.
fn resolve(token: &str, env: &Env, home: &str, effective: Option<&str>) -> Option<String> {
    let expanded = expand(strip_quote_chars(token), env, home).filter(|e| !e.is_empty())?;
    if expanded.starts_with('/') {
        return Some(normpath(&expanded));
    }
    effective.map(|e| normpath(&join(e, &expanded)))
}

// The segment's words with leading wrappers and `VAR=value` prefixes removed.
fn words(seg: &str) -> Vec<&str> {
    let mut toks: Vec<&str> = seg.split_whitespace().collect();
    while let Some(t) = toks.first() {
        // a loop's, an `if`'s or a `while`'s keyword leads its body's command (`bind::KEYWORDS`)
        // a wrapper spelled by its path is the wrapper (`/usr/bin/env git`)
        let name = l7r_text::spelled::name_of(t);
        if l7r_text::spelled::lookup(name, toks.get(1).copied()) {
            break;
        }
        // `xargs` too, past its options (`xargs -0 git add --`), and `flock` past its lock file
        if l7r_text::spelled::WRAPPERS.contains(&name) {
            // with its own options (`env -i git`, `sudo -u x git`), and `timeout`'s duration
            let own = 1 + l7r_text::spelled::own_words(name, &toks[1..]);
            toks.drain(..own);
        } else if ASSIGNMENT_WORD.is_match(t) || bind::KEYWORDS.contains(t) {
            toks.remove(0);
        } else {
            break;
        }
    }
    toks
}

// A write's target, whether the command named it (`named`) or it lands where the shell stands (`shell`), and what the walk knows of a
// target it cannot resolve.
type Write = (Option<String>, &'static str, Known);

// The paths a file tool writes: `sed`'s files past its script, the last argument of a copy, else every argument.
fn tool_paths<'a>(tool: &str, toks: &[&'a str]) -> Vec<&'a str> {
    let blank = |t: &str| matches!(t, "''" | "\"\"");
    // a redirect's words are the redirect's (`redirects` reads them), no file of the tool's: an operator, with its target the next
    // word where the operator stands alone (`tee -a a >> b` writes no file named `>>`)
    let mut target_next = false;
    let args: Vec<&str> = toks[1..]
        .iter()
        .copied()
        .filter(|t| {
            if std::mem::replace(&mut target_next, false) {
                return false;
            }
            let op = t.trim_start_matches(|c: char| c.is_ascii_digit());
            let op = op.strip_prefix('&').unwrap_or(op);
            let rest = op
                .strip_prefix(">>")
                .or_else(|| op.strip_prefix(">|"))
                .or_else(|| op.strip_prefix('>'))
                .or_else(|| op.strip_prefix('<').filter(|r| !r.starts_with('<')));
            match rest {
                Some("") => {
                    target_next = true;
                    false
                }
                Some(_) => false,
                None => *t != "--" && !t.contains("<<"),
            }
        })
        .collect();
    if tool == "sed" {
        let (mut keep, mut skip_next) = (Vec::new(), false);
        let mut script_seen = args.contains(&"-e") || args.contains(&"--expression");
        // a quoted script that held a space or a shell character reaches here as one held word. It is still the script, or the
        // argument of -e: dropped before this loop, it would make the file the script
        for t in args {
            if skip_next {
                skip_next = false;
            } else if matches!(t, "-e" | "--expression" | "-f" | "--file") {
                skip_next = true;
            } else if t.starts_with('-') {
            } else if !script_seen {
                script_seen = true; // the first bare argument is the sed script, not a file
            } else if !blank(t) {
                keep.push(t);
            }
        }
        return keep;
    }
    // `chmod`'s mode and `chown`'s owner are its first operand, not a file, unless `--reference` stands for it; a mode may lead with
    // `-` (`chmod -x F`), which no option of chmod's spells
    let mut args = args;
    if matches!(tool, "chmod" | "chown") && !args.iter().any(|t| t.starts_with("--reference")) {
        if let Some(k) = args
            .iter()
            .position(|t| !t.starts_with('-') || (tool == "chmod" && CHMOD_MODE.is_match(t)))
        {
            args.remove(k);
        }
    }
    // `truncate -s 0 F` and `-r REF F` empty or resize F: the size and the reference file are its options' values, not files written.
    // So are the values of `touch -d DATE`, `-t STAMP` and `-r REF`
    let mut value_next = false;
    let args: Vec<&str> = args
        .into_iter()
        .filter(|t| {
            let value = std::mem::replace(
                &mut value_next,
                (tool == "truncate" && matches!(*t, "-s" | "-r"))
                    || (tool == "touch" && matches!(*t, "-d" | "-t" | "-r")),
            );
            !value && !t.starts_with('-') && !blank(t)
        })
        .collect();
    if FILE_TOOLS_LAST.contains(&tool) {
        return args.last().copied().into_iter().collect();
    }
    args
}

fn path_write(p: &str, env: &Env, home: &str, eff: Option<&str>) -> Write {
    let bare = strip_quote_chars(p);
    match expand(bare, env, home) {
        Some(e) if e.starts_with('/') => (Some(normpath(&e)), "named", Known::Shell),
        // a word whose known part is absolute names its place, a variable the command sets included (`$R/out.$n`)
        None => (
            None,
            if substituted(bare, env, home).starts_with('/') {
                "named"
            } else {
                "shell"
            },
            known_place(bare, env, home, eff),
        ),
        Some(_) => (resolve(bare, env, home, eff), "shell", Known::Shell),
    }
}

// Whether a perl switch cluster edits in place (`-i`, `-pi`, `-i.bak`, `-pi.orig`): the switches before its `i` take no argument, so
// `-Ilib` (an include path) and `-Mstrict` (a module) are not one.
fn perl_in_place(token: &str) -> bool {
    let Some(cluster) = token.strip_prefix('-').filter(|c| !c.starts_with('-')) else {
        return false;
    };
    cluster
        .trim_start_matches(|c| "pnlaswWtTcuU0".contains(c))
        .starts_with('i')
}

// Whether a sed option edits in place, alone or in a cluster (`-i`, `-i.bak`, `-Ei`, `-ni`, `--in-place=.bak`): the switches before
// its `i` take no argument, so `-ei` (a script) is not one.
fn sed_in_place(token: &str) -> bool {
    token.starts_with("--in-place")
        || token.strip_prefix('-').is_some_and(|c| {
            c.trim_start_matches(|c| "nErsuz".contains(c))
                .starts_with('i')
        })
}

// Every write in one segment.
fn writes_in(
    seg: &str,
    programs: &[Program],
    env: &Env,
    home: &str,
    eff: Option<&str>,
) -> Vec<Write> {
    let mut found_writes = Vec::new();
    let toks = words(seg);
    if let Some(head) = toks.first() {
        // the program by its name, however the command spells it: read by its bare word alone, `/usr/bin/git worktree add` and
        // `\git checkout` would pass every guard
        let base = l7r_text::spelled::name_of(head);
        if base == "git" {
            found_writes.extend(git::git_write(&toks, env, home, eff));
        } else if base == "make" {
            // where its own `-C`s put it
            found_writes.push(make_dir::make_place(&toks, env, home, eff));
        } else if let Some(at) = python_c(&toks).filter(|_| PYTHON.is_match(base)) {
            // a program that only reads stays in the walk marked "read": no guard's verdict counts it as a write, but the guards that
            // read a walk's targets for where a command lands (house style, gm-tree) still see it. `walk` makes it a write again beside
            // a stdin program it cannot read
            let how = if program_reads(toks.get(at + 1), programs, eff) {
                "read"
            } else {
                "shell"
            };
            // a program writing only through `sys.argv` reads where it stands and writes each word it names
            let placed = (how == "shell")
                .then(|| py_c::argv_places(&toks, at, programs, env, home, eff))
                .flatten();
            let how = if placed.is_some() { "read" } else { how };
            found_writes.push((eff.map(str::to_owned), how, Known::Shell));
            found_writes.extend(placed.into_iter().flatten());
        } else if (base == "sed" && toks[1..].iter().any(|t| sed_in_place(t)))
            || (base == "perl" && toks[1..].iter().any(|t| perl_in_place(t)))
        {
            found_writes.extend(
                tool_paths("sed", &toks)
                    .into_iter()
                    .map(|p| path_write(p, env, home, eff)),
            );
        } else if base == "dd" {
            // `dd of=F` writes F, named in its operand
            found_writes.extend(
                toks[1..]
                    .iter()
                    .filter_map(|t| t.strip_prefix("of="))
                    .map(|p| path_write(p, env, home, eff)),
            );
        } else if FILE_TOOLS_ALL.contains(&base)
            || FILE_TOOLS_LAST.contains(&base)
            || base == "truncate"
        {
            found_writes.extend(
                tool_paths(base, &toks)
                    .into_iter()
                    .map(|p| path_write(p, env, home, eff)),
            );
        }
    }
    for target in redirects(seg) {
        found_writes.push(path_write(target, env, home, eff));
    }
    found_writes
}

// One write found by the walk: where it lands, its class, how it was reached, the segment it is in, and the Python program it
// comes from (a `-c` program, one run from stdin or, in `walk_scripts`, a script file's text, in which make-only reads the files a
// writer names), None for any other write. `head` is the segment from its command on (`command_head`): `segment` is cut at 120
// characters, and a command behind long `VAR=value` prefixes is lost from it.
#[derive(Debug, Clone)]
pub struct Target {
    pub path: Option<String>,
    pub class: &'static str,
    pub how: &'static str,
    pub segment: String,
    // The segment uncut: make-only pairs a statement's words with it, and the cut loses a long statement's last word, its path.
    // `segment` keeps the cut, which `readme_hooks`' `SEGMENT_KEPT` relies on.
    pub whole: String,
    pub program: Option<String>,
    pub head: String,
    // Whether a redirect (`> f`, `>> f`) is the write, not its program: the context cap's wrap-up band judges where a redirect
    // lands, while `make`'s own write where it stands is the stop point's.
    pub redirect: bool,
    // Where the shell stood as the segment ran, if known: the paths of a redirected `git diff` are read from there. A `cd`'s own
    // redirects carry none.
    pub at: Option<String>,
    // Where else the write lands, had a `cd` before it failed and the shell stood elsewhere (`unsure`).
    pub elsewhere: Vec<String>,
    // Where a write the walk cannot place begins (`begins`); `path` is None beside it.
    pub begun: Option<String>,
    // Whether it is where an `mv` puts what it moves, not a file it takes away (`moves`).
    pub into: bool,
}

#[derive(Debug, Clone)]
pub struct Walk {
    pub targets: Vec<Target>,
    pub final_dir: Option<String>,
    pub cd_into_main: bool,
    pub standing: &'static str,
    // Every git command, a reading one too, with the repository it lands in, in the command's order.
    pub gits: Vec<GitRun>,
}

// The effective directory through the command, and every write with where it lands, as the guards that read a walk's paths see it
// (house style and the builder pool among them). A Python program run from stdin is no target here: house style holds that what a
// program in a heredoc writes cannot be known, and leaves such a command alone.
#[must_use]
pub fn walk(cmd: &str, start: Option<&str>, main: &str, home: &str) -> Walk {
    walk_in(cmd, start, main, home, Judge::Plain)
}

// The walk as the guards that judge a write in a tree read it (main-tree, gm-tree and the coordinator's among them): a Python program
// run from stdin whose body can write is a write where the shell stands.
#[must_use]
pub fn walk_judged(cmd: &str, start: Option<&str>, main: &str, home: &str) -> Walk {
    walk_in(cmd, start, main, home, Judge::Stdin)
}

// The judged walk with a program run from a script file (`python3 <path>.py`) read as one run from stdin is. Its text is what the
// command's own `cat > <path> <<EOF` wrote before the run, else the file as it stands at the call. Make-only and gate-write's
// shell-write check read it.
#[must_use]
pub fn walk_scripts(cmd: &str, start: Option<&str>, main: &str, home: &str) -> Walk {
    walk_in(cmd, start, main, home, Judge::Scripts)
}

// The walk of each binding of the command's variables (`bind::bound_texts`), their writes together: a command is judged by every
// value its names take, so a write that lands in several places counts in each.
fn walk_in(cmd: &str, start: Option<&str>, main: &str, home: &str, judge: Judge) -> Walk {
    let mut programs = Vec::new();
    // a comment's words are no arguments: read as such, the last word of `cp a b # a note` is where the copy lands
    let carried = uncommented(&carry_heredocs(cmd, &mut programs));
    let mut texts = bind::bound_texts(&carried).into_iter().peekable();
    // a target shows its segment as the command holds it, which guards find in the command (`readme_hooks`), not as bound
    let shown = if texts.peek().is_some_and(|t| *t != carried) {
        let (text, _) = sanitize(&carried, programs.clone());
        seg_texts(&segments(&text, &mut Vec::new()))
    } else {
        Vec::new()
    };
    let first = texts.next().unwrap_or_default();
    let walk_of = |text: &str| walk_text(text, programs.clone(), &shown, start, main, home, judge);
    let mut walk = walk_of(&first);
    for text in texts {
        let more = walk_of(&text);
        for t in more.targets {
            if !walk.targets.iter().any(|w| {
                (&w.path, &w.begun, w.class, w.how, w.into)
                    == (&t.path, &t.begun, t.class, t.how, t.into)
            }) {
                walk.targets.push(t);
            }
        }
        for g in more.gits {
            if !walk.gits.contains(&g) {
                walk.gits.push(g);
            }
        }
        walk.cd_into_main |= more.cd_into_main;
        if walk.final_dir != more.final_dir {
            walk.final_dir = None;
        }
    }
    walk
}

// Where a `cd` moved the shell, for `$PWD` and `$OLDPWD` (`cd /tmp && echo x > $OLDPWD/f` writes where the shell stood); a place the
// walk cannot resolve is unknown.
fn moved(env: &mut Env, pwd: Option<String>, oldpwd: Option<String>) {
    for (name, place) in [("PWD", pwd), ("OLDPWD", oldpwd)] {
        env.insert(
            name.to_owned(),
            place.unwrap_or_else(|| bind::UNREAD.to_owned()),
        );
    }
}

// Every simple command `cmd` runs, as the walk splits it: heredoc bodies carried out and quoted strings stood in for, so neither a
// body's lines nor a quoted `make decide` is a command; the commands of a subshell and of a `$(...)` are among them. Each is its
// segment's text, its words as the walk reads them.
#[must_use]
pub fn commands(cmd: &str) -> Vec<String> {
    let mut programs = Vec::new();
    let carried = carry_heredocs(cmd, &mut programs);
    let (text, _) = sanitize(&carried, programs);
    seg_texts(&segments(&text, &mut Vec::new()))
}

// Each of [`commands`] with the command whose output a pipe feeds it straight in, where one does: `printf x | git ...` pairs the git
// with the `printf`; a command after `;` or `&&`, or fed by a subshell's output (`(...) | git ...`), has none.
#[must_use]
pub fn fed(cmd: &str) -> Vec<(String, Option<String>)> {
    let mut programs = Vec::new();
    let carried = carry_heredocs(cmd, &mut programs);
    let (text, _) = sanitize(&carried, programs);
    let pieces = segments(&text, &mut Vec::new());
    let mut out: Vec<(String, Option<String>)> = Vec::new();
    let mut prev: Option<&str> = None;
    for p in &pieces {
        match p {
            Piece::Seg(s, piped) => {
                out.push((s.clone(), prev.filter(|_| *piped).map(str::to_owned)));
                prev = Some(s);
            }
            Piece::Group(_) => {}
            _ => prev = None,
        }
    }
    out
}

// One of [`commands`] as its command wrote it, for a message: the quoted text its stand-ins hold shown again.
#[must_use]
pub fn shown(command: &str) -> String {
    quoted::shown(command)
}

fn seg_texts(pieces: &[Piece]) -> Vec<String> {
    pieces
        .iter()
        .filter_map(|p| match p {
            Piece::Seg(s, _) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

// Where a `cd` or `pushd` moves the shell, `$PWD` and `$OLDPWD` with it, and the class the hint takes where the walk knows it.
fn cd_to(
    toks: &[&str],
    env: &mut Env,
    home: &str,
    eff: Option<String>,
    main: &str,
) -> (Option<String>, Option<&'static str>) {
    let arg = match cdpath::word(toks) {
        // a `pushd -n`, or one bash refuses, leaves the shell, `$PWD` and `$OLDPWD` where they were
        cdpath::Arg::Stays => return (eff, None),
        cdpath::Arg::Word(t) => Some(t),
        cdpath::Arg::Home => None,
        // a place of the directory stack, which the walk does not keep: unplaced, read as a `cd -` is
        cdpath::Arg::Stack => Some("-"),
    };
    // a `CDPATH` the command sets or exports, else the environment's (`env_from`), takes the word as bash takes it
    let via = arg.filter(|t| *t != "-").map(|t| {
        let word = substituted(strip_quote_chars(t), env, home);
        cdpath::through(&word, env.get("CDPATH").map(String::as_str), eff.as_deref())
    });
    let known = match (&via, arg) {
        (Some(cdpath::Via::Unread), Some(t)) => Some(known_place(t, env, home, eff.as_deref())),
        _ => None,
    };
    let to = match (via, arg) {
        (_, None) => Some(home.to_owned()),
        (Some(cdpath::Via::To(to)), _) => Some(to),
        (Some(cdpath::Via::Unread), Some(t)) => resolve(t, env, home, eff.as_deref()),
        _ => None,
    };
    moved(env, to.clone(), eff);
    let class = cd_class(to.as_deref(), known, main);
    (to, class)
}

fn walk_text(
    carried: &str,
    programs: Vec<Program>,
    shown: &[String],
    start: Option<&str>,
    main: &str,
    home: &str,
    judge: Judge,
) -> Walk {
    let mut env = env_from(carried, start, home);
    let (text, programs) = sanitize(carried, programs);
    let mut subs = Vec::new();
    let pieces = segments(&text, &mut subs);
    let bound_segs = seg_texts(&pieces);
    let mut shown = Some(shown)
        .filter(|s| s.len() == bound_segs.len())
        .unwrap_or(&bound_segs)
        .iter();
    mktemp_words(&mut env, &subs, home);
    let mut eff: Option<String> = start.map(str::to_owned);
    let mut hint = classify(eff.as_deref(), main); // where the shell was last known to be
    let (mut stack, mut targets, mut cd_into_main) = (Vec::new(), Vec::new(), false);
    let (mut prev, mut unread, mut gits) = (None::<String>, false, Runs::of(carried, &programs));
    let mut written: Vec<(String, Program)> = Vec::new(); // the scripts the command's own heredocs write
    let mut unsure = unsure::Unsure::at(start); // where else the shell may stand, a `cd` failed
    for piece in pieces {
        let (seg, piped) = match piece {
            // a substitution's segments are no upstream of its word's command: the segment before it is
            Piece::Push | Piece::SubPush => {
                let feeds = matches!(piece, Piece::SubPush).then(|| prev.clone());
                let dirs = (env.get("PWD").cloned(), env.get("OLDPWD").cloned());
                stack.push((eff.clone(), hint, feeds, dirs, unsure.enter()));
                continue;
            }
            Piece::Pop | Piece::SubPop => {
                if let Some((e, h, feeds, (pwd, oldpwd), u)) = stack.pop() {
                    (eff, hint, unsure) = (e, h, u);
                    moved(&mut env, pwd, oldpwd);
                    match feeds {
                        Some(p) => prev = p,
                        None => unsure.subshell(),
                    }
                }
                continue;
            }
            // a brace group runs in the shell itself, so its opening and close save and restore nothing: a `cd` in it holds after it
            Piece::Sep(_) | Piece::Group(_) => {
                unsure.parted(&piece);
                continue;
            }
            Piece::Seg(s, piped) => (s, piped),
        };
        let upstream = prev.replace(seg.clone()).filter(|_| piped);
        let showing = shown.next().unwrap_or(&seg).clone();
        let toks = words(&seg);
        let elsewhere = unsure.places(eff.as_deref());
        bind::read_where_it_stands(&seg, &mut env, home);
        let at = (&mut eff, &mut hint, &mut cd_into_main);
        let moves = cd_step(
            (&seg, &toks),
            &mut env,
            (home, main),
            at,
            &mut targets,
            &showing,
        );
        unsure.ran((&seg, &toks), eff.as_deref(), piped);
        if moves {
            continue;
        }
        let at = eff.as_deref();
        let run = (seg.as_str(), &toks[..], upstream.as_deref());
        gits.ran(run, &programs, &env, (home, at));
        let mut writes = writes_in(&seg, &programs, &env, home, eff.as_deref());
        let own = writes.len();
        // the `-c` program's write is the segment's first, as `writes_in` finds it
        let mut program = c_program(&toks, &programs);
        // a Python program run from stdin is judged by the same reader as a `-c` program: a writer is a write where the shell
        // stands, and a read is no target. One the walk cannot read makes every `-c` read of the command a write where it stands,
        // since the program may be what writes
        let (stdin, script) = run_program(run, &programs, &mut written, &env, (home, at), judge);
        match stdin {
            Stdin::Unread => unread = true,
            Stdin::Program(q, body) if judge != Judge::Plain && !py_c::reads(&body, q, at) => {
                // one run from stdin writing only through `sys.argv` reads where it stands and writes each word past its `-` that it
                // names, as a `-c` program does; so does a script file's, each word past its path
                let after = |d: usize| toks.get(d + 1..).unwrap_or_default();
                let placed = stdin_dash(&toks)
                    .or(script)
                    .and_then(|d| py_c::stdin_argv_places(q, &body, after(d), &env, home, at));
                let how = if placed.is_some() { "read" } else { "shell" };
                let first = std::iter::once((eff.clone(), how, Known::Shell));
                writes.splice(0..0, first.chain(placed.into_iter().flatten()));
                program = Some(body);
            }
            Stdin::None | Stdin::Program(..) => {}
        }
        let first_redirect = writes.len() - redirects(&seg).len(); // `writes_in` puts them last
        let program = program.map(|b| with_argv(&b, &toks, &env, home, eff.as_deref())); // a root it takes from argv
        let placing = (first_redirect, program, eff.as_deref(), moves::into(&toks));
        place(&mut targets, writes, placing, &showing, hint, main);
        unsure::mark(&mut targets, own, &elsewhere, |at| {
            let found = writes_in(&seg, &programs, &env, home, Some(at));
            let lands = |(p, _, known): Write| begins(p.as_deref(), &known).or(p);
            found.into_iter().map(lands).collect()
        });
    }
    for t in targets.iter_mut().filter(|t| unread && t.how == "read") {
        t.how = "shell";
    }
    Walk {
        targets,
        final_dir: eff,
        cd_into_main,
        standing: classify(start, main),
        gits: gits.found,
    }
}

// The body of the `-c` program a Python segment runs, if it runs one.
fn c_program(toks: &[&str], programs: &[Program]) -> Option<String> {
    python_c(toks)
        .filter(|_| {
            toks.first()
                .is_some_and(|h| PYTHON.is_match(h.rsplit('/').next().unwrap_or(h)))
        })
        .and_then(|at| program_of(toks.get(at + 1), programs))
        .map(|(_, body)| body.clone())
}

// What `place` is told of a segment beside its writes: its first redirect, its program, where the shell stood, an `mv`'s destination.
type Placing<'a> = (usize, Option<String>, Option<&'a str>, Option<usize>);

// One segment's writes as the walk's targets, each classed from the hint where the shell was last known. The writes from
// `first_redirect` on are its redirects, and the first is its `-c` program's; a `cd`'s redirects are placed here too.
fn place(
    targets: &mut Vec<Target>,
    writes: Vec<Write>,
    (first_redirect, mut program, at, into): Placing,
    showing: &str,
    hint: &'static str,
    main: &str,
) {
    let blank = blanked(showing);
    let shown = HEREDOC_WORD.replace_all(bind::from_command(&blank), "<<BODY");
    for (k, (path, how, known)) in writes.into_iter().enumerate() {
        let class = settled(path.as_deref(), &known, hint, main);
        let begun = begins(path.as_deref(), &known);
        targets.push(Target {
            class,
            path,
            begun,
            how,
            segment: shown.chars().take(120).collect(),
            whole: shown.to_string(),
            program: if k == 0 { program.take() } else { None },
            head: command_head(&shown),
            redirect: k >= first_redirect,
            at: at.map(str::to_owned),
            elsewhere: Vec::new(),
            into: into == Some(k),
        });
    }
}

mod head;
pub use head::{command_head, realpath, HEAD_WRAPPERS};

#[cfg(test)]
mod tests;
