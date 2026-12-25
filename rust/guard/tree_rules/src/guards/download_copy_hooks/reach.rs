// Whether a shell command writes the GM's copy, by where its writes land and not how they are spelled: the shared walk
// (`l7r_tree_walk::tree`) finds each write, whatever the program, the order of its options, the `cd` before it or the variable that
// holds the path. Three things are added for the one file this guard keeps: the text a command hands a shell of its own is read as
// the command's (`opened`), a glob or a brace is asked whether the copy matches it, and a write that names the copy's folder counts.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};

use l7r_base::shape::shlex;
use l7r_base::spelled::name_of;
use l7r_tree_walk::tree::written::written;
use l7r_tree_walk::tree::{glob_is, walk_judged, Target};

const FOLDER: &str = "/host-l7r-repo/academic-sources";
const NAME: &str = "TO-DOWNLOAD.md";
// The programs whose last operand alone is written.
const COPIERS: [&str; 4] = ["cp", "ln", "install", "rsync"];
// How deep a shell handed to a shell is read: a knob, past any command seen.
// PROCESS: GUESS
const DEEP: usize = 4;
// How many words one operand's braces may make: a knob, past any command seen.
// PROCESS: GUESS
const WORDS: usize = 256;

// A shell by its name or its path, and the words that may follow a command on its line, quoted or bare.
const SHELL: &str = r"(?<![\w.-])(?:[\w./-]*/)?(?:bash|sh|dash|zsh)";
const ARGS: &str = r#"((?:[ \t]+(?:'[^']*'|"(?:[^"\\]|\\.)*"|[^\s;|&<>()'"])+)*)"#;
// A wrapper before the shell a pipe feeds, with its options.
const WRAPPED: &str =
    r"(?:(?:sudo|env|exec|command|nice|nohup|timeout)[ \t]+(?:[\w.=-]+[ \t]+)*?)?";

// The forms in which a command hands a shell a script its own text holds. A `-c` string and the arguments after it.
static STRING: LazyLock<Regex> =
    LazyLock::new(|| super::re(&format!(r"{SHELL}(?:\s+-[\w-]+)*?\s+-\w*c(?=\s){ARGS}")));
// `eval` and its words, which it joins.
static EVAL: LazyLock<Regex> =
    LazyLock::new(|| super::re(&format!(r"(?<![\w./-])eval(?=\s){ARGS}")));
// `echo` or `printf` piped to a shell.
static PIPED: LazyLock<Regex> = LazyLock::new(|| {
    super::re(&format!(
        r"(?<![\w./-])(echo|printf){ARGS}\s*\|\s*{WRAPPED}{SHELL}{ARGS}"
    ))
});
// A here-string.
static HERE_STRING: LazyLock<Regex> =
    LazyLock::new(|| super::re(&format!(r"{SHELL}{ARGS}[ \t]*<<<{ARGS}")));
// A heredoc, the shell's own or piped to it by a `cat`: its marker, the rest of its line, its body.
static HEREDOC: LazyLock<Regex> = LazyLock::new(|| {
    super::re(&format!(
        r#"(?:{SHELL}{ARGS}[ \t]*<<-?[ \t]*['"]?(\w+)['"]?|(?<![\w./-])cat[ \t]*<<-?[ \t]*['"]?(\w+)['"]?[ \t]*\|[ \t]*{WRAPPED}{SHELL}{ARGS})([^\n]*)\n((?s:.*?))\n[ \t]*(?:\2|\3)(?=\s|$)"#
    ))
});
// An inner script's own arguments: `$1`, `${1}`, `$@`, `$*`.
static NUMBERED: LazyLock<Regex> = LazyLock::new(|| super::re(r"\$(?:\{(\d|[@*])\}|(\d|[@*]))"));

// PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.sync_alone_writes
// The write of the copy a shell command run at `cwd` ("" for nowhere known) makes, or None.
pub(super) fn shell_write(cmd: &str, cwd: &str) -> Option<String> {
    let home = l7r_base::env::opt("HOME").unwrap_or_default();
    let text = opened(cmd);
    let start = Some(cwd).filter(|c| !c.is_empty());
    written(&text, cwd, &home)
        .into_iter()
        .find(|p| super::FILE.is_match(p).unwrap_or(false))
        .or_else(|| {
            walk_judged(&text, start, "", &home)
                .targets
                .iter()
                .filter(|t| t.how != "read")
                .find_map(reached)
        })
}

// The command with each script it hands a shell written as a subshell of its own, which the walk reads where that shell would stand.
// `true` stands for the shell, so a wrapper before it (`timeout 5`) and a redirect after it keep a command to belong to.
fn opened(cmd: &str) -> String {
    let mut text = cmd.to_owned();
    for _ in 0..DEEP {
        let mut next = swapped(&HEREDOC, &text, |c| {
            let args = [1, 4].map(|n| script_args(group(c, n))).concat();
            let body = numbered(group(c, 6), &args);
            format!("true{}\n( {body}\n)\n", group(c, 5))
        });
        next = swapped(&HERE_STRING, &next, |c| {
            subshell(&words(group(c, 2)).join(" "), &script_args(group(c, 1)))
        });
        next = swapped(&PIPED, &next, |c| {
            let said = words(group(c, 2));
            let script = if group(c, 1) == "echo" {
                let said: Vec<&str> = said
                    .iter()
                    .map(String::as_str)
                    .skip_while(|w| ["-e", "-n", "-ne", "-en", "-E"].contains(w))
                    .collect();
                said.join(" ").replace("\\n", "\n")
            } else {
                printed(&said)
            };
            subshell(&script, &script_args(group(c, 3)))
        });
        next = swapped(&STRING, &next, |c| {
            let mut said = words(group(c, 1)).into_iter();
            let script = said.next().unwrap_or_default();
            subshell(&script, &said.collect::<Vec<_>>())
        });
        next = swapped(&EVAL, &next, |c| {
            subshell(&words(group(c, 1)).join(" "), &[])
        });
        if next == text {
            break;
        }
        text = next;
    }
    text
}

// `text` with each match of `form` rewritten; as it stands where the pattern gives up on it, since a guard that stops ends the call.
fn swapped(form: &Regex, text: &str, to: impl Fn(&Captures) -> String) -> String {
    form.try_replacen(text, 0, |c: &Captures| to(c))
        .map_or_else(|_| text.to_owned(), std::borrow::Cow::into_owned)
}

fn group<'t>(c: &Captures<'t>, n: usize) -> &'t str {
    c.get(n).map_or("", |m| m.as_str())
}

fn words(text: &str) -> Vec<String> {
    shlex(text).unwrap_or_default()
}

// A script run as a subshell, its numbered arguments (`$0` the first) put in.
fn subshell(script: &str, args: &[String]) -> String {
    format!("true; ( {}\n); true", numbered(script, args))
}

// The arguments a shell that reads its script from its input gives it, `$0` before them: the words past its options.
fn script_args(text: &str) -> Vec<String> {
    let given = words(text)
        .into_iter()
        .skip_while(|w| w.starts_with('-'))
        .collect::<Vec<_>>();
    if given.is_empty() {
        given
    } else {
        [vec!["sh".to_owned()], given].concat()
    }
}

// `script` with each `$1` and `$@` that `args` gives, `$0` first, written as its words; one it does not give is left.
fn numbered(script: &str, args: &[String]) -> String {
    swapped(&NUMBERED, script, |c| {
        let name = format!("{}{}", group(c, 1), group(c, 2));
        let given = match name.parse::<usize>() {
            Ok(n) => args.get(n).cloned(),
            Err(_) => args.get(1..).map(|all| all.join(" ")),
        };
        given.unwrap_or_else(|| group(c, 0).to_owned())
    })
}

// What `printf` prints: its format over and over till its arguments are used, each `%s` one of them.
fn printed(said: &[String]) -> String {
    let Some((format, args)) = said.split_first() else {
        return String::new();
    };
    let mut args = args.iter();
    let mut out = String::new();
    loop {
        let left = args.len();
        let mut parts = format.split("%s");
        out.push_str(parts.next().unwrap_or(""));
        for part in parts {
            out.push_str(args.next().map_or("", String::as_str));
            out.push_str(part);
        }
        if args.len() == 0 || args.len() == left {
            return out.replace("\\n", "\n");
        }
    }
}

// The path of a write that reaches the copy, or None: the copy itself, a folder holding it that an `rm` or `mv` takes away, or its own
// folder where a file of its name is copied or moved into it (`cp a.md TO-DOWNLOAD.md /host-l7r-repo/academic-sources/`).
fn reached(t: &Target) -> Option<String> {
    let path = t.path.as_deref()?;
    let mut words = t.head.split_whitespace();
    let program = if t.redirect {
        ""
    } else {
        name_of(words.next().unwrap_or(""))
    };
    let mut places = braces(path);
    if COPIERS.contains(&program) {
        // `cp f{,.bak}` writes the last of the words its brace makes
        places.drain(..places.len() - 1);
    }
    let takes = program == "rm" || (program == "mv" && !t.into);
    let puts = !takes
        && ["mv", "cp", "install", "rsync"].contains(&program)
        && words.any(|w| w.trim_matches(['\'', '"']).rsplit('/').next() == Some(NAME));
    let folder = Path::new(FOLDER);
    places.into_iter().find(|p| {
        is(p, &folder.join(NAME))
            || (takes && folder.ancestors().any(|a| is(p, a)))
            || (puts && is(p, folder))
    })
}

// Whether a path, perhaps a glob, is or matches `file`, a part at a time as the shell matches it.
fn is(path: &str, file: &Path) -> bool {
    let (glob, file) = (Path::new(path), file.components());
    glob.components().count() == file.clone().count()
        && glob.components().zip(file).all(|(g, f)| {
            glob_is(
                &g.as_os_str().to_string_lossy(),
                &f.as_os_str().to_string_lossy(),
            )
        })
}

// The words a word's braces make, in the shell's order: `a{b,c}` is `ab` and `ac`; a brace with no comma stays as it is.
fn braces(word: &str) -> Vec<String> {
    static GROUP: LazyLock<Regex> = LazyLock::new(|| super::re(r"\{([^{}]*,[^{}]*)\}"));
    let mut words = vec![word.to_owned()];
    while words.len() < WORDS {
        let Some((k, span, inner)) = words.iter().enumerate().find_map(|(k, w)| {
            let c = GROUP.captures(w).ok().flatten()?;
            Some((k, c.get(0)?.range(), c.get(1)?.as_str().to_owned()))
        }) else {
            break;
        };
        let whole = words[k].clone();
        let made = inner
            .split(',')
            .map(|part| format!("{}{part}{}", &whole[..span.start], &whole[span.end..]));
        words.splice(k..=k, made.collect::<Vec<_>>());
    }
    words
}
