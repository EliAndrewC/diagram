// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.conflict_refused
//
// `conflict-marker-hooks` (feature 241; ported from the shell of the same name, feature 449 T023): A `git add` OR `git commit` THAT WOULD
// STAGE AN UNRESOLVED MERGE CONFLICT IS REFUSED. Twice in one day a conflicted merge was committed with its markers in it (the GM,
// 2026-09-13), and history here is never rewritten, so a marker that lands stays. What counts is the TRIPLE `git merge` leaves, in order,
// at column 0; there is deliberately no fenced-block exemption, because git writes its markers wherever the conflict falls. What a command
// would stage is asked of git (`add --dry-run`), never enumerated. `CONFLICT_MARKERS_OK` with a reason is the escape, in the command or, for
// a file that must show a triple, at the start of a line in its first 40.
//
// 477 T578: what a hand resolution leaves - two of the three markers in their order, the closer deleted - counts too, and a commit
// is judged by its staged copies (`index_conflicted`) as well as its work-tree files: 1ca33c1dc9, a merge's commit, carried a plan.md
// with two openers and a middle and no closer, which neither read saw.
//
// Plan T023's decisions: (a) the guard's half of `lib/hm_conflict.py` in-process; (b) that file stays for the push's `--tracked`, `--list`
// and `--selftest` until T051.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};

use crate::protocol::{Answer, Event, Guard};
use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::listed::capped;
use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::shape::shlex;
use l7r_base::spelled::names;
use l7r_base::state::field;
use l7r_base::tool::{ask, ask_git_private};
use l7r_tree_walk::tree::written::{acts, Act};
use l7r_tree_walk::tree::{steps, Step};

// The guard.
pub const GUARD: Guard = Guard {
    name: "conflict-marker-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// The file-level exemption's marker.
// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.file_declares
pub const EXEMPT: &str = "CONFLICT_MARKERS_OK:";
// How far down a file the exemption may stand.
// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.file_declares
pub const HEAD_LINES: usize = 40;

static VARIABLE: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r"\$(?:\{([A-Za-z_][A-Za-z0-9_]*)\}|([A-Za-z_][A-Za-z0-9_]*))")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// A real file-level exemption stands at the START of its line, with two words of reason, not a `<placeholder>`: a mention is no declaration.
pub(crate) fn declares_exemption(line: &str) -> bool {
    exemption_reason(line).is_some()
}

// The reason a real file-level exemption states, or None.
// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.file_declares
#[must_use]
pub fn exemption_reason(line: &str) -> Option<String> {
    let line = line.trim();
    let line = line.strip_prefix("<!--").unwrap_or(line);
    let start = line.trim_start_matches(|c: char| c.is_whitespace() || "#*:/;-".contains(c));
    let said = start.strip_prefix(EXEMPT)?;
    // a comment's closer is no word of the reason
    let reason = said.trim_end_matches("-->").trim_end_matches("*/").trim();
    (!reason.starts_with('<') && reason.split_whitespace().count() >= 2).then(|| reason.to_owned())
}

// Two of the triple's three markers, in their order, at column 0, unless the file claims its exemption: the whole triple, or
// what a hand resolution left of it - an opener and the middle with the closer deleted (1ca33c1dc9's plan.md, 477 T578), an
// opener and a closer, or the middle and a closer. A lone marker is prose, and a lone middle a Markdown underline.
// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.conflict_refused
#[must_use]
pub fn has_conflict(text: &str) -> bool {
    let (open, mid, close) = ("<".repeat(7), "=".repeat(7), ">".repeat(7));
    if text.lines().take(HEAD_LINES).any(declares_exemption) {
        return false;
    }
    let (mut opened, mut middle) = (false, false);
    for line in text.lines() {
        if line.starts_with(&open) {
            opened = true;
        } else if line.trim_end() == mid {
            if opened {
                return true;
            }
            middle = true;
        } else if line.starts_with(&close) && (opened || middle) {
            return true;
        }
    }
    false
}

// Which of these carry a conflict; unreadable as text - binary, a directory, gone - is skipped.
#[must_use]
pub fn conflicted(paths: &BTreeSet<String>) -> Vec<String> {
    paths
        .iter()
        .filter(|p| std::fs::read_to_string(p).is_ok_and(|t| has_conflict(&t)))
        .cloned()
        .collect()
}

// The variables a command has set where it is read, by name.
type Vars = BTreeMap<String, String>;

// A token with each variable the command has set by then put in, its name read whole (`$DIR` is no `$D`); any other left as written.
fn expand(token: &str, vars: &Vars) -> String {
    VARIABLE
        .replace_all(token, |c: &Captures| {
            let name = c.get(1).or_else(|| c.get(2)).map_or("", |g| g.as_str());
            vars.get(name).map_or(&c[0], String::as_str).to_owned()
        })
        .into_owned()
}

// The words that may stand before a simple command's assignments.
const LEADING: [&str; 15] = [
    "if", "then", "elif", "else", "while", "until", "do", "{", "!", "time", "export", "declare",
    "local", "readonly", "typeset",
];

// A word that assigns, as its name and value.
fn assignment(word: &str) -> Option<(String, String)> {
    let (name, value) = word.split_once('=')?;
    let named = !name.starts_with(|c: char| c.is_ascii_digit())
        && !name.is_empty()
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    named.then(|| (name.to_owned(), value.to_owned()))
}

// What a command of nothing but assignments sets in its shell (`D=x`, `export D=x`); None where it runs a command, which alone is
// given the assignments before it.
fn assigns(toks: &[String]) -> Option<Vars> {
    let words = toks
        .iter()
        .skip_while(|t| LEADING.contains(&t.as_str()) || t.starts_with('-'));
    words.map(|t| assignment(t)).collect()
}

// `git -C <repo> <args>`'s lines, read on a private index: a work-tree diff, and every `add --dry-run`, takes the tree's index lock,
// and the dry run died where another held it, so a conflict went unseen (451 T446).
fn git_lines(repo: &str, args: &[&str]) -> Vec<String> {
    let dir = if Path::new(repo).is_dir() { repo } else { "." };
    ask_git_private(Path::new(dir), repo, args)
        .out
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

// The top of the repository `repo` stands in, `repo` itself where git names none: every path git lists below is named from it,
// not from the subdirectory git ran in (490 T94: `cd sub && git add -A` was read as `sub/a.md` for the top's `a.md`).
fn top(repo: &str) -> String {
    let dir = if Path::new(repo).is_dir() { repo } else { "." };
    let said = ask(
        Path::new(dir),
        "git",
        &["-C", repo, "rev-parse", "--show-toplevel"],
        "",
    );
    let named = said.out.trim();
    if named.is_empty() { repo } else { named }.to_owned()
}

fn joined(base: &str, tail: &str) -> String {
    Path::new(base).join(tail).to_string_lossy().into_owned()
}

// What `git add`, by asking its dry run, would stage: `.` stays scoped, a directory expands, and -A and -u mean what git means by them.
fn added(repo: &str, args: &[String]) -> Vec<String> {
    let mut all = vec!["add", "--dry-run", "--ignore-missing"];
    all.extend(args.iter().map(String::as_str));
    let top = top(repo);
    git_lines(repo, &all)
        .iter()
        .filter_map(|l| {
            let line = l.trim();
            let tail = line
                .strip_prefix("add '")
                .or_else(|| line.strip_prefix("remove '"))?;
            Some(joined(&top, tail.strip_suffix('\'')?))
        })
        .collect()
}

// What a `git commit`'s words ask for, each option's value read past.
#[derive(Default)]
struct Asked<'a> {
    // `-a` or `--all`: every tracked change of the work tree is staged first
    all: bool,
    // `-i` or `--include`: the paths are committed beside what is staged, not alone
    include: bool,
    dry: bool,
    paths: Vec<&'a str>,
}

// A commit's long options that take the next word as their value (`git commit -h`, 2.53).
const LONG_VALUED: [&str; 11] = [
    "--message",
    "--file",
    "--author",
    "--date",
    "--reuse-message",
    "--reedit-message",
    "--fixup",
    "--squash",
    "--template",
    "--trailer",
    "--cleanup",
];

// The words of a commit: an option's value is no pathspec and holds no flag, whether it is the next word (`-C HEAD`, 490 T93; `-am x`)
// or the rest of its own (`-m"a fix"`, 495 T19); past a `--` every word is a path.
fn asked(args: &[String]) -> Asked<'_> {
    let (mut out, mut words) = (Asked::default(), args.iter().map(String::as_str));
    while let Some(w) = words.next() {
        match w {
            "--" => out.paths.extend(words.by_ref()),
            "--all" => out.all = true,
            "--include" => out.include = true,
            "--dry-run" => out.dry = true,
            _ if w.starts_with("--") => {
                if LONG_VALUED.contains(&w) {
                    words.next();
                }
            }
            _ if w.starts_with('-') => {
                // the flags, to the first that takes a value; `-S` and `-u` take theirs in their own word alone
                let valued = w.find(['m', 'F', 'C', 'c', 't', 'S', 'u']);
                let set = &w[..valued.unwrap_or(w.len())];
                out.all |= set.contains('a');
                out.include |= set.contains('i');
                if valued == Some(w.len() - 1) && !w.ends_with(['S', 'u']) {
                    words.next();
                }
            }
            _ => out.paths.push(w),
        }
    }
    out
}

// Whether a `git add`'s words ask for a dry run, which stages nothing: `--dry-run`, or an `n` among its short flags, none of which
// takes a value.
fn dry_add(args: &[String]) -> bool {
    let short = |a: &str| a.starts_with('-') && !a.starts_with("--");
    args.iter()
        .take_while(|a| *a != "--")
        .any(|a| a == "--dry-run" || (short(a) && a.contains('n')))
}

// A commit carries what is already staged, and `-a` adds tracked changes; one naming paths takes those alone, or beside what is
// staged under `-i`.
fn committed(repo: &str, args: &[String]) -> Vec<String> {
    let (top, asked) = (top(repo), asked(args));
    let listed = |args: &[&str]| git_lines(repo, args).into_iter();
    let mut out: Vec<String> = Vec::new();
    if asked.paths.is_empty() || asked.include {
        out.extend(listed(&["diff", "--cached", "--name-only"]).map(|p| joined(&top, &p)));
    }
    if asked.all {
        out.extend(listed(&["diff", "--name-only"]).map(|p| joined(&top, &p)));
    }
    if !asked.paths.is_empty() {
        let mut query = vec!["status", "--porcelain", "--"];
        query.extend(asked.paths);
        out.extend(listed(&query).map(|l| joined(&top, l.get(3..).unwrap_or(""))));
    }
    out
}

// The files a `git add` or `git commit` in this command would stage, asked of git.
// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.asked_of_git
#[must_use]
pub fn staged_by(cmd: &str, base: &str) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    each_git(cmd, base, |repo, sub, args| match sub {
        "add" => paths.extend(added(repo, args)),
        "commit" => paths.extend(committed(repo, args)),
        _ => {}
    });
    paths
}

// The files a `git commit` in this command would commit whose STAGED copy carries a conflict (477 T578): the index is what a commit
// takes, so a file mended in the work tree alone, or a merge's commit over a file staged half-resolved, is read as it is staged.
// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.asked_of_git
#[must_use]
pub fn index_conflicted(cmd: &str, base: &str) -> BTreeSet<String> {
    let (mut paths, mut restaged) = (BTreeSet::new(), BTreeSet::new());
    each_git(cmd, base, |repo, sub, args| {
        // a file an earlier add of this command stages again lands as that add takes it, the copy on disk, which `added` reads
        if sub == "add" {
            restaged.extend(added(repo, args));
            return;
        }
        // a merge's `--continue`, and its kin's, commits the index as a commit does (490 T93)
        let commits = sub == "commit" || args.iter().any(|a| a == "--continue");
        let asked = asked(args);
        // a commit naming paths takes their work-tree copies alone, which `committed` reads
        if !commits || !asked.paths.is_empty() {
            return;
        }
        let top = top(repo);
        // under -a a tracked file changed in the work tree is staged again before the commit: its staged copy is not what lands
        if asked.all {
            let changed = git_lines(repo, &["diff", "--name-only"]);
            restaged.extend(changed.iter().map(|p| joined(&top, p)));
        }
        let dir = if Path::new(repo).is_dir() { repo } else { "." };
        for p in git_lines(repo, &["diff", "--cached", "--name-only"]) {
            let path = joined(&top, &p);
            if restaged.contains(&path) {
                continue;
            }
            let staged = ask_git_private(Path::new(dir), repo, &["show", &format!(":{p}")]);
            if staged.ok() && has_conflict(&staged.out) {
                paths.insert(path);
            }
        }
    });
    paths
}

// The git verbs that can make a commit: beside one, no add is passed on a resolution not yet run.
const COMMITTING: [&str; 7] = [
    "commit",
    "merge",
    "cherry-pick",
    "revert",
    "rebase",
    "am",
    "pull",
];

// The files this command itself resolves (490 T93): each it changes, or puts back to a committed text, by the tree guards' reader of a
// command's writes; an append leaves the markers standing and is none. The files are read before the command runs, so an add of one
// was refused with its resolution not run, 188 of 193 refusals. None where the command also commits: passed, a resolution that
// failed would be history, while an add alone leaves a staged copy that the next commit is judged by (`index_conflicted`). A change
// counts for the adds after it: a file whose last add stands before every change of it is staged with its markers (495 T19). An
// add the reader of writes does not show - `git stage`, or one in a string a shell runs - is taken to follow them all.
// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.conflict_refused
fn resolved(cmd: &str, base: &str) -> BTreeSet<PathBuf> {
    let mut commits = false;
    each_git(cmd, base, |_, sub, _| commits |= COMMITTING.contains(&sub));
    if commits {
        return BTreeSet::new();
    }
    let home = l7r_base::env::opt("HOME").unwrap_or_default();
    let real = |p: String| std::fs::canonicalize(p).ok();
    let (mut changed, mut early) = (BTreeSet::new(), BTreeSet::new());
    for act in acts(cmd, base, &home) {
        match act {
            Act::Changes(path) => changed.extend(real(path)),
            Act::Adds { args, .. } if dry_add(&args) => {}
            Act::Adds { dir, args } => {
                let staged: BTreeSet<PathBuf> =
                    added(&dir, &args).into_iter().filter_map(real).collect();
                early.retain(|p| !staged.contains(p));
                early.extend(staged.difference(&changed).cloned());
            }
        }
    }
    changed.difference(&early).cloned().collect()
}

// How deep the strings a command's shells run are read, one inside another: past any nesting a session writes, so the reading ends.
// PROCESS: GUESS (490 T94)
const NESTED: usize = 8;

// The options of git itself that take the next word as their value (`git --help`, 2.53).
const VALUED: [&str; 8] = [
    "-C",
    "-c",
    "--git-dir",
    "--work-tree",
    "--namespace",
    "--super-prefix",
    "--config-env",
    "--attr-source",
];

const SHELLS: [&str; 5] = ["bash", "sh", "dash", "zsh", "ksh"];

// What a reader of a command's git calls is handed: the repository, the verb and its words.
type Found<'a> = dyn FnMut(&str, &str, &[String]) + 'a;

// Each `git <sub> <args>` of a command with the repository it runs in: `cd`, `-C` and the command's own assignments followed, on
// every line, in a subshell and in a string or heredoc a shell runs (490 T94); `git stage` is handed on as the `add` it is.
// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.asked_of_git
fn each_git(cmd: &str, base: &str, mut found: impl FnMut(&str, &str, &[String])) {
    let mut shell = Shell {
        here: base.to_owned(),
        vars: Vars::new(),
    };
    each_git_in(cmd, &mut shell, NESTED, &mut found);
}

// Where a shell stands as its text is read: its directory, and the variables the command has set.
#[derive(Clone)]
struct Shell {
    here: String,
    vars: Vars,
}

// `each_git` over one shell's text, the shell left as the text leaves it.
fn each_git_in(cmd: &str, shell: &mut Shell, deep: usize, found: &mut Found) {
    let Some(deeper) = deep.checked_sub(1) else {
        return;
    };
    let mut stood = Vec::new();
    for step in steps(cmd) {
        let (text, fed) = match step {
            Step::Open => {
                stood.push(shell.clone());
                continue;
            }
            Step::Close => {
                if let Some(was) = stood.pop() {
                    *shell = was;
                }
                continue;
            }
            Step::Run { text, fed } => (text, fed),
        };
        let raw =
            shlex(&text).unwrap_or_else(|| text.split_whitespace().map(str::to_owned).collect());
        let words = unredirected(raw);
        let toks: Vec<String> = words.iter().map(|t| expand(t, &shell.vars)).collect();
        if let Some(set) = assigns(&toks) {
            shell.vars.extend(set);
            continue;
        }
        if toks.len() > 1 && toks[0] == "cd" {
            shell.here = joined(&shell.here, &toks[1]);
            continue;
        }
        let first = |is: &dyn Fn(&str) -> bool| toks.iter().position(|t| is(t));
        let git = first(&|t| names(t, "git"));
        let ahead = |at: &usize| git.is_none_or(|g| *at < g);
        let run = first(&|t| SHELLS.iter().any(|s| names(t, s))).filter(ahead);
        if let Some(at) = first(&|t| t == "eval").filter(ahead) {
            each_git_in(&toks[at + 1..].join(" "), shell, deeper, found);
        } else if let Some((at, script)) = run.zip(run.and_then(|at| script(&toks[at + 1..], fed)))
        {
            // the shell run is given what is set for it alone, by `D=x bash -c` and `env D=x bash -c` alike
            let mut inner = shell.clone();
            inner
                .vars
                .extend(toks[..at].iter().filter_map(|t| assignment(t)));
            each_git_in(&script, &mut inner, deeper, found);
        } else if let Some(at) = git {
            git_call(&toks[at + 1..], &shell.here, found);
        }
    }
}

// The text a shell given these words runs: its `-c` string, or what its stdin holds where it names no script file.
fn script(words: &[String], fed: Option<String>) -> Option<String> {
    let (mut string, mut stdin) = (false, false);
    let mut words = words.iter();
    while let Some(w) = words.next() {
        if w.starts_with("--") {
            if w == "--rcfile" || w == "--init-file" {
                words.next();
            }
        } else if w.starts_with(['-', '+']) {
            string |= w.contains('c');
            stdin |= w.contains('s');
            // `-o pipefail`, `-euo pipefail`
            if w.contains(['o', 'O']) {
                words.next();
            }
        } else if string {
            return Some(w.clone());
        } else {
            return fed.filter(|_| stdin);
        }
    }
    fed.filter(|_| !string)
}

// A command's words less its redirects, a bare operator's file with it, so none is read as a path git is given.
fn unredirected(words: Vec<String>) -> Vec<String> {
    let (mut out, mut words) = (Vec::new(), words.into_iter());
    while let Some(w) = words.next() {
        let op = w.trim_start_matches(|c: char| c.is_ascii_digit() || c == '&');
        if !op.starts_with(['<', '>']) {
            out.push(w);
        } else if op.trim_start_matches(['<', '>', '&', '|']).is_empty() {
            words.next();
        }
    }
    out
}

// One git call's words past `git`: its own options read past, each `-C` followed.
fn git_call(words: &[String], here: &str, found: &mut Found) {
    let (mut rest, mut repo) = (words, here.to_owned());
    while let Some(w) = rest.first().filter(|w| w.starts_with('-')) {
        let takes = usize::from(VALUED.contains(&w.as_str()));
        if let Some(to) = rest.get(1).filter(|_| w == "-C") {
            repo = joined(&repo, to);
        }
        rest = rest.get(1 + takes..).unwrap_or_default();
    }
    let Some((sub, tail)) = rest.split_first() else {
        return;
    };
    let sub = if sub == "stage" { "add" } else { sub };
    // a dry run stages and commits nothing
    let dry = (sub == "add" && dry_add(tail)) || (sub == "commit" && asked(tail).dry);
    if !dry {
        found(&repo, sub, tail);
    }
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    judge(event, session, &here.to_string_lossy())
}

pub(crate) fn judge(event: &Event, session: &Session, base: &str) -> Vec<Answer> {
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    if cmd.is_empty() {
        return Vec::new();
    }
    match escape_or_refuse(cmd, "CONFLICT_MARKERS_OK") {
        Escape::Escaped(why) => {
            log::fire(
                "conflict-marker",
                "escaped",
                &why,
                "conflict-markers-ok",
                &event.input,
                session,
            );
            return Vec::new();
        }
        Escape::Refused(text) => {
            let shown: String = cmd.chars().take(200).collect();
            log::fire(
                "conflict-marker",
                "blocked",
                &shown,
                "CONFLICT_MARKERS_OK-no-reason",
                &event.input,
                session,
            );
            return vec![Answer::Refuse(text)];
        }
        Escape::None => {}
    }
    if !cmd.contains("git")
        || !["add", "stage", "commit", "--continue"]
            .iter()
            .any(|v| cmd.contains(v))
    {
        return Vec::new();
    }
    let mut bad: BTreeSet<String> = conflicted(&staged_by(cmd, base)).into_iter().collect();
    if !bad.is_empty() {
        let resolved = resolved(cmd, base);
        bad.retain(|p| std::fs::canonicalize(p).map_or(true, |p| !resolved.contains(&p)));
    }
    bad.extend(index_conflicted(cmd, base));
    if bad.is_empty() {
        return Vec::new();
    }
    log::fire(
        "conflict-marker",
        "blocked",
        if bad.len() > 1 { "git-many" } else { "git-one" },
        "staged-conflict",
        &event.input,
        session,
    );
    let files: Vec<String> = bad.iter().map(|p| format!("  {p}")).collect();
    let listed = capped(&files, "  ", "git diff HEAD --check");
    vec![Answer::Refuse(format!(
        "\n\u{1b}[1mBLOCKED: this would stage or commit a file that still carries a merge conflict:\u{1b}[0m\n{listed}\n\n\
Files are read before the command runs. Resolve, add and commit in three separate commands.\n\n\
To keep a tracked file's markers, start one of its first 40 lines with `CONFLICT_MARKERS_OK: <reason>`, two words or more.\n\
CONFLICT_MARKERS_OK=\"<reason>\" in the command, two words and eight characters or more, passes this command alone, for a\n\
scratch repository: the push still refuses the file.\n"
    ))]
}

#[cfg(test)]
mod tests;
