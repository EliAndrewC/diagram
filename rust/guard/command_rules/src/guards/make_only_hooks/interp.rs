// What a command writes through an interpreter, as the make-only guard reads it for a guard file: without it,
// `cd rust/guard/src/guards && python3 - <<'EOF' ... open(p,'w')` rewrites a guard source that the guard refuses to `sed -i`. Three
// readers, each over a part of the command that the walk does not read as a file written:
//
// - a Python program's body, which the walk's target carries once it is judged a writer: the files its string literals name, read by
//   `karo_tree_walk::tree::program` and re-exported here for the README and gate-write guards. A guard directory named counts
//   (`Path('rust/guard/src/guards') / name`).
// - a shell's body (`bash -c '...'`, `bash <<EOF`, `cat <<EOF | bash`): judged as a command of its own.
// - a Perl, Ruby or Node body (`-e '...'` or a heredoc): its literals are read as Python's are, none exempted as a read, and then the
//   paths it joins from pieces, by the program written in Python's spelling (`foreign`). A Perl program that only edits the text it is
//   handed names none (`edits`).
//
// A `for` loop's variable is read once for each of its first 20 words, so `for f in Makefile; do tee $f` writes the Makefile.

use std::borrow::Cow;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use karo_text::regex::Lazy;

use super::writes::without_stored_text;
use super::{edits, foreign, runs};
use crate::guards::guard_file_hooks::{held, named};
use karo_text::shape::{
    blank_heredocs, shell_quoted_spans, DELIMITER, DELIMITER_END, HEREDOC_LINE, HEREDOC_OPENS,
};
pub(super) use karo_tree_walk::tree::changes_files;
use karo_tree_walk::tree::program::commands::commands;
pub(crate) use karo_tree_walk::tree::program::{code, joined, program_names};
use karo_tree_walk::tree::walk_scripts;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{pattern}: {e}"))
}

// A shell's `-c` program, single- or double-quoted.
static SHELL_C: Lazy = Lazy::new(
    |t| t.contains("sh"),
    || {
        re(
            r#"(?:^|[\s;&|(])(?:\S*/)?(?:ba|da|z)?sh\s+(?:-[a-zA-Z]+\s+)*-[a-zA-Z]*c\s+(?:'([^']*)'|"((?:\\.|[^"\\])*)")"#,
        )
    },
);
// A Perl, Ruby or Node `-e` program.
static OTHER_E: Lazy = Lazy::new(
    |t| OTHERS.iter().any(|lang| t.contains(lang)),
    || {
        re(
            r#"(?:^|[\s;&|(])(?:\S*/)?(perl|ruby|node)\s+(?:-[a-zA-Z0-9]+\s+)*-[a-zA-Z]*e\s+(?:'([^']*)'|"((?:\\.|[^"\\])*)")"#,
        )
    },
);
// What a backslash keeps as written inside a shell's double quotes.
pub(super) static ESCAPED: LazyLock<Regex> = LazyLock::new(|| re(r#"\\([$`"\\])"#));
// A heredoc, its groups 1 the `-` of a `<<-`, 2 the delimiter, 3 the opener's words after it, 4 the body (`karo_tree_walk::tree::python`'s
// shape).
static HEREDOC: Lazy = Lazy::new(
    |t| t.contains("<<"),
    || {
        re(&format!(
            r#"(?sm){HEREDOC_OPENS}[ \t]*['"\\]?({DELIMITER})['"]?([^\n]*)\n(.*?){HEREDOC_LINE}\2{DELIMITER_END}"#
        ))
    },
);
// An interpreter a heredoc's text is piped to (`cat <<EOF | bash`).
static PIPED_TO: LazyLock<Regex> =
    LazyLock::new(|| re(r"\|\s*(?:\S*/)?(bash|sh|dash|zsh|perl|ruby|node)\b"));
// A `for` loop's variable and its words.
static FOR_LOOP: Lazy = Lazy::new(
    |t| t.contains("for"),
    || re(r"\bfor\s+([A-Za-z_]\w*)\s+in\s+([^;\n]*?)\s*(?:;|\n)\s*do\b"),
);
const SHELLS: [&str; 4] = ["bash", "sh", "dash", "zsh"];
pub(super) const OTHERS: [&str; 3] = ["perl", "ruby", "node"];
// How deep a body inside a body is read (`bash -c "bash -c ..."`): a guess, chosen to lie past any command seen.
pub(super) const DEPTH: usize = 3;

// A guard file, or a directory holding guard sources (a last part with no extension: `.../tests.rs` names a file, not a directory).
fn guard_path(p: &str) -> bool {
    let dir = !p.rsplit('/').next().unwrap_or(p).contains('.');
    !glued(p) && (held(p) || (dir && held(&format!("{p}/_"))))
}

// PROCESS: GUARD_EDIT_STATES_REASON.shell_route
// Whether a path is a tree's `rust/guard/...` name set under a directory inside that tree (`docs/process/rust/guard/...`): a program's
// reader joins each directory it binds with each name, and no such file is a guard's. A tree's root is none, whether it stands on disk
// with `rust/guard` or is a worktree still to be made (`.worktrees/<name>`, or a `.git` of its own).
fn glued(p: &str) -> bool {
    p.split_once("/rust/guard/").is_some_and(|(above, _)| {
        let above = Path::new(above);
        let holds = |a: &Path| a.join("rust/guard").is_dir();
        !holds(above)
            && !above.join(".git").exists()
            && !above.parent().is_some_and(|a| a.ends_with(".worktrees"))
            && above.ancestors().skip(1).any(holds)
    })
}

// A `cat` that stores a heredoc in a file under `/tmp`, its group 1 the file.
static STORES: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?:^|;|&&)\s*cat\s+>>?\s*(/tmp/[\w./-]+)\s*$"));

// `text`, made from the command, with each heredoc blanked that is only stored: its delimiter quoted, so nothing in it runs, and its
// file prose (`.md`, `.txt`), or named nowhere else in a command that globs nothing and starts no Python, so the command runs it
// nowhere. A call it spells is none the command makes; a script run later is read then. A text that stands twice is left as it is.
pub(super) fn without_unrun(cmd: &str, text: String) -> String {
    // a command that names what finds or loads its programs may have `cat` run something else
    if cmd.contains("PATH=") || cmd.contains("LD_") {
        return text;
    }
    HEREDOC
        .captures_iter(cmd)
        .map_while(Result::ok)
        .fold(text, |text, c| {
            let (Some(all), Some(word), Some(body)) = (c.get(0), c.get(2), c.get(4)) else {
                return text;
            };
            let line = cmd[..all.start()].rsplit('\n').next().unwrap_or("");
            let opener = format!("{line} {}", c.get(3).map_or("", |m| m.as_str()));
            let quoted = cmd[all.start()..word.start()].contains(['\'', '"', '\\']);
            let file = STORES.captures(opener.trim()).ok().flatten();
            let unrun = file.and_then(|f| f.get(1)).is_some_and(|f| {
                let name = f.as_str().rsplit('/').next().unwrap_or(f.as_str());
                let outside = [&cmd[..body.start()], &cmd[body.end()..]].concat();
                let idle = !outside.contains('*') && !outside.contains("python");
                name.ends_with(".md")
                    || name.ends_with(".txt")
                    || (idle && outside.matches(name).count() == 1)
            });
            // bash takes a backslash out of a delimiter, so such a text may end sooner than its spelling says
            if quoted
                && !word.as_str().contains('\\')
                && unrun
                && text.matches(body.as_str()).count() == 1
            {
                text.replacen(body.as_str(), " ", 1)
            } else {
                text
            }
        })
}

// PROCESS: GUARD_EDIT_STATES_REASON.shell_route
// `text`, made from the command, without each quoted word whose whole value - its adjacent strings joined, its `\n` a newline - is a
// `cat` storing a heredoc in prose under `/tmp`: `printf 'cat > /tmp/x.md <<'"'E'"'\n..\nE\n' | bash one.sh`. Run or not, a call
// spelled there is none the command makes. Its delimiter is quoted, its file `.md` or `.txt`, and no other escape or `%` may change
// what is printed.
pub(super) fn without_spelled_prose(cmd: &str, text: String) -> String {
    if cmd.contains("PATH=") || cmd.contains("LD_") || !cmd.contains("<<") {
        return text;
    }
    let mut words: Vec<(usize, usize, String)> = Vec::new();
    for (at, end) in shell_quoted_spans(&blank_heredocs(cmd)) {
        match words.last_mut() {
            Some(word) if word.1 + 1 == at => {
                word.1 = end;
                word.2.push_str(&cmd[at + 1..end]);
            }
            _ => words.push((at, end, cmd[at + 1..end].to_owned())),
        }
    }
    words.into_iter().fold(text, |text, (at, end, value)| {
        let value = value.replace("\\n", "\n");
        let raw = &cmd[at..=end];
        if !value.contains(['\\', '%']) && spells_prose(&value) && text.matches(raw).count() == 1 {
            text.replacen(raw, " ", 1)
        } else {
            text
        }
    })
}

// Whether `value` is wholly one storing of a heredoc in a prose file under `/tmp`, its delimiter quoted.
fn spells_prose(value: &str) -> bool {
    let line = value.split('\n').next().unwrap_or("");
    let Some((opens, delimiter)) = line.split_once("<<") else {
        return false;
    };
    let file = STORES.captures(opens.trim()).ok().flatten();
    delimiter
        .trim_start_matches('-')
        .trim_start()
        .starts_with(['\'', '"'])
        && file
            .and_then(|f| f.get(1))
            .is_some_and(|f| f.as_str().ends_with(".md") || f.as_str().ends_with(".txt"))
        && without_stored_text(value) != value
}

// `path`, asked of what a program run in `dir` names, but for a word that is no path. Every file under a crate's `src/` is a guard
// file, so in a program that stands there a lone `','` or an `open`'s `'w'` would be read as the file `src/w`. Below such a directory
// a name counts where it has an extension, holds a placeholder or a glob, or is a directory on disk (`Path('guards') / name`).
fn but_words(dir: Option<&str>, path: impl Fn(&str) -> bool) -> impl Fn(&str) -> bool {
    let within = dir
        .filter(|d| path(&format!("{d}/_")))
        .map(|d| format!("{d}/"));
    move |p| {
        path(p)
            && within
                .as_ref()
                .is_none_or(|d| !p.starts_with(d.as_str()) || spells_a_file(p))
    }
}

// Whether a path's last part is spelled as a file's, or is a directory that stands on disk. `_` is the name `joins` puts where a program
// computes one. The text between two strings (`'..').split('..')`) is read as a literal too, so a part holding what no file's name
// here holds, a parenthesis or a comma, is none.
fn spells_a_file(p: &str) -> bool {
    let last = p.rsplit('/').next().unwrap_or(p);
    let name = |c: char| c.is_alphanumeric() || "_.-+@~{}*".contains(c);
    let extension = last
        .rsplit_once('.')
        .is_some_and(|(stem, ext)| !stem.is_empty() && ext.starts_with(char::is_alphabetic));
    let placeholder = last
        .split('{')
        .skip(1)
        .any(|after| after.starts_with(|c: char| c == '_' || c.is_alphabetic()));
    let file = last == "_" || extension || placeholder || last.contains('*');
    (file && last.chars().all(name)) || Path::new(p).is_dir()
}

// Whether a program's string literals name a guard file it could write, run in `dir` (`/` when unknown); `reads` exempts the
// literals a Python program only reads.
pub(super) fn program_names_guard(body: &str, dir: Option<&str>, reads: bool) -> bool {
    let dir = dir.filter(|_| !moves(body));
    program_names(body, dir, reads, false, &but_words(dir, guard_path)).is_some()
}

// The first path a Perl, Ruby or Node program names, spelled whole or joined from pieces, that `wanted` takes.
pub(super) fn foreign_names(
    lang: &str,
    body: &str,
    dir: &str,
    wanted: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let dir = Some(dir).filter(|_| !moves(body));
    let named = |text: &str| program_names(text, dir, false, false, wanted);
    // asked last, of a program that names one, so no other is read for its words
    named(body)
        .or_else(|| named(&foreign::python(lang, body)))
        .filter(|_| lang != "perl" || !edits::only_edits(body))
}

// `text`, made from the command, without each Perl program that only edits what it is handed: the Python patterns would read a call its
// replacement text spells (`Path('Makefile').write_text(y)`) as one the command makes. Taken out only where it stands once.
pub(super) fn without_edits(cmd: &str, text: String) -> String {
    bodies(cmd).iter().fold(text, |text, body| match body {
        Body::Program { lang, text: b }
            if lang == "perl" && text.matches(b.as_str()).count() == 1 && edits::only_edits(b) =>
        {
            text.replacen(b.as_str(), " ", 1)
        }
        _ => text,
    })
}

// Whether a Perl, Ruby or Node program names a guard file.
pub(super) fn foreign_names_guard(lang: &str, body: &str, dir: &str) -> bool {
    let within = Some(dir).filter(|_| !moves(body));
    foreign_names(lang, body, dir, &but_words(within, guard_path)).is_some()
}

// A program with the paths it joins from pieces written whole, a guard file's among them; None where it joins none.
pub(super) fn joined_guard(body: &str, dir: Option<&str>) -> Option<String> {
    let dir = dir.filter(|_| !moves(body));
    joined(body, dir, &but_words(dir, guard_path))
}

// Whether a program changes its own directory (`os.chdir`, `os.fchdir`, `contextlib.chdir`). Where it stands then says nothing of
// where its relative literals land, so it is read from `/`, as one whose place is unknown, and is never freed as scratch: a program
// started in `/tmp` can `chdir` into a tree and write its Makefile.
fn moves(body: &str) -> bool {
    body.contains("chdir")
}

// Whether a program run in `dir` names a guard file it could write by its name, and none that is held: each such name lands in
// scratch, so the Python patterns over its body have nothing to overrule the walk with.
pub(super) fn program_names_scratch(body: &str, dir: Option<&str>) -> bool {
    !moves(body) && program_names_named(body, dir) && !program_names_guard(body, dir, true)
}

// Whether a program run in `dir` names a guard file it could write by its name alone, wherever it lands: the reading kept for a command
// that names a `CDPATH` or a `worktree add`, whose scratch paths may be a tree's.
pub(super) fn program_names_named(body: &str, dir: Option<&str>) -> bool {
    let by_name = |p: &str| {
        let dir = !p.rsplit('/').next().unwrap_or(p).contains('.');
        named(p) || (dir && named(&format!("{p}/_")))
    };
    let dir = dir.filter(|_| !moves(body));
    program_names(body, dir, true, false, &but_words(dir, by_name)).is_some()
}

// The interpreter a heredoc feeds: the command before its `<<` on the opener's line, else one the opener pipes it to.
fn fed(cmd: &str, start: usize, rest: &str) -> Option<String> {
    let line = cmd[..start].rsplit('\n').next().unwrap_or("");
    let part = line.rsplit(['|', ';', '&', '(']).next().unwrap_or("");
    let head = part
        .split_whitespace()
        .find(|w| !w.contains('=') && !matches!(*w, "sudo" | "env" | "exec" | "command"))
        .map(|h| h.rsplit('/').next().unwrap_or(h).to_owned());
    head.filter(|h| SHELLS.contains(&h.as_str()) || OTHERS.contains(&h.as_str()))
        .or_else(|| {
            PIPED_TO
                .captures(rest)
                .ok()
                .flatten()
                .and_then(|c| c.get(1))
                .map(|m| m.as_str().to_owned())
        })
}

// What an interpreter's body is written in: a shell's words, or the language of a program.
pub(super) enum Body {
    Shell(String),
    Program { lang: String, text: String },
}

// A heredoc that feeds a Perl, Ruby or Node program: its language and body, and its text whole from the start of the opener's line, which is
// `before` it and `after` it.
pub(super) struct Heredoc {
    pub(super) lang: String,
    pub(super) body: String,
    pub(super) whole: String,
    pub(super) before: String,
    pub(super) after: String,
}

// The heredocs of a command that feed such a program.
pub(super) fn heredocs(cmd: &str) -> Vec<Heredoc> {
    let read = |c: Captures| {
        let (all, after, body) = (c.get(0)?, c.get(3)?.as_str(), c.get(4)?.as_str());
        let lang = fed(cmd, all.start(), after).filter(|l| OTHERS.contains(&l.as_str()))?;
        let from = cmd[..all.start()]
            .rfind(['\n', '|', ';', '&', '('])
            .map_or(0, |i| i + 1);
        Some(Heredoc {
            lang,
            body: body.to_owned(),
            whole: cmd[from..all.end()].to_owned(),
            before: cmd[from..all.start()].to_owned(),
            after: after.to_owned(),
        })
    };
    let found = HEREDOC.captures_iter(cmd).map_while(Result::ok);
    found.filter_map(read).collect()
}

// The bodies a command hands an interpreter that is not Python.
pub(super) fn bodies(cmd: &str) -> Vec<Body> {
    let text = |c: &Captures, n: usize| c.get(n).map_or("", |m| m.as_str()).to_owned();
    let mut out: Vec<Body> = SHELL_C
        .captures_iter(cmd)
        .map_while(Result::ok)
        .map(|c| Body::Shell(text(&c, 1) + &text(&c, 2)))
        .collect();
    out.extend(
        OTHER_E
            .captures_iter(cmd)
            .map_while(Result::ok)
            .map(|c| Body::Program {
                lang: text(&c, 1),
                text: text(&c, 2) + &ESCAPED.replace_all(&text(&c, 3), "$1"),
            }),
    );
    for c in HEREDOC.captures_iter(cmd).map_while(Result::ok) {
        let start = c.get(0).map_or(0, |m| m.start());
        if let Some(lang) = fed(cmd, start, &text(&c, 3)) {
            let text = text(&c, 4);
            out.push(if SHELLS.contains(&lang.as_str()) {
                Body::Shell(text)
            } else {
                Body::Program { lang, text }
            });
        }
    }
    out
}

// A program as Python receives it: one whose first quote is escaped stands in a shell's double quotes, which take the backslash.
fn received(body: &str) -> Cow<'_, str> {
    match body.find(['\'', '"']) {
        Some(at) if body[..at].ends_with('\\') => ESCAPED.replace_all(body, "$1"),
        _ => body.into(),
    }
}

// PROCESS: GUARD_EDIT_STATES_REASON.shell_route
// Whether `judge` takes the command, started in `here`, or one that a Python program in it runs (`os.system('sed -i s/a/b/ Makefile')`)
// or a Perl, Ruby or Node one (`runs`), started where the program stands, at `lost` where that is unknown; `depth` counts the programs
// entered. A shell's body is entered for the programs it holds.
pub(crate) fn any_run(
    cmd: &str,
    here: &str,
    lost: &str,
    depth: usize,
    judge: &dyn Fn(&str, &str) -> bool,
) -> bool {
    if judge(cmd, here) {
        return true;
    }
    let holds = |lang: &&str| cmd.contains(*lang);
    if depth >= DEPTH || !(holds(&"python") || OTHERS.iter().any(holds)) {
        return false;
    }
    let inner = |run: &str, at: &str| any_run(run, at, lost, depth + 1, judge);
    run_by_programs(cmd, here, lost)
        .iter()
        .any(|(run, at)| inner(run, at))
        || bodies(cmd)
            .iter()
            .any(|body| matches!(body, Body::Shell(text) if inner(text, here)))
}

// Each command line that a Python, Perl, Ruby or Node program in the command runs, with the directory the program stands in, `lost`
// where unknown.
pub(crate) fn run_by_programs(cmd: &str, here: &str, lost: &str) -> Vec<(String, String)> {
    let home = std::env::var("HOME").unwrap_or_default();
    let mut out: Vec<(String, String)> = Vec::new();
    if cmd.contains("python") {
        let ran = walk_scripts(cmd, Some(here), "", &home).targets;
        let of = ran
            .iter()
            .filter_map(|t| Some((t.program.as_deref()?, t.path.as_deref().unwrap_or(lost))));
        out.extend(of.flat_map(|(body, at)| {
            commands(&received(body))
                .into_iter()
                .map(|run| (run, at.to_owned()))
        }));
    }
    let others = runs::run_by(cmd, here, &home).into_iter();
    out.extend(others.map(|(at, run)| (run, at.unwrap_or_else(|| lost.to_owned()))));
    out
}

// A block's `do` or `done` at a command position, so that `echo done` closes none.
static BLOCK_WORD: LazyLock<Regex> = LazyLock::new(|| re(r"(?:^|[;&\n({])[ \t]*(do|done)\b"));
// The files a stored heredoc may be that no shell runs as a script.
const DATA_FILES: [&str; 8] = [
    ".rs", ".py", ".md", ".txt", ".json", ".jsonl", ".toml", ".csv",
];

// One `for` loop: its variable, its words, and the bytes from its `for` to the `done` that closes it (to the text's end where none does).
struct Loop {
    var: String,
    words: String,
    start: usize,
    end: usize,
}

// `cmd` with spaces in place of each heredoc that a `cat` only stores in a data file under `/tmp`, its delimiter quoted: a loop spelled
// there is none the command runs. Not of a file the command hands a shell (`bash /tmp/x.json`).
fn shell_text(cmd: &str) -> String {
    let mut text = cmd.to_owned();
    for c in HEREDOC.captures_iter(cmd).map_while(Result::ok) {
        let (Some(all), Some(word), Some(body)) = (c.get(0), c.get(2), c.get(4)) else {
            continue;
        };
        let line = cmd[..all.start()].rsplit('\n').next().unwrap_or("");
        let opener = format!("{line} {}", c.get(3).map_or("", |m| m.as_str()));
        let quoted = cmd[all.start()..word.start()].contains(['\'', '"', '\\']);
        let file = STORES.captures(opener.trim()).ok().flatten();
        let name = file.and_then(|f| f.get(1)).map_or("", |f| f.as_str());
        let data = DATA_FILES.iter().any(|e| name.ends_with(e));
        if quoted && data && !shelled(cmd, name) {
            text.replace_range(body.range(), &" ".repeat(body.as_str().len()));
        }
    }
    text
}

// Whether a shell, or `source`, is handed the file of this name.
fn shelled(cmd: &str, file: &str) -> bool {
    let name = fancy_regex::escape(file.rsplit('/').next().unwrap_or(file));
    re(&format!(
        r"(?:^|[;&|(\n])[ \t]*(?:(?:\S*/)?(?:ba|da|z)?sh|source|\.)[ \t][^;&|\n]*{name}"
    ))
    .is_match(cmd)
    .unwrap_or(true)
}

fn loops(cmd: &str) -> Vec<Loop> {
    let text = shell_text(cmd);
    FOR_LOOP
        .captures_iter(&text)
        .map_while(Result::ok)
        .map(|c| {
            let group = |n: usize| c.get(n).map_or("", |m| m.as_str()).to_owned();
            let (start, opened) = c.get(0).map_or((0, 0), |m| (m.start(), m.end()));
            let mut deep = 1;
            let end = BLOCK_WORD
                .captures_iter(&text[opened..])
                .map_while(Result::ok)
                .find_map(|w| {
                    let word = w.get(1)?;
                    deep += if word.as_str() == "do" { 1 } else { -1 };
                    (deep == 0).then(|| opened + word.end())
                });
            Loop {
                var: group(1),
                words: group(2),
                start,
                end: end.unwrap_or(text.len()),
            }
        })
        .collect()
}

// PROCESS: GUARD_EDIT_STATES_REASON.shell_route
// The command once for each of the first 20 words of each `for` loop, the loop's variable replaced by the word (`$f`, `${f}`, `"$f"`),
// and each of those once more for the words of a loop inside it, `DEPTH` loops deep. Loops side by side are not multiplied together:
// a path holds the variables of the loops around it alone, and every combination of a command's loops ran past 240 s (S2811).
pub(super) fn loop_expansions(cmd: &str) -> Vec<String> {
    let mut out = Vec::new();
    for at in 0..loops(cmd).len() {
        expand(cmd, at, 1, &mut out);
    }
    out
}

// A loop's variable as a command spells its use.
fn variable(name: &str) -> Regex {
    re(&format!(
        r#""\$\{{{name}\}}"|"\${name}"|\$\{{{name}\}}|\${name}\b"#
    ))
}

fn unquoted(word: &str) -> &str {
    word.trim_matches(|ch| ch == '"' || ch == '\'')
}

// `text`, the reading of the loop `at`, with the variable of each loop done before that one starts replaced by its last word, which is
// what the shell leaves in it: `for d in scripts; do :; done; for f in make; do tee $d/$f/gate.mk; done`.
fn settled(text: String, at: usize) -> String {
    let all = loops(&text);
    let start = all.get(at).map_or(0, |l| l.start);
    let mut done: Vec<&Loop> = all.iter().filter(|l| l.end <= start).collect();
    // the latest first: of two that share a name, its word is the one left
    done.sort_by_key(|l| std::cmp::Reverse(l.end));
    done.iter().fold(text.clone(), |text, l| {
        let Some(word) = l.words.split_whitespace().last() else {
            return text;
        };
        let (before, after) = text.split_at(l.end);
        let after = variable(&l.var).replace_all(after, unquoted(word));
        format!("{before}{after}")
    })
}

// The readings of the loop `at` (its place among `cmd`'s loops, which replacing a variable leaves as it was).
fn expand(cmd: &str, at: usize, level: usize, out: &mut Vec<String>) {
    let all = loops(cmd);
    let Some(l) = all.get(at) else {
        return;
    };
    let var = variable(&l.var);
    for word in l.words.split_whitespace().take(20) {
        let expanded = var.replace_all(cmd, unquoted(word)).into_owned();
        if expanded == cmd {
            continue;
        }
        let expanded = settled(expanded, at);
        if level < DEPTH {
            let inner = loops(&expanded);
            if let Some(outer) = inner.get(at) {
                for (j, n) in inner.iter().enumerate() {
                    if n.start > outer.start && n.start < outer.end {
                        expand(&expanded, j, level + 1, out);
                    }
                }
            }
        }
        out.push(expanded);
    }
}
