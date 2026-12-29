// Whether a shell command opens the claims sheet, read from the place the sheet's name stands in: an operand of any program but those
// that open nothing, the target of a redirect, or a file that a script opens. A program this module does not know counts as one that
// opens its operands, so `cut`, `tac` and `dd of=` need no naming here.
//
// Not read: a name the command computes (`cat RESEARCH*`, a path a script joins from parts), and what a script file holds.

use std::sync::LazyLock;

use fancy_regex::Regex;

use karo_text::room::Room;
use karo_text::shape::{executing_backticks, quoted_spans, shell_quoted_spans, shlex};
use karo_text::spelled::{command_at, name_of};
use karo_tree_walk::tree::{self, Step};

use super::{re, SHEET};

static PATH: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?:^|[\s'"=<>])(?:\S*/)?RESEARCH-CLAIMS\.md(?![\w.-])"#));
// A here-string and its word, which is text on a program's stdin.
static HERE_STRING: LazyLock<Regex> =
    LazyLock::new(|| re(r#"<<<\s*(?:"[^"]*"|'[^']*'|[^\s;&|()]+)"#));
// A redirect whose own target is the sheet.
static REDIRECT: LazyLock<Regex> =
    LazyLock::new(|| re(r#"[<>][&|]?\s*["']?[^\s"'<>;&|()]*RESEARCH-CLAIMS\.md(?![\w.-])"#));
// sed's `r`, `R`, `w` and `W` commands and the `w` flag of its `s`, each with the file after it.
static SED_FILE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?:^|[\s;{}0-9$!/|#,])[gpIiMm0-9]*[rRwW]\s+\S*RESEARCH-CLAIMS\.md(?![\w.-])")
});
// awk's redirect, pipe or `getline <`, straight onto a string holding the sheet.
static AWK_FILE: LazyLock<Regex> =
    LazyLock::new(|| re(r#"[<>|]\s*"[^"]*RESEARCH-CLAIMS\.md(?![\w.-])"#));
// A string a script hands to a shell: `os.system("...")`, `subprocess.run('...')`, perl's `open(F, "cat ... |")`.
static RUNS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?:system|run|call|popen|Popen|check_output|check_call|getoutput|execSync|open)\b\s*\(?[^"'()]*(["'])((?:(?!\1).)*RESEARCH-CLAIMS\.md(?:(?!\1).)*)\1"#,
    )
});
// What stands before a string, or a name, that is text there and no file: a text method's argument, a test's side, a printed word.
static TEXT_BEFORE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?:(?:\.(?:replace|count|find|rfind|index|split|startswith|endswith|removeprefix|removesuffix|sub|includes|gsub)|\bre\.\w+|\bprint|\bindex|\blen)\s*\((?:[^()]*,)?|\bassert|\bnot|==|!=|=~|\beq|\bne|\bprint)\s*$",
    )
});
// What stands after one: `in`, a comparison, or a method of its own.
static TEXT_AFTER: LazyLock<Regex> = LazyLock::new(|| {
    re(r"^\s*(?:(?:not\s+)?in\b|==|!=|\.(?:replace|split|startswith|endswith|encode|format)\()")
});
// A name bound to the string that follows.
static BOUND: LazyLock<Regex> = LazyLock::new(|| re(r"([A-Za-z_]\w*)\s*=\s*$"));

// The programs that open none of the files their words name. `find` and `make` have cases of their own ([`opens`]).
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.mention_passes
const NAMERS: &[&str] = &[
    "", "echo", "printf", "ls", "stat", "test", "[", "[[", "cd", "pushd", "popd", "basename",
    "dirname", "realpath", "readlink", "du", "git", "gh", "export", "declare", "local", "readonly",
    "typeset", "unset", "true", ":", "for", "case", "command",
];
const SEARCHES: &[&str] = &["grep", "egrep", "fgrep", "rg", "ug", "ugrep", "zgrep"];
const AWKS: &[&str] = &["awk", "gawk", "mawk"];
const SHELLS: &[&str] = &["bash", "sh", "dash", "zsh", "ksh"];
// The words a shell reads before a command's own.
const KEYWORDS: &[&str] = &[
    "do", "then", "else", "elif", "if", "while", "until", "!", "{",
];
// How deep a script in a script is followed (`bash -c "bash -c '...'"`): a bound against a runaway, past any real command.
// PROCESS: GUESS
const DEPTH: usize = 6;

// A word that is the sheet's path, or a value that is (`of=<sheet>`); one holding a blank is prose.
fn operand(word: &str) -> bool {
    !word.contains(char::is_whitespace) && PATH.is_match(word).unwrap_or(false)
}

fn any_operand(args: &[String]) -> bool {
    args.iter().any(|w| operand(w))
}

// Whether `cmd` opens the sheet.
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused
pub(super) fn touches(cmd: &str) -> bool {
    in_shell(cmd, DEPTH)
}

fn in_shell(cmd: &str, depth: usize) -> bool {
    if depth == 0 || !cmd.contains(SHEET) {
        return false;
    }
    let mut holders = Vec::new();
    for step in tree::steps(cmd) {
        let Step::Run { text, fed } = step else {
            continue;
        };
        let text = expanded(&HERE_STRING.replace_all(&text, " "), &holders);
        let fed = fed.map(|f| expanded(&f, &holders));
        if redirected(&text) || opens(&words(&text), fed.as_deref(), depth) {
            return true;
        }
        holders.extend(held(&text));
    }
    piped_to_xargs(cmd)
        || executing_backticks(cmd, false)
            .iter()
            .any(|run| in_shell(run.trim_matches('`'), depth - 1))
}

fn words(text: &str) -> Vec<String> {
    let all = shlex(text).unwrap_or_else(|| text.split_whitespace().map(str::to_owned).collect());
    all.into_iter()
        .skip_while(|w| KEYWORDS.contains(&w.as_str()))
        .collect()
}

// Each name the command gives the sheet's path, with that path: `S=<sheet>`, `export S=<sheet>`, `for f in a <sheet>`.
fn held(text: &str) -> Vec<(String, String)> {
    let words = words(text);
    if words.first().is_some_and(|w| w == "for") {
        let name = words.get(1).cloned().unwrap_or_default();
        let sheet = words.into_iter().skip(3).find(|w| operand(w));
        return sheet.map(|s| (name, s)).into_iter().collect();
    }
    words
        .iter()
        .filter_map(|w| w.split_once('='))
        .filter(|(name, value)| !name.is_empty() && operand(value))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect()
}

// `text` with each `$NAME` and `${NAME}` of `holders` written as the path it holds.
fn expanded(text: &str, holders: &[(String, String)]) -> String {
    let mut text = text.to_owned();
    let mut room = Room::default();
    for (name, value) in holders {
        let braced = format!("${{{name}}}");
        if room.fits(text.matches(&braced).count() * value.len()) {
            text = text.replace(&braced, value);
        }
        let written = format!("${name}");
        let mut parts = text.split(written.as_str());
        let mut out = parts.next().unwrap_or_default().to_owned();
        for after in parts {
            let longer = after.starts_with(|c: char| c.is_alphanumeric() || c == '_');
            let kept = longer || !room.fits(value.len());
            out.push_str(if kept { &written } else { value });
            out.push_str(after);
        }
        text = out;
    }
    text
}

// Whether a redirect of this one command reads or writes the sheet; a quoted argument of several words is no redirect.
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused
fn redirected(text: &str) -> bool {
    let (mut bare, mut from) = (String::new(), 0);
    for (at, end) in shell_quoted_spans(text) {
        bare.push_str(&text[from..at]);
        let quoted = &text[at..=end];
        if !quoted.contains(|c: char| c.is_whitespace() || c == '<' || c == '>') {
            bare.push_str(quoted);
        }
        from = end + 1;
    }
    bare.push_str(&text[from..]);
    REDIRECT.is_match(&bare).unwrap_or(false)
}

// Whether the command of these words opens the sheet, `fed` the heredoc on its stdin.
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.mention_passes
fn opens(words: &[String], fed: Option<&str>, depth: usize) -> bool {
    let at = command_at(words);
    let program = words.get(at).map_or("", |w| name_of(w));
    let args = words.get(at + 1..).unwrap_or_default();
    if NAMERS.contains(&program) {
        return false;
    }
    match program {
        "make" => {
            args.iter().any(|w| w == "lines" || w == "append")
                && args.iter().any(|w| w.starts_with("FILE=") && operand(w))
        }
        "find" => find_opens(args, depth),
        "eval" => in_shell(&args.join(" "), depth - 1),
        "sed" => {
            let (scripts, files) = split(args, &["-e", "--expression"], &["-l"]);
            any_operand(&files)
                || scripts
                    .iter()
                    .any(|s| SED_FILE.is_match(s).unwrap_or(false))
        }
        p if AWKS.contains(&p) => {
            let (scripts, files) = split(args, &["-e", "--source"], &["-F", "-v"]);
            let given = args.windows(2).any(|w| w[0] == "-v" && operand(&w[1]));
            given
                || any_operand(&files)
                || scripts
                    .iter()
                    .any(|s| AWK_FILE.is_match(s).unwrap_or(false))
        }
        p if SEARCHES.contains(&p) => {
            any_operand(&split(args, &["-e", "--regexp"], &["-A", "-B", "-C", "-m"]).1)
        }
        p if p.starts_with("python") => interpreter_opens(args, fed, 'c', depth),
        "perl" | "ruby" | "node" => interpreter_opens(args, fed, 'e', depth),
        p => {
            // a shell's `-c`, and any other program's (`su -c`): the string after it runs; `flock <file> -c`'s, a wrapper's, has its
            // `-c` in the command word's place
            let all = &words[at..];
            after_flag(all, 'c').is_some_and(|i| in_shell(&all[i], depth - 1))
                || any_operand(args)
                || SHELLS.contains(&p) && fed.is_some_and(|f| in_shell(f, depth - 1))
        }
    }
}

// Whether a `find` opens the sheet: by the command it runs on what it finds, or by deleting it. One that only looks for it does not.
fn find_opens(args: &[String], depth: usize) -> bool {
    let run = args
        .iter()
        .position(|w| ["-exec", "-execdir", "-ok", "-okdir"].contains(&w.as_str()));
    let acts = run.is_some() || args.iter().any(|w| w == "-delete");
    let looked = &args[..run.unwrap_or(args.len())];
    acts && any_operand(looked) || run.is_some_and(|r| opens(&args[r + 1..], None, depth))
}

// Where the word after the first short flag ending in `letter` stands (`-c`, `-lc`, `-0pi -e`).
fn after_flag(args: &[String], letter: char) -> Option<usize> {
    let flag = |w: &String| w.starts_with('-') && !w.starts_with("--") && w.ends_with(letter);
    args.iter()
        .position(flag)
        .map(|i| i + 1)
        .filter(|i| *i < args.len())
}

// Whether an interpreter opens the sheet: as an operand, or by the script after its `letter` flag or on its stdin.
fn interpreter_opens(args: &[String], fed: Option<&str>, letter: char, depth: usize) -> bool {
    let script = after_flag(args, letter);
    let operands = args
        .iter()
        .enumerate()
        .any(|(i, w)| script != Some(i) && operand(w));
    let given = script.map(|i| args[i].as_str());
    operands
        || given
            .into_iter()
            .chain(fed)
            .any(|s| script_opens(s, letter == 'c', depth))
}

// A search's, sed's or awk's words as its patterns or scripts and the words that name files: the first word that is no option is the
// script, unless an option `given` or `-f` gives one; a `valued` option takes the word after it. An option holding the sheet
// (`--include=<sheet>`) names a file, but for an `--exclude`.
fn split(args: &[String], given: &[&str], valued: &[&str]) -> (Vec<String>, Vec<String>) {
    let (mut scripts, mut files, mut plain) = (Vec::new(), Vec::new(), Vec::new());
    let mut from_option = false;
    let mut left = args.iter();
    while let Some(word) = left.next() {
        let long = word.split_once('=').filter(|(o, _)| given.contains(o));
        if let Some((_, script)) = long {
            scripts.push(script.to_owned());
            from_option = true;
        } else if given.contains(&word.as_str()) {
            scripts.extend(left.next().cloned());
            from_option = true;
        } else if word == "-f" || word == "--file" {
            files.extend(left.next().cloned());
            from_option = true;
        } else if valued.contains(&word.as_str()) {
            left.next();
        } else if !word.starts_with('-') {
            plain.push(word.clone());
        } else if !word.starts_with("--exclude") {
            files.push(word.clone());
        }
    }
    if !from_option && !plain.is_empty() {
        scripts.push(plain.remove(0));
    }
    files.extend(plain);
    (scripts, files)
}

// Whether a python, perl, ruby or node script opens the sheet: a string that is its path whole stands somewhere it is not merely text,
// or a shell command the script runs opens it. A use this cannot place counts as an opening.
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.mention_passes
fn script_opens(script: &str, python: bool, depth: usize) -> bool {
    let code = if python {
        tree::program::code(script)
    } else {
        script.to_owned()
    };
    let literal = quoted_spans(&code).into_iter().any(|(at, end)| {
        operand(&code[at + 1..end]) && used_as_file(&code, &code[..at], &code[end + 1..])
    });
    literal
        || RUNS
            .captures_iter(script)
            .map_while(Result::ok)
            .any(|c| in_shell(&c[2], depth - 1))
}

// Whether a string standing between `before` and `after` in `code` is used as a file: it is no text there, or, where it is bound to a
// name, one of the name's own uses is not.
fn used_as_file(code: &str, before: &str, after: &str) -> bool {
    let file = |before: &str, after: &str| {
        !TEXT_BEFORE.is_match(before).unwrap_or(false)
            && !TEXT_AFTER.is_match(after).unwrap_or(false)
    };
    let Some(name) = BOUND.captures(before).ok().flatten().and_then(|c| c.get(1)) else {
        return file(before, after);
    };
    let part = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices(name.as_str()).any(|(at, word)| {
        let (before, after) = (&code[..at], &code[at + word.len()..]);
        at != name.start()
            && !before.ends_with(part)
            && !after.starts_with(part)
            && file(before, after)
    })
}

// Whether the sheet's name is piped into an `xargs`, which hands it to its program as an operand.
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused
fn piped_to_xargs(cmd: &str) -> bool {
    tree::fed(cmd).iter().any(|(to, from)| {
        let mut run = words(to);
        let named = from.iter().flat_map(|f| words(&tree::shown(f)));
        let by_xargs = run[..command_at(&run)]
            .iter()
            .any(|w| name_of(w) == "xargs");
        run.extend(named.filter(|w| operand(w)));
        by_xargs && opens(&run, None, 1)
    })
}
