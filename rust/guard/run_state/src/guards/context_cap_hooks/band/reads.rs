// THE PROGRAMS THAT ONLY READ (497 T82): of 54 band refusals in 19 of 60 tasks over 2026-12-19 01:35Z-13:35Z, 13 named `cut`, 9
// `cat`, 4 `awk`, 4 `echo`, 3 `sed` and 3 `ls` (`docs/records/measurements/2026-12-20/494-t88-recovery-causes/results.md`, 494 T88):
// a builder near the cap reading the output its stop point printed, the same reads `head`, `tail` and `grep` were let through for.
// A read writes nothing and runs no other program; its redirects are judged by place in [`super`], as every command's are. Where a
// program can write or run a program by its words - `sed -i`, sed's `w`, `W` and `e` commands and the `s` command's `w` and `e`
// flags, an awk `print > f`, a pipe or `system()`, `sort -o`, `date -s` - those words are refused, and so is any option or command
// this reading does not know: a refusal is the band as it was, a pass the one failure to avoid.
// GUARD_EDIT_OK: 497 T82 - fixing a guard that fires on correct work: the wrap-up band refused read-only programs

use l7r_base::shape::shlex;
use l7r_base::spelled::{command_at, name_of};

// The programs that read whatever their words: the brief's own prefix (`pushd` as `cd`), the reads 451 T417 let through, and 497
// T82's.
pub(super) const PLAIN: [&str; 12] = [
    "cd", "pushd", "export", "head", "tail", "grep", "cut", "cat", "echo", "ls", "wc", "tr",
];

// Whether the simple command `shown` (as its command wrote it, quotes and all) only reads.
pub(super) fn reads(shown: &str) -> bool {
    let words =
        shlex(shown).unwrap_or_else(|| shown.split_whitespace().map(str::to_owned).collect());
    let at = command_at(&words);
    let program = words.get(at).map_or("", |w| name_of(w));
    let args = operands(words.get(at + 1..).unwrap_or_default());
    match program {
        "sed" => sed_reads(&args),
        "awk" | "gawk" | "mawk" => awk_reads(&args),
        // `-o FILE` writes the sort's output, `--compress-program` runs a program
        "sort" => !args.iter().any(|a| {
            short(a).is_some_and(|c| c.contains('o'))
                || a.starts_with("--output")
                || a.starts_with("--compress-program")
        }),
        // `-s` and `--set` set the clock
        "date" => !args
            .iter()
            .any(|a| short(a).is_some_and(|c| c.contains('s')) || a.starts_with("--set")),
        p => PLAIN.contains(&p),
    }
}

// A short option cluster's letters (`-no` -> `no`); None for a long option, a lone `-` or an operand.
fn short(word: &str) -> Option<&str> {
    word.strip_prefix('-')
        .filter(|c| !c.is_empty() && !c.starts_with('-'))
}

// `words` with their redirects left out (`2>&1`, `> /tmp/x`, `>f`), which the band judges by place.
fn operands(words: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut target_next = false;
    for w in words {
        if std::mem::replace(&mut target_next, false) {
            continue;
        }
        let op = w.trim_start_matches(|c: char| c.is_ascii_digit());
        let op = op.strip_prefix('&').unwrap_or(op);
        if op.starts_with(['>', '<']) {
            target_next = op.trim_start_matches(['>', '<', '|', '&']).is_empty();
        } else {
            out.push(w.clone());
        }
    }
    out
}

// Whether a sed of `args` only reads: no in-place edit, no script file, no option this does not know, and every script reading.
fn sed_reads(args: &[String]) -> bool {
    let (mut scripts, mut bare, mut given) = (Vec::new(), Vec::new(), false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let script = if let Some(long) = a.strip_prefix("--").filter(|l| !l.is_empty()) {
            match sed_long(long, &mut it) {
                Opt::Script(script) => Some(script),
                Opt::Flag => None,
                Opt::Unknown => return false,
            }
        } else if let Some(cluster) = short(a) {
            match sed_short(cluster, &mut it) {
                Opt::Script(script) => Some(script),
                Opt::Flag => None,
                Opt::Unknown => return false,
            }
        } else {
            bare.push(a.clone());
            None
        };
        if let Some(s) = script {
            given = true;
            scripts.push(s);
        }
    }
    if !given {
        scripts.extend(bare.into_iter().next());
    }
    scripts.iter().all(|s| script_reads(s))
}

// A sed option as a read reads it: one giving a script, one giving none, or one that is no read's.
enum Opt {
    Script(String),
    Flag,
    Unknown,
}

// A sed long option (`expression=x` past its `--`): the script it gives, a flag, or unknown where it is no read's.
fn sed_long(long: &str, it: &mut std::slice::Iter<String>) -> Opt {
    let (name, value) = long
        .split_once('=')
        .map_or((long, None), |(n, v)| (n, Some(v)));
    match name {
        "expression" => Opt::Script(
            value
                .map(str::to_owned)
                .or_else(|| it.next().cloned())
                .unwrap_or_default(),
        ),
        "line-length" => {
            if value.is_none() {
                it.next();
            }
            Opt::Flag
        }
        "quiet" | "silent" | "regexp-extended" | "separate" | "unbuffered" | "null-data"
        | "posix" | "debug" | "sandbox" => Opt::Flag,
        _ => Opt::Unknown,
    }
}

// A sed short option cluster (`ne` past its `-`): the script its `e` gives, a flag where it gives none, unknown where a letter is
// no read's (`i`, `f`, one this does not know).
fn sed_short(cluster: &str, it: &mut std::slice::Iter<String>) -> Opt {
    for (i, c) in cluster.char_indices() {
        let rest = &cluster[i + 1..];
        match c {
            'n' | 'E' | 'r' | 's' | 'u' | 'z' => {}
            'e' if rest.is_empty() => return Opt::Script(it.next().cloned().unwrap_or_default()),
            'e' => return Opt::Script(rest.to_owned()),
            'l' => {
                if rest.is_empty() {
                    it.next();
                }
                return Opt::Flag;
            }
            _ => return Opt::Unknown,
        }
    }
    Opt::Flag
}

// Whether a sed script only reads: each command one that prints, deletes, moves or holds, an `s` or `y` whose flags write nothing; a
// `w`, `W` or `e` command, an `s` flag `w` or `e`, or a command this does not know is no read.
fn script_reads(script: &str) -> bool {
    let b: Vec<char> = script.chars().collect();
    let mut i = 0;
    while let Some(&c) = b.get(i) {
        i = match c {
            // separators, addresses' numbers, steps and flags, negation
            c if c.is_whitespace() || c.is_ascii_digit() => i + 1,
            // separators and flags; commands that print, delete, move or hold
            ';' | '{' | '}' | '!' | ',' | '$' | '~' | '+' | 'I' | 'M' | 'p' | 'P' | 'd' | 'D'
            | 'n' | 'N' | '=' | 'g' | 'G' | 'h' | 'H' | 'x' | 'z' | 'F' | 'q' | 'Q' | 'l' | 'L' => {
                i + 1
            }
            '/' => past(&b, i + 1, '/'),
            '\\' => b.get(i + 1).map_or(b.len(), |&d| past(&b, i + 2, d)),
            // text, a file read or a comment to the line's end; a label to `;` or the line's end
            '#' | 'a' | 'i' | 'c' | 'r' | 'R' => until(&b, i, &['\n']),
            ':' | 'b' | 't' | 'T' => until(&b, i, &['\n', ';']),
            's' | 'y' => {
                let Some(&d) = b.get(i + 1) else {
                    return false;
                };
                let end = past(&b, past(&b, i + 2, d), d);
                let flags = until(&b, end, &['\n', ';', '}']);
                if c == 's' && b[end..flags].iter().any(|f| matches!(f, 'w' | 'W' | 'e')) {
                    return false;
                }
                flags
            }
            _ => return false,
        };
    }
    true
}

// The index past the delimiter `d` closing a part opened before `from`, a backslash escaping the character after it.
fn past(b: &[char], from: usize, d: char) -> usize {
    let mut i = from;
    while let Some(&c) = b.get(i) {
        if c == '\\' {
            i += 2;
        } else if c == d {
            return i + 1;
        } else {
            i += 1;
        }
    }
    b.len()
}

// The index of the first of `ends` from `from`, or the script's end.
fn until(b: &[char], from: usize, ends: &[char]) -> usize {
    let from = from.min(b.len());
    b[from..]
        .iter()
        .position(|c| ends.contains(c))
        .map_or(b.len(), |p| from + p)
}

// Whether an awk of `args` only reads: its options `-F` and `-v` alone (no program file, no in-place, no profile) and its program
// printing to no file or pipe and calling no `system`.
fn awk_reads(args: &[String]) -> bool {
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--" {
            return it.next().is_some_and(|p| program_reads(p));
        }
        match short(a) {
            Some("F" | "v") => {
                it.next();
            }
            Some(c) if c.starts_with(['F', 'v']) => {}
            Some(_) => return false,
            None if a.starts_with("--") => return false,
            None => return program_reads(a),
        }
    }
    true
}

// Whether an awk program writes nothing and runs nothing: its strings' text left out, no `system`, no pipe (`print | cmd`, `cmd |
// getline`; `||` is logic) and no `>` after a `print` or `printf` in one statement (`print > f`; `$1 > 0 { print }` compares).
fn program_reads(program: &str) -> bool {
    let mut text = String::new();
    let mut chars = program.chars();
    let mut quoted = false;
    while let Some(c) = chars.next() {
        match (quoted, c) {
            (true, '\\') => {
                chars.next();
            }
            (_, '"') => quoted = !quoted,
            (true, _) => {}
            (false, c) => text.push(c),
        }
    }
    if text.contains("system") || text.replace("||", "").contains('|') {
        return false;
    }
    !text.split([';', '{', '}', '\n']).any(|statement| {
        statement
            .find("print")
            .is_some_and(|at| statement[at..].contains('>'))
    })
}
