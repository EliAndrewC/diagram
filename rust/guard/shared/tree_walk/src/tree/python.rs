// The Python programs a command runs, as the walk carries and judges them: a `python3 -c` program and a heredoc's body carried out
// beside the command's text, the `-c` found past the interpreter's flags, and the program a Python segment runs from its stdin - its
// own heredoc or `< file`, or what a `cat` it is piped from prints - each judged by `py_c`.

use std::path::Path;

use fancy_regex::Captures;

use super::{program, py_c, re, resolve, words, Env};
use karo_text::regex::Lazy;
use karo_text::shape::{DELIMITER, DELIMITER_END, HEREDOC_LINE, HEREDOC_OPENS};

// Each pattern is built only for a text that could match it (`Lazy`): its gate is a literal every match holds.
// The interpreter's name, a minor version included (`python3.12`).
pub(super) static PYTHON: Lazy = Lazy::new(
    |t| t.starts_with("python"),
    || re(r"^python(?:3(?:\.\d+)?)?$"),
);
// Python's flags that take no argument, any of which may stand before `-c` or cluster with it (`-I -c`, `-Ic`).
const PY_FLAGS: &str = "bBdEhiIOPqRsSuvVx";
// The text before a quote that `python3 -c` runs, in the shape `writes_in` reads as one: the interpreter, then `-c`.
pub(super) static PYTHON_C_BEFORE: Lazy = Lazy::new(
    |t| t.contains("python"),
    || {
        re(&format!(
            r"(?:^|[\s;&|(])(?:[^\s;&|()]*/)?python(?:3(?:\.\d+)?)?(?:[ \t]+(?:-[{PY_FLAGS}]*[WX][ \t]*[^\s;&|()'\x22]+|-[{PY_FLAGS}]+))*[ \t]+-[{PY_FLAGS}]*c[ \t]+$"
        ))
    },
);
// The word a `python3 -c` program is carried as through the walk: its index among the walk's programs.
static PROGRAM: Lazy = Lazy::new(|t| t.starts_with("__py_c_"), || re(r"^__py_c_(\d+)__$"));
// A heredoc, `shape::strip_heredocs`'s pattern with the opener's quote and the body captured, so a body standing at the same span is
// carried out as a program: 1 the `-` of a `<<-`, 2 the quote before the
// delimiter, 3 the delimiter, 4 the opener's words after it, 5 the body.
static HEREDOC: Lazy = Lazy::new(
    |t| t.contains("<<"),
    || {
        re(&format!(
            r#"(?sm){HEREDOC_OPENS}[ \t]*(['"\\]?)({DELIMITER})['"]?([^\n\\]*(?:\\.[^\n\\]*)*)\n(.*?){HEREDOC_LINE}\3{DELIMITER_END}"#
        ))
    },
);
// The word a heredoc's body is carried as (`<<__py_h_<n>__`, its index among the walk's programs); a target's segment shows it as
// `<<BODY`.
pub(super) static HEREDOC_WORD: Lazy =
    Lazy::new(|t| t.contains("<<__py_h_"), || re(r"<<__py_h_(\d+)__"));

// A program the walk may judge - a `python3 -c` program or a heredoc's body: its quote (`'h'` an unquoted heredoc's, whose body
// the shell expands; `'\''` a quoted one's) and its body as the command line holds it.
pub(super) type Program = (char, String);

// The command with each heredoc's body carried out beside it, `<<__py_h_<n>__` and the opener's words standing in its place, so the
// Python program a heredoc feeds can be judged.
pub(super) fn carry_heredocs(cmd: &str, programs: &mut Vec<Program>) -> String {
    HEREDOC
        .replace_all(cmd, |c: &Captures| {
            let quoted = c.get(2).is_some_and(|m| !m.as_str().is_empty());
            let body = c.get(5).map_or("", |m| m.as_str()).to_owned();
            programs.push((if quoted { '\'' } else { 'h' }, body));
            let rest = c.get(4).map_or("", |m| m.as_str());
            format!(" <<__py_h_{}__ {rest}", programs.len() - 1)
        })
        .into_owned()
}

// The index of the `-c` that makes a Python command line run a program, past the flags before it (`python3 -I -W x -c`, `-Ic`); None
// where it runs a file, a module or stdin.
pub(super) fn python_c(toks: &[&str]) -> Option<usize> {
    let mut i = 1;
    while let Some(t) = toks.get(i) {
        let flags = t.strip_prefix('-').filter(|f| !f.starts_with('-'))?;
        let cluster = flags.trim_start_matches(|c| PY_FLAGS.contains(c));
        match cluster {
            "c" => return Some(i),
            "" if !flags.is_empty() => {}
            "W" | "X" => i += 1, // its argument the next word
            _ if cluster.starts_with(['W', 'X']) => {} // its argument glued on
            _ => return None,
        }
        i += 1;
    }
    None
}

// Whether a Python command line runs a program from its stdin - `python3 -`, `python3 <<BODY`, `python3 < p.py`, `| python3` -
// rather than a `-c` program, a module or a script.
fn python_stdin(toks: &[&str]) -> bool {
    let mut i = 1;
    while let Some(t) = toks.get(i) {
        if *t == "-" || t.starts_with('<') {
            return true;
        }
        let Some(flags) = t.strip_prefix('-').filter(|f| !f.starts_with('-')) else {
            return false; // a script, or a long option (`--version`)
        };
        let cluster = flags.trim_start_matches(|c| PY_FLAGS.contains(c));
        match cluster {
            "" => {}
            "W" | "X" => i += 1, // its argument the next word
            _ if cluster.starts_with(['W', 'X']) => {}
            _ => return false, // `-c`, `-m`
        }
        i += 1;
    }
    true
}

// The index of the `-` a Python command line runs its stdin program by, past the flags before it (`python3 -I - "$F"`): the words
// after it are the program's `sys.argv[1..]`. None where there is none (`python3 <<BODY`, whose argv is `['']`).
pub(super) fn stdin_dash(toks: &[&str]) -> Option<usize> {
    let mut i = 1;
    while let Some(t) = toks.get(i) {
        if *t == "-" {
            return Some(i);
        }
        let flags = t.strip_prefix('-').filter(|f| !f.starts_with('-'))?;
        let cluster = flags.trim_start_matches(|c| PY_FLAGS.contains(c));
        match cluster {
            "" => {}
            "W" | "X" => i += 1, // its argument the next word
            _ if cluster.starts_with(['W', 'X']) => {}
            _ => return None,
        }
        i += 1;
    }
    None
}

// The program the word after `python3 -c` carries.
pub(super) fn program_of<'a>(word: Option<&&str>, programs: &'a [Program]) -> Option<&'a Program> {
    word.and_then(|w| PROGRAM.captures(w))
        .and_then(|c| c.get(1)?.as_str().parse::<usize>().ok())
        .and_then(|n| programs.get(n))
}

// The program a Python segment runs with each root it binds from its shell arguments read as the word the command passes, placed
// where the walk places a path (`program::argv_rooted`). Its argv is the words after the `-c` program, or after the word past the
// interpreter's flags that it runs: a stdin `-` (`stdin_dash`) or a script file's path (`script_word`), a flag's own word (`-W x`)
// passed over.
pub(super) fn with_argv(
    body: &str,
    toks: &[&str],
    env: &Env,
    home: &str,
    eff: Option<&str>,
) -> String {
    let from = python_c(toks).map(|c| c + 2).or_else(|| {
        stdin_dash(toks)
            .or_else(|| script_word(toks))
            .map(|at| at + 1)
    });
    let after = from.and_then(|f| toks.get(f..)).unwrap_or_default();
    let word = |n: usize| {
        let w = py_c::argv_word(n, after, env, home, eff)?;
        super::path_write(w, env, home, eff).0
    };
    program::argv_rooted(body, &word).into_owned()
}

// Whether the word after `python3 -c` carries a program that only reads, run in `eff`; any other is a write where the shell stands.
pub(super) fn program_reads(word: Option<&&str>, programs: &[Program], eff: Option<&str>) -> bool {
    program_of(word, programs).is_some_and(|(quote, body)| py_c::reads(body, *quote, eff))
}

// The Python program a segment runs from its stdin.
pub(super) enum Stdin {
    // The segment runs no Python program from stdin.
    None,
    // It runs one the walk cannot read: a variable, a here-string, a missing or unreadable file, any other upstream.
    Unread,
    // It runs this one: a heredoc's body, or a readable file's text.
    Program(char, String),
}

// A readable file's text as a program (literal, `'\''`), the path resolved where the shell stands; a missing file, a directory
// or a device (`/dev/tty`, which would wait) is one the walk cannot read.
fn file_program(token: Option<&&str>, env: &Env, home: &str, eff: Option<&str>) -> Stdin {
    token
        .and_then(|t| resolve(t, env, home, eff))
        .filter(|p| Path::new(p).is_file())
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map_or(Stdin::Unread, |text| Stdin::Program('\'', text))
}

// The program a heredoc word (`<<__py_h_<n>__`) in `text` carries.
pub(super) fn heredoc_carried<'a>(text: &str, programs: &'a [Program]) -> Option<&'a Program> {
    let n = HEREDOC_WORD.captures(text)?.get(1)?.as_str();
    programs.get(n.parse::<usize>().ok()?)
}

fn heredoc_program(token: &str, programs: &[Program]) -> Option<Stdin> {
    heredoc_carried(token, programs).map(|(q, body)| Stdin::Program(*q, body.clone()))
}

// The program a Python segment runs from stdin: its own heredoc or `< file`, else what a `cat` it is piped from (`upstream`)
// prints - one heredoc or one readable file; anything else the walk cannot read.
pub(super) fn stdin_program(
    toks: &[&str],
    upstream: Option<&str>,
    programs: &[Program],
    env: &Env,
    home: &str,
    eff: Option<&str>,
) -> Stdin {
    let is_python = toks
        .first()
        .is_some_and(|h| PYTHON.is_match(h.rsplit('/').next().unwrap_or(h)));
    if !is_python || !python_stdin(toks) {
        return Stdin::None;
    }
    for (i, t) in toks.iter().enumerate() {
        if t.starts_with("<<<") {
            return Stdin::Unread;
        }
        if let Some(p) = heredoc_program(t, programs) {
            return p;
        }
        if *t == "<" {
            return file_program(toks.get(i + 1), env, home, eff);
        }
        if let Some(f) = t.strip_prefix('<').filter(|f| !f.starts_with('<')) {
            return file_program(Some(&f), env, home, eff);
        }
    }
    let up: Vec<&str> = upstream.map(words).unwrap_or_default();
    let args: Vec<&str> = up.iter().skip(1).copied().filter(|a| *a != "--").collect();
    match (up.first(), &args[..]) {
        (Some(&"cat"), [a]) => {
            heredoc_program(a, programs).unwrap_or_else(|| file_program(Some(a), env, home, eff))
        }
        (Some(&"cat"), ["<", a]) => file_program(Some(a), env, home, eff),
        _ => Stdin::Unread,
    }
}

// How far a walk judges the Python programs a command runs (`walk`, `walk_judged`, `walk_scripts`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Judge {
    // A program run from stdin is no target (`walk`).
    Plain,
    // One run from stdin that can write is a write where the shell stands (`walk_judged`).
    Stdin,
    // And so is one run from a script file (`walk_scripts`).
    Scripts,
}

// The largest script file read at the call: CONVENTION. A scratch script is a few kilobytes, so this is past any real one, and a large
// file is never read whole on a call.
const SCRIPT_BYTES: u64 = 1 << 20;

// The index of the script a Python command line runs by its path - the first word past the interpreter's flags - or None where it
// runs `-c`, a module, stdin or nothing.
fn script_word(toks: &[&str]) -> Option<usize> {
    let mut i = 1;
    while let Some(t) = toks.get(i) {
        if *t == "-" || t.starts_with('<') {
            return None;
        }
        let Some(flags) = t.strip_prefix('-') else {
            return Some(i);
        };
        let cluster = flags.trim_start_matches(|c| PY_FLAGS.contains(c));
        match cluster {
            "" if !flags.is_empty() => {}
            "W" | "X" => i += 1, // its argument the next word
            _ if cluster.starts_with(['W', 'X']) => {}
            _ => return None, // `-c`, `-m`, a long option
        }
        i += 1;
    }
    None
}

// Whether a script's path lies in the home directory's `.claude/hooks/`, where hooks and tools that are not this repository's are
// installed.
fn installed(path: &str, home: &str) -> bool {
    !home.is_empty()
        && path
            .strip_prefix(home.trim_end_matches('/'))
            .is_some_and(|rest| rest.starts_with("/.claude/hooks/") && !rest.contains("/../"))
}

// The subcommands an installed tool documents as writing `~/.claude/settings.json`: `issue_watch.py install` registers its hooks
// there, its `--check` included, as the word alone cannot tell; `uninstall` undoes it.
const SETTINGS_WRITERS: [&str; 2] = ["install", "uninstall"];

// Whether a script's arguments name, as their first word past its options, a subcommand of `SETTINGS_WRITERS`.
fn writes_settings(args: &[&str]) -> bool {
    args.iter()
        .find(|a| !a.starts_with('-'))
        .is_some_and(|a| SETTINGS_WRITERS.contains(&a.trim_matches(['\'', '"'])))
}

// A regular file's text at the call, of at most `SCRIPT_BYTES`; None where it is absent, no regular file, larger or unreadable.
fn file_text(path: &str) -> Option<String> {
    std::fs::metadata(path)
        .ok()
        .filter(|m| m.is_file() && m.len() <= SCRIPT_BYTES)
        .and_then(|_| std::fs::read_to_string(path).ok())
}

// Whether a word is a redirect or a heredoc's word with its target glued on (`>f`, `2>>f`, `<<__py_h_0__`).
fn glued_redirect(t: &str) -> bool {
    t.trim_start_matches(|c: char| c.is_ascii_digit() || c == '&')
        .starts_with(['<', '>'])
}

// The files a `tee` writes (its words past its options and redirects, every one after `--`) and whether it appends (`-a`, `--append`).
pub(super) fn tee_files<'a>(toks: &[&'a str]) -> (Vec<&'a str>, bool) {
    let (mut files, mut append, mut opts) = (Vec::new(), false, true);
    let mut rest = toks.iter().skip(1);
    while let Some(&t) = rest.next() {
        if glued_redirect(t) {
            if t.ends_with(['<', '>', '|']) {
                rest.next(); // its target, the next word
            }
        } else if opts && t == "--" {
            opts = false;
        } else if opts && t.starts_with("--") {
            append |= t == "--append";
        } else if opts && t.len() > 1 && t.starts_with('-') {
            append |= t.contains('a');
        } else {
            files.push(t);
        }
    }
    (files, append)
}

// The scripts a segment writes from its own heredoc, `cat > P <<'EOF'` or `tee P... <<'EOF'`: a script is most often run by the
// command that writes it, so at the call the file is absent or stale. Each P is resolved, with the program it then holds: the
// heredoc's, or, appended (`cat >> P`, `tee -a P`), the text P held before it - the command's own earlier heredoc (`written`), else
// the file at the call, else nothing - and the body after. Where either part is an unquoted heredoc's, the whole is judged as one,
// since the shell's expansion could be in any of it.
pub(super) fn heredoc_written(
    seg: &str,
    toks: &[&str],
    programs: &[Program],
    written: &[(String, Program)],
    env: &Env,
    (home, eff): (&str, Option<&str>),
) -> Vec<(String, Program)> {
    let head = toks.first().map(|h| karo_text::spelled::name_of(h));
    let Some((quote, body)) = matches!(head, Some("cat" | "tee"))
        .then(|| {
            toks.iter()
                .find_map(|t| match heredoc_program(t, programs) {
                    Some(Stdin::Program(q, b)) => Some((q, b)),
                    _ => None,
                })
        })
        .flatten()
    else {
        return Vec::new();
    };
    let (files, append) = if head == Some("tee") {
        tee_files(toks)
    } else {
        let Some(target) = super::redirect::redirects(seg).into_iter().next_back() else {
            return Vec::new();
        };
        // the target is a slice of `seg`: what stands before it says `>>`
        let at = target.as_ptr() as usize - seg.as_ptr() as usize;
        let append = seg.get(..at).is_some_and(|b| b.trim_end().ends_with(">>"));
        (vec![target], append)
    };
    files
        .into_iter()
        .filter_map(|f| resolve(f, env, home, eff))
        .map(|path| {
            let before = append
                .then(|| {
                    written
                        .iter()
                        .rev()
                        .find(|(p, _)| *p == path)
                        .map(|(_, prog)| prog.clone())
                        .or_else(|| file_text(&path).map(|t| ('\'', t)))
                })
                .flatten();
            let program = match before {
                Some((q, text)) => (if q == 'h' { q } else { quote }, text + &body),
                None => (quote, body.clone()),
            };
            (path, program)
        })
        .collect()
}

// The program a Python segment runs from a script file: the text the command's own heredoc last wrote to that path (`written`), else
// the file there at the call, a regular file of at most `SCRIPT_BYTES`; a computed path, or a file absent, unreadable or larger, is
// let pass, as no program. With it, the index of the script's word, past which its `sys.argv` lies.
pub(super) fn script_program(
    toks: &[&str],
    written: &[(String, Program)],
    env: &Env,
    home: &str,
    eff: Option<&str>,
) -> (Stdin, Option<usize>) {
    let is_python = toks
        .first()
        .is_some_and(|h| PYTHON.is_match(h.rsplit('/').next().unwrap_or(h)));
    let Some((at, path)) = is_python
        .then(|| script_word(toks))
        .flatten()
        .filter(|i| !toks[*i].contains('$'))
        .and_then(|i| Some((i, resolve(toks[i], env, home, eff)?)))
    else {
        return (Stdin::None, None);
    };
    if let Some((_, (q, body))) = written.iter().rev().find(|(p, _)| *p == path) {
        return (Stdin::Program(*q, body.clone()), Some(at));
    }
    // a tool installed in the home's `.claude/hooks/` is run, not read: its text names what every one of its subcommands may write
    // (`install` into `~/.claude/settings.json`), while a run of another subcommand writes none of it. A run of a subcommand that
    // writes the settings is read as any script is
    if installed(&path, home) && !writes_settings(&toks[at + 1..]) {
        return (Stdin::None, Some(at));
    }
    let stdin = file_text(&path).map_or(Stdin::None, |text| Stdin::Program('\'', text));
    (stdin, Some(at))
}

#[cfg(test)]
mod tests;
