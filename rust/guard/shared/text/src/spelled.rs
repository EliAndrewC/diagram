// How a command word names its program: the reader for a guard that asks "is this git" (or `rm`, `make`, a wrapper). A guard that
// compares the bare name instead lets `/usr/bin/git`, `\git` and `command git` past it.
//
// A program is named by its word's last path part, past a leading `\` (which skips an alias) and its quotes: `/usr/bin/git`,
// `\git`, `"git"` and `'/usr/bin/git'` are git, and `/tmp/mygit`, `legit`, `git.sh` and `/tmp/git/run` are not - the name is
// compared whole. A wrapper's own options are read past (`env -i git`, `sudo -u x git`, `nice -n 5 git`: [`options`]). What it does
// not read: a name built by the shell (`g\it`, `$GIT`, `$(which git)`) and a program a shell runs from its string (`sh -c 'git
// ...'`).

// The wrappers a command can stand behind, which a reader of its command word reads past (`tree::HEAD_WRAPPERS`). `xargs` runs the
// program after its own options with words from its input appended, which no reader here can know. `flock` runs it after its
// options and its lock file; `flock <fd>` and `flock <file> -c <string>` run no command word.
pub const WRAPPERS: &[&str] = &[
    "sudo", "nohup", "setsid", "env", "command", "exec", "time", "nice", "builtin", "timeout",
    "xargs", "flock", "stdbuf", "ionice",
];

// git's own options that take the next word as their value, `--super-prefix` among them for an older git: the one list, for a guard that
// reads past them to the subcommand. A copy of it falls behind, and the option it lacks hides the subcommand from its guard (S2025).
pub const GIT_VALUED: &[&str] = &[
    "-C",
    "-c",
    "--git-dir",
    "--work-tree",
    "--namespace",
    "--super-prefix",
    "--config-env",
    "--attr-source",
];

// The pattern text that stands before `program`'s name at a command position: a leading `\` or quote, the path's directories,
// and a look ahead that the name ends the word (`/tmp/git/run` and `git.sh` are other programs). A pattern reading `git\b`
// after `before("git")` reads every spelling [`names`] does.
#[must_use]
pub fn before(program: &str) -> String {
    format!(r#"["'\\]*(?:[^\s;&|"'=]*/)?(?={program}(?:["'\s;&|)]|$))"#)
}

// The pattern text of `wrapper`'s name with its own words and the space after them: its options, each with its value where it takes
// one ([`VALUED`]), and `timeout`'s duration or `flock`'s lock file.
#[must_use]
pub fn wrapper_text(wrapper: &str) -> String {
    let mut options = String::new();
    if let Some((_, short, attached, long)) = VALUED.iter().find(|v| v.0 == wrapper) {
        // a word's letters up to the first that takes a value, or a long option's name
        let long: String = long.split_whitespace().map(|l| format!("|-{l}")).collect();
        options = format!(r"-(?:[^{short}{attached}\s-]*[{short}]{long})\s+\S+\s+|");
    }
    let word = if POSITIONAL.contains(&wrapper) {
        r"\S+\s+"
    } else {
        ""
    };
    format!(r"{wrapper}\s+(?:{options}-\S+\s+)*{word}")
}

// The pattern text of the wrappers a command can stand behind, each by its path or its name with its own words ([`wrapper_text`]):
// for a pattern's prefix group, beside its own `VAR=value` words. It is made from [`VALUED`], so that a pattern and [`options`]
// read one list (S1231: two lists had come apart).
#[must_use]
pub fn wrapper_words() -> String {
    let each: Vec<String> = WRAPPERS.iter().map(|w| wrapper_text(w)).collect();
    format!(r"(?:\S*/)?(?:{})", each.join("|"))
}

// PROCESS: HISTORY_NEVER_REWRITTEN.git_however_spelled
// Each wrapper's options that take a value: the wrapper; the letters whose value is the rest of their word or, where they end it,
// the next word (`-n5`, `-n 5`, `-0I {}`); the letters whose value is only ever the rest of their word (`xargs -i`); and the long
// options whose value is the next word where no `=` gives it. Read from each one's manual (sudo 1.9, coreutils 9 `env`, `nice`, `stdbuf` and
// `timeout`, bash's `exec`, findutils 4.10 `xargs`, util-linux 2.39 `flock` and `ionice`, GNU time 1.9). `xargs`'s `--eof`, `--max-lines` and
// `--replace` take a value only after `=`, so they are not here. `flock`'s `-c` is no value: its string is the shell's.
type Valued = (&'static str, &'static str, &'static str, &'static str);
const VALUED: &[Valued] = &[
    (
        "xargs",
        "InPLdEsa",
        "eil",
        "max-args max-procs delimiter max-chars arg-file process-slot-var",
    ),
    (
        "sudo",
        "ugCDRThpUrt",
        "",
        "user group close-from chdir chroot command-timeout host prompt other-user role type",
    ),
    ("env", "uCSa", "", "unset chdir split-string argv0"),
    ("nice", "n", "", "adjustment"),
    ("timeout", "ks", "", "kill-after signal"),
    ("exec", "a", "", ""),
    ("flock", "wE", "", "wait timeout conflict-exit-code"),
    ("time", "fo", "", "format output"),
    ("stdbuf", "ioe", "", "input output error"),
    ("ionice", "cnpPu", "", "class classdata pid pgid uid"),
];

// Whether `wrapper` takes the word after its option word `w` as that option's value.
fn takes_next(wrapper: &str, w: &str) -> bool {
    let Some((_, short, attached, long)) = VALUED.iter().find(|v| v.0 == wrapper) else {
        return false;
    };
    if let Some(name) = w.strip_prefix("--") {
        return long.split_whitespace().any(|l| l == name);
    }
    w.find(|c| short.contains(c) || attached.contains(c))
        .is_some_and(|at| at + 1 == w.len() && w.ends_with(|c| short.contains(c)))
}

// The wrappers that take one word past their options before the program they run: `timeout`'s duration, `flock`'s lock file.
const POSITIONAL: [&str; 2] = ["timeout", "flock"];

// How many of `rest`, the words after `wrapper`, are its own options: each word opening `-`, with the next where the option
// takes its value there; `--` ends them and is one.
#[must_use]
pub fn options<S: AsRef<str>>(wrapper: &str, rest: &[S]) -> usize {
    let mut at = 0;
    while let Some(w) = rest.get(at).map(AsRef::as_ref) {
        if !w.starts_with('-') || w == "-" {
            break;
        }
        at += 1 + usize::from(takes_next(wrapper, w));
        if w == "--" {
            break;
        }
    }
    at.min(rest.len())
}

// How many of `rest`, the words after `wrapper`, are its own: its [`options`], then its duration or lock file where it takes one
// ([`POSITIONAL`]). A reader past a wrapper should ask this, so that no wrapper's extra word is forgotten in one reader.
#[must_use]
pub fn own_words<S: AsRef<str>>(wrapper: &str, rest: &[S]) -> usize {
    let at = options(wrapper, rest) + usize::from(POSITIONAL.contains(&wrapper));
    at.min(rest.len())
}

// The program a command word names: its last path part, a leading `\` and its quotes dropped.
#[must_use]
pub fn name_of(word: &str) -> &str {
    let bare = word.trim_matches(['"', '\'']).trim_start_matches('\\');
    bare.rsplit('/').next().unwrap_or(bare)
}

// Whether `word` names `program`, however it is spelled.
#[must_use]
pub fn names(word: &str, program: &str) -> bool {
    name_of(word) == program
}

// `command -v <name>` and `command -V <name>` look a program up and run nothing: `command` is then the command word itself.
#[must_use]
pub fn lookup(wrapper: &str, next: Option<&str>) -> bool {
    wrapper == "command" && matches!(next, Some("-v" | "-V"))
}

// A `VAR=value` word: a name, then `=`.
fn assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(k, _)| {
        !k.is_empty()
            && !k.starts_with(|c: char| c.is_ascii_digit())
            && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

// Where the command word stands among a command's `words`: past its `VAR=value` words and its wrappers, `timeout`'s duration
// with it. `words.len()` for a command of wrappers alone.
#[must_use]
pub fn command_at<S: AsRef<str>>(words: &[S]) -> usize {
    let mut at = 0;
    while let Some(w) = words.get(at).map(AsRef::as_ref) {
        let name = name_of(w);
        if lookup(name, words.get(at + 1).map(AsRef::as_ref)) {
            break;
        }
        if WRAPPERS.contains(&name) {
            at += 1;
            // its options, `timeout`'s duration and `flock`'s lock file
            at += own_words(name, words.get(at..).unwrap_or_default());
        } else if assignment(w) {
            at += 1;
        } else {
            break;
        }
    }
    at.min(words.len())
}

// The shells that run a script file they are given, `.` and `source` with them.
const RUNNERS: [&str; 7] = ["bash", "sh", "dash", "zsh", "ksh", ".", "source"];

// Where the program or script stands that a command's `words` run: the command word ([`command_at`]), or, where that is a shell, the
// script file it is given past its own options (`timeout 600 bash -x scripts/a.sh push` runs `a.sh`). `words.len()` where a shell
// is given no file: its `-c` string and its stdin are for a reader of scripts.
#[must_use]
pub fn script_at<S: AsRef<str>>(words: &[S]) -> usize {
    let word = |at: usize| words.get(at).map(AsRef::as_ref);
    let mut at = command_at(words);
    if !word(at).is_some_and(|w| RUNNERS.contains(&name_of(w))) {
        return at;
    }
    at += 1;
    while let Some(w) = word(at).filter(|w| w.starts_with(['-', '+'])) {
        let long = w.starts_with("--");
        if !long && w.contains('c') {
            return words.len();
        }
        // `-o pipefail` and `--rcfile <file>` take the next word
        let valued = if long {
            w == "--rcfile" || w == "--init-file"
        } else {
            w.contains(['o', 'O'])
        };
        at += 1 + usize::from(valued);
    }
    at.min(words.len())
}

// The program a command's head names (`tree::command_head`'s text, or any command's words split at spaces): its command word's
// name, "" for none.
#[must_use]
pub fn program_of(head: &str) -> &str {
    let words: Vec<&str> = head.split_whitespace().collect();
    words.get(command_at(&words)).map_or("", |w| name_of(w))
}

#[cfg(test)]
mod tests;
