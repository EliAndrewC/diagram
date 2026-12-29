// The command lines a Perl, Ruby or Node program runs, read by the one reader of a Python program's
// (`karo_tree_walk::tree::program::commands`): the program is rewritten in Python's spelling, each call that runs a command as `system(..)`
// or `run([..])`. Without it `perl -e 'system("sed -i s/a/b/ README.md")'` writes what the same line in a shell is refused.
//
// Read: the calls of `ARGVS` and `LINES`, with or without parentheses, backquotes, `qx` and `%x`, a `cwd` or a `chdir`, a name bound once,
// a sum, and a string's variables. A call that writes, moves or removes a file itself (`TOOLS`, `open` in a write mode) is read as the
// shell's line that does the same. Not read: a function's parameter, a method of a path object, and a regex holding a quote. The text made
// is never run.
// PROCESS: GUARD_EDIT_STATES_REASON.shell_route
// PROCESS: README_WRITTEN_BY_GM.destination_judged

use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_text::regex::Lazy;
use karo_tree_walk::tree::program::commands::commands;
use karo_tree_walk::tree::walk_scripts;

use super::edits::only_edits;
use super::foreign::{variable, word, DECLARES};
use super::interp::{heredocs, ESCAPED, OTHERS};

// The calls handed a program and its words, or one line alone, and those whose first argument is the line. CONVENTION: the languages'
// own names.
const ARGVS: [&str; 10] = [
    "system",
    "exec",
    "spawn",
    "spawnSync",
    "execFile",
    "execFileSync",
    "capture2",
    "capture2e",
    "capture3",
    "popen2",
];
const LINES: [&str; 3] = ["exec", "execSync", "popen"];
// The calls that change a file themselves, each by the shell's tool that does the same, and how many of its arguments name files (0 for
// each). CONVENTION: the languages' own names. Ruby's count only behind `RUBY_FILES`: `f.write('x')` names no file.
// PROCESS: NONE
const TOOLS: [(&str, &str, usize); 30] = [
    ("writeFile", "tee", 1),
    ("truncate", "tee", 1),
    ("truncateSync", "tee", 1),
    ("writeFileSync", "tee", 1),
    ("appendFile", "tee", 1),
    ("appendFileSync", "tee", 1),
    ("createWriteStream", "tee", 1),
    ("copyFile", "cp", 2),
    ("copyFileSync", "cp", 2),
    ("cpSync", "cp", 2),
    ("renameSync", "mv", 2),
    ("unlinkSync", "rm", 1),
    ("rmSync", "rm", 1),
    ("write", "tee", 1),
    ("binwrite", "tee", 1),
    ("rename", "mv", 2),
    ("copy", "cp", 2),
    ("copy_file", "cp", 2),
    ("move", "mv", 2),
    ("cp", "cp", 2),
    ("cp_r", "cp", 2),
    ("mv", "mv", 2),
    ("unlink", "rm", 0),
    ("delete", "rm", 0),
    ("rm", "rm", 0),
    ("rm_f", "rm", 0),
    ("rm_r", "rm", 0),
    ("rm_rf", "rm", 0),
    ("remove", "rm", 0),
    ("touch", "touch", 0),
];
const RUBY_FILES: [&str; 3] = ["File.", "IO.", "FileUtils."];
// The names among them that a Perl program, and a Node one, has for a file; another of its calls so named (a map's `delete`) is none.
const PERL_FILES: [&str; 5] = ["rename", "copy", "move", "unlink", "truncate"];
const NODE_FILES: [&str; 5] = ["rename", "unlink", "rm", "cp", "truncate"];
// The words that end the arguments of a call written without parentheses.
const ENDS: [&str; 7] = ["or", "and", "if", "unless", "while", "until", "do"];
// The name of a command's nth foreign program, where its Python stand-in holds it.
const STANDS: &str = "karo_foreign_";

// A Perl, Ruby or Node program given as a word, its groups 1 the language, 2 and 3 the text in single or double quotes. A quote that a
// single-quoted text spells (`'\''`) is part of it, and an option may hold a value (`-MFile::Copy`).
static GIVEN: Lazy = Lazy::new(
    |t| OTHERS.iter().any(|lang| t.contains(lang)),
    || {
        let text = r#"(?:'((?:[^']|'\\''|'"'"')*)'|"((?:\\.|[^"\\])*)")"#;
        let e = r"(?:-[a-zA-Z0-9]*[eE]|-p|--eval|--print)";
        karo_text::regex::build(&format!(
            r"(?<![\w.-])(perl|ruby|node)\s+(?:-[\w:=,./-]+\s+)*?{e}[\s=]*{text}"
        ))
        .unwrap_or_else(|e| unreachable!("{e}"))
    },
);
static LANGUAGE: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"(?<![\w.-])(?:perl|ruby|node)(?![\w.-])[^|;&\n]*")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// Each command line that the Perl, Ruby and Node programs of `cmd` run, with where its program stands (None where unknown). A Python
// stand-in takes each program's place, so the walk that places a Python program places it, and one that is only text is none.
pub(super) fn run_by(cmd: &str, here: &str, home: &str) -> Vec<(Option<String>, String)> {
    let mut programs: Vec<(String, String)> = Vec::new();
    let mut stand = |lang: &str, text: String, quote: &str| {
        programs.push((lang.to_owned(), text));
        let n = programs.len() - 1;
        format!("python3 -c {quote}os.system({STANDS}{n}_){quote}")
    };
    let mut text = cmd.to_owned();
    // a program given as a word reads its heredoc as data
    let fed = heredocs(cmd).into_iter();
    for h in fed.filter(|h| !GIVEN.is_match(&h.before)) {
        // the opener's line with no heredoc, its interpreter put down to the stand-in
        let line = format!("{}{}", h.before, h.after);
        let put = LANGUAGE.replace(&line, |_: &fancy_regex::Captures| {
            stand(&h.lang, h.body.clone(), "'")
        });
        text = text.replacen(&h.whole, &put, 1);
    }
    let text = GIVEN.replace_all(&text, |c: &fancy_regex::Captures| {
        let group = |n: usize| c.get(n).map_or("", |m| m.as_str());
        match c.get(2) {
            Some(plain) => {
                let own = plain.as_str().replace(r"'\''", "'");
                stand(group(1), own.replace(r#"'"'"'"#, "'"), "'")
            }
            None => {
                let own = ESCAPED.replace_all(group(3), "$1").into_owned();
                stand(group(1), own, "\"")
            }
        }
    });
    if programs.is_empty() {
        return Vec::new();
    }
    let placed = walk_scripts(&text, Some(here), "", home).targets;
    let mut out = Vec::new();
    for (n, (lang, body)) in programs.iter().enumerate() {
        // a Perl program that only edits the text it is handed runs nothing: a backquote in it is its pattern's
        if lang == "perl" && only_edits(body) {
            continue;
        }
        // the stand-in alone: a Python program that holds one in a string only writes it
        let name = format!("os.system({STANDS}{n}_)");
        let holds = |p: &Option<String>| p.as_deref().is_some_and(|p| p.trim() == name);
        for t in placed.iter().filter(|t| holds(&t.program)) {
            let lines = commands(&python(lang, body, true));
            out.extend(lines.into_iter().map(|run| (t.path.clone(), run)));
        }
    }
    out
}

// What a string is to its language: text alone, text that holds variables, words, or a command line it runs.
#[derive(Clone, Copy, PartialEq)]
enum Quote {
    Plain,
    Reads,
    Words,
    Runs,
}

// The string `rest` opens with: what it is, its text, and how much of `rest` it takes.
fn literal<'a>(lang: &str, rest: &'a str) -> Option<(Quote, &'a str, usize)> {
    use Quote::{Plain, Reads, Runs, Words};
    let marks: &[(&str, Quote)] = match lang {
        "perl" => &[("qq", Reads), ("qx", Runs), ("qw", Words), ("q", Plain)],
        "ruby" => &[
            ("%Q", Reads),
            ("%x", Runs),
            ("%w", Words),
            ("%W", Words),
            ("%q", Plain),
        ],
        _ => &[],
    };
    let open = rest.chars().next()?;
    let (quote, mark) = match open {
        '\'' => (Plain, 0),
        '"' if lang == "node" => (Plain, 0),
        '"' => (Reads, 0),
        '`' if lang == "node" => (Reads, 0),
        '`' => (Runs, 0),
        _ => marks
            .iter()
            .find(|(m, _)| {
                rest.strip_prefix(m)
                    .is_some_and(|r| r.starts_with(|c| "([{<|!/~^\"'".contains(c)))
            })
            .map(|(m, quote)| (*quote, m.len()))?,
    };
    let open = rest[mark..].chars().next()?;
    let text = held(&rest[mark + 1..], open);
    Some((quote, text, (mark + text.len() + 2).min(rest.len())))
}

// The text up to what closes `open`, past the brackets of its kind inside it.
fn held(rest: &str, open: char) -> &str {
    let close = match open {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        '<' => '>',
        c => c,
    };
    let (mut depth, mut escaped) = (0_usize, false);
    let end = rest.find(|c| {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == close {
            if depth == 0 {
                return true;
            }
            depth -= 1;
        } else if c == open {
            depth += 1;
        }
        false
    });
    &rest[..end.unwrap_or(rest.len())]
}

// A string's text as Python's f-string, a variable in it a field, and what is no plain name a field that cannot be read.
fn spelled(lang: &str, quote: Quote, text: &str) -> String {
    let opens = match lang {
        _ if quote == Quote::Plain => "\0",
        "perl" => "$",
        "ruby" => "#{",
        _ => "${",
    };
    let (mut out, mut rest) = ("f\"".to_owned(), text);
    while let Some(c) = rest.chars().next() {
        if let Some(after) = rest.strip_prefix(opens) {
            let (name, left) = if lang == "perl" {
                variable(after)
            } else {
                after.split_once('}').unwrap_or((after, ""))
            };
            if left.len() < after.len() {
                let plain = name.chars().all(word) && !name.is_empty();
                out.push_str(&format!("{{{}}}", if plain { name } else { "0" }));
                rest = left;
                continue;
            }
        }
        rest = &rest[c.len_utf8()..];
        match (c, rest.chars().next()) {
            ('\\', Some(n)) => {
                rest = &rest[n.len_utf8()..];
                match n {
                    'n' | 't' | '\\' | '"' | '\n' => out.extend([c, n]),
                    '{' | '}' => out.extend([n, n]),
                    _ if n.is_alphanumeric() => out.extend([c, c, n]),
                    _ => out.push(n),
                }
            }
            ('\\', None) => {}
            ('"', _) => out.push_str("\\\""),
            ('\n', _) => out.push_str("\\n"),
            ('{' | '}', _) => out.extend([c, c]),
            _ => out.push(c),
        }
    }
    out + "\""
}

// The length of the word a text starts with.
fn word_len(rest: &str) -> usize {
    rest.find(|c| !word(c)).unwrap_or(rest.len())
}

// The length of the comment a text starts with, `fresh` where white space or nothing stands before it; 0 where none does.
fn comment(lang: &str, rest: &str, fresh: bool) -> usize {
    if lang == "node" && rest.starts_with("/*") {
        return rest.find("*/").map_or(rest.len(), |at| at + 2);
    }
    let opens = if lang == "node" {
        rest.starts_with("//")
    } else {
        fresh && rest.starts_with('#')
    };
    if opens {
        rest.find('\n').unwrap_or(rest.len())
    } else {
        0
    }
}

// The program of `lang` in Python's spelling. With `calls`, each call that runs a command is put down before its own arguments, which are
// read on, so that one inside them (a callback's) is put down too.
fn python(lang: &str, body: &str, calls: bool) -> String {
    let (perl, node) = (lang == "perl", lang == "node");
    let (mut out, mut at) = (String::with_capacity(body.len()), 0);
    while let Some(c) = body[at..].chars().next() {
        let rest = &body[at..];
        let skipped = comment(lang, rest, !out.ends_with(|b: char| !b.is_whitespace()));
        if skipped > 0 {
            at += skipped;
        } else if let Some((quote, text, len)) = literal(lang, rest) {
            match quote {
                Quote::Words => {
                    let words = text.split_whitespace();
                    let words: Vec<_> = words.map(|w| spelled(lang, Quote::Plain, w)).collect();
                    out.push_str(&format!("[{}]", words.join(",")));
                }
                Quote::Runs if calls => {
                    out.push_str(&format!("system({})", spelled(lang, Quote::Reads, text)));
                }
                Quote::Runs => out.push('_'),
                _ => out.push_str(&spelled(lang, quote, text)),
            }
            at += len;
        } else if word(c) {
            let len = word_len(rest);
            let (name, after) = rest.split_at(len);
            if !DECLARES.contains(&name) {
                let call = calls
                    .then(|| called(lang, name, after).or_else(|| changed(lang, &out, name, after)))
                    .flatten();
                out.push_str(call.as_deref().unwrap_or(name));
                at += len;
            } else {
                at += rest.len() - after.trim_start().len();
            }
        } else if perl && matches!(c, '$' | '@') {
            // a name behind its sigil is a variable, whatever it spells
            let len = word_len(&rest[1..]);
            out.push_str(&rest[1..=len]);
            at += 1 + len;
        } else if node && rest.starts_with("...") {
            out.push('*');
            at += 3;
        } else {
            out.push(match c {
                '.' if perl => '+',
                '{' | '}' => ';',
                '#' | '\\' => ' ',
                _ => c,
            });
            at += c.len_utf8();
        }
    }
    out
}

// The call of `name`, its arguments in `after`, as the Python calls that run the same command, or go to the same directory; None where it
// does neither.
fn called(lang: &str, name: &str, after: &str) -> Option<String> {
    let line = LINES.contains(&name) && (name != "exec" || lang == "node");
    if !line && !ARGVS.contains(&name) && name != "chdir" {
        return None;
    }
    let given = handed(lang, after)?;
    let (mut words, mut dir) = (Vec::new(), String::new());
    for arg in given {
        // an option's object, or a hash of variables, holds keywords and no word
        let object = arg.strip_prefix('{');
        for part in object.map_or_else(|| vec![arg], |o| arguments(lang, o, true)) {
            let key = &part[..word_len(part)];
            let value = part[key.len()..].trim_start().strip_prefix(':');
            match value.filter(|v| !key.is_empty() && !v.starts_with(':')) {
                Some(v) if matches!(key, "cwd" | "chdir") => {
                    dir = format!(",cwd={}", python(lang, v.trim(), false));
                }
                None if object.is_some() && key == "cwd" => ",cwd=cwd".clone_into(&mut dir),
                // a list unpacked among the arguments (Ruby's `*c`) adds its words, as one named does
                None if object.is_none() => {
                    let word = python(lang, part.trim_start_matches('*'), false);
                    words.push(format!("({word})"));
                }
                _ => {}
            }
        }
    }
    let first = words.first()?;
    Some(if name == "chdir" {
        format!("chdir({first});")
    } else if line || words.len() == 1 {
        // one argument is a line for a shell, or a list of words
        format!("system({first}{dir});run([]+{first}{dir});")
    } else {
        format!("run([]+{}{dir});", words.join("+"))
    })
}

// The arguments of the call whose name stands before `after`; None where it is a name bound, or a key, and no call.
fn handed<'a>(lang: &str, after: &'a str) -> Option<Vec<&'a str>> {
    let start = after.trim_start();
    match start.strip_prefix('(') {
        Some(inner) => Some(arguments(lang, inner, true)),
        None if lang == "node" || start.starts_with(['=', ':']) => None,
        None => Some(arguments(lang, start, false)),
    }
}

// The call of `name`, behind the text `out`, as the shell's line that changes the same files, in Python's spelling; None where it changes none.
fn changed(lang: &str, out: &str, name: &str, after: &str) -> Option<String> {
    let qualified = || RUBY_FILES.iter().any(|m| out.ends_with(m));
    let word = |a: &&str| format!("({})", python(lang, a, false));
    // Ruby's `open` is a call of its own as well; an object's method so named (`x.open`) opens no file named here
    let opens = match lang {
        "perl" => name == "open",
        "ruby" => {
            matches!(name, "open" | "new")
                && (qualified() || (name == "open" && !out.ends_with('.')))
        }
        _ => matches!(name, "open" | "openSync"),
    };
    if opens {
        let args = handed(lang, after)?;
        let mode = args.get(1)?.trim_matches(['\'', '"']);
        if lang != "perl" {
            // an encoding may stand behind the mode (`w:utf-8`)
            let mode = mode.split(':').next().unwrap_or(mode);
            let writes = mode.len() < 4 && mode.contains(['w', 'a', 'x', '+']);
            return writes.then(|| format!("run([\"tee\"]+{});", word(&args[0])));
        }
        // `open(F, ">f")` and `open(F, "| cmd")` spell the shell's own redirect and pipe; past a mode stands the file, or the command
        let Some(third) = args.get(2) else {
            return Some(format!("system({});", word(&args[1])));
        };
        if mode.contains('|') {
            let words: Vec<_> = args[2..].iter().map(word).collect();
            return Some(format!("system({0});run([]+{0});", words[0]))
                .filter(|_| words.len() == 1)
                .or_else(|| Some(format!("run([]+{});", words.join("+"))));
        }
        return mode
            .starts_with(['>', '+'])
            .then(|| format!("system(\": > \"+{});", word(third)));
    }
    let known = match lang {
        "perl" => PERL_FILES.contains(&name),
        "ruby" => qualified(),
        _ => name.contains(char::is_uppercase) || NODE_FILES.contains(&name),
    };
    let (_, tool, files) = TOOLS.iter().find(|(n, ..)| known && *n == name)?;
    let args = handed(lang, after)?;
    // Node hands a removal its options or a callback after the file
    let most = if *files == 0 && lang != "node" {
        args.len()
    } else {
        (*files).max(1)
    };
    let words: Vec<_> = args.iter().take(most).map(word).collect();
    (!words.is_empty()).then(|| format!("run([\"{tool}\"]+{});", words.join("+")))
}

// The arguments a text starts with, up to the bracket that closes them or, where none opened them, to the end of their statement; none
// is empty.
fn arguments<'a>(lang: &str, rest: &'a str, opened: bool) -> Vec<&'a str> {
    let (mut out, mut depth, mut from, mut at) = (Vec::new(), 0_usize, 0, 0);
    while let Some(c) = rest[at..].chars().next() {
        let here = &rest[at..];
        if let Some((_, _, len)) = literal(lang, here) {
            at += len;
            continue;
        }
        let len = word_len(here);
        if depth == 0 {
            let done = match c {
                ')' | ']' | '}' => true,
                _ if opened => false,
                ';' | '|' | '&' => true,
                '\n' => !rest[from..at].trim().is_empty(),
                _ => ENDS.contains(&&here[..len]),
            };
            if done {
                break;
            }
            if c == ',' {
                out.push(&rest[from..at]);
                from = at + 1;
            }
        }
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        at += match c {
            '$' | '@' => 1 + word_len(&here[1..]),
            _ => len.max(c.len_utf8()),
        };
    }
    out.push(&rest[from..at]);
    out.into_iter()
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .collect()
}

#[cfg(test)]
mod tests;
