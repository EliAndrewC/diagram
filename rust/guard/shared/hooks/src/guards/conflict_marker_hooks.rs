// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.conflict_refused
//
// `conflict-marker-hooks`: a `git add` or `git commit` that would stage an unresolved merge conflict is refused. History here is
// never rewritten, so a marker that lands stays.
//
// What a command would stage is asked of git (`add --dry-run`) and never worked out here. Each file is judged by the copy the
// command takes, the staged one ([`index_conflicted`]) or the one on disk ([`disk_conflicted`]), since either can hold a conflict
// the other does not. A fenced block is not exempt, because git writes its markers wherever the conflict falls.
// `CONFLICT_MARKERS_OK` with a reason is the escape: in the command, or, for a file that must show a conflict, at the start of a
// line near its top ([`HEAD_LINES`]).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};

use crate::protocol::{Answer, Event, Guard};
use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::listed::capped;
use l7r_base::state::field;
use l7r_os::log;
use l7r_os::session::Session;
use l7r_os::tool::{ask, ask_git_private, Said};
use l7r_text::room::Room;
use l7r_text::shape::shlex;
use l7r_text::spelled::{command_at, names};
use l7r_tree_walk::tree::written::{acts, Act};
use l7r_tree_walk::tree::{normpath, printed, steps, Step};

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
    l7r_text::regex::build(r"\$(?:\{([A-Za-z_][A-Za-z0-9_]*)\}|([A-Za-z_][A-Za-z0-9_]*))")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// A real file-level exemption stands at the start of its line and gives two words of reason or more, not a `<placeholder>`: a
// line that only mentions the marker declares nothing.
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

// Whether two of a conflict's three markers stand in their order, at column 0, in a file that claims no exemption. Two are enough
// because a resolution by hand may delete one and leave the others. A lone marker is prose, and a lone middle one a Markdown
// underline.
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

// Which of these files carry a conflict. One that cannot be read as text - binary, a directory, gone - is skipped.
#[must_use]
pub fn conflicted(paths: &BTreeSet<String>) -> Vec<String> {
    paths
        .iter()
        .filter(|p| std::fs::read_to_string(p).is_ok_and(|t| has_conflict(&t)))
        .cloned()
        .collect()
}

// The variables a command has set by the point it has been read to, by name.
type Vars = BTreeMap<String, String>;

// A token with each variable the command has set by then put in, its name read whole (`$DIR` is no `$D`). Any other variable is
// left as written.
fn expand(token: &str, vars: &Vars) -> String {
    let mut room = Room::default();
    VARIABLE
        .replace_all(token, |c: &Captures| {
            let name = c.get(1).or_else(|| c.get(2)).map_or("", |g| g.as_str());
            let value = vars.get(name).filter(|v| room.fits(v.len()));
            value.map_or(&c[0], String::as_str).to_owned()
        })
        .into_owned()
}

// The words that may stand before a simple command's assignments.
pub const LEADING: [&str; 15] = [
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

// What a command of nothing but assignments sets in its shell (`D=x`, `export D=x`). None where it runs a command, since
// assignments before one are given to that command alone.
fn assigns(toks: &[String]) -> Option<Vars> {
    let words = toks
        .iter()
        .skip_while(|t| LEADING.contains(&t.as_str()) || t.starts_with('-'));
    words.map(|t| assignment(t)).collect()
}

// What git answered of one command: the disk's copies and the staged ones are judged apart from the same questions, and nothing of the
// command has run between them, so each question is put to git once.
#[derive(Default)]
struct Told {
    said: RefCell<BTreeMap<Vec<String>, Vec<String>>>,
}

impl Told {
    // The lines `git -C <repo> <args>` prints. A diff of the work tree and `add --dry-run` are read on a private copy of the index: both
    // take the index lock, and a dry run that finds it held dies, so that a conflict would go unseen. Every other question takes no lock
    // and is asked of the tree's own.
    fn lines(&self, repo: &str, args: &[&str]) -> Vec<String> {
        let key: Vec<String> = [&[repo], args]
            .concat()
            .into_iter()
            .map(str::to_owned)
            .collect();
        if let Some(kept) = self.said.borrow().get(&key) {
            return kept.clone();
        }
        let locks = args[0] == "add" || args == DISK_CHANGES;
        let said = if locks {
            let dir = if Path::new(repo).is_dir() { repo } else { "." };
            ask_git_private(Path::new(dir), repo, args)
        } else {
            in_repo(repo, args)
        };
        let lines: Vec<String> = said
            .out
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect();
        self.said.borrow_mut().insert(key, lines.clone());
        lines
    }

    // The top of the repository `repo` stands in, or `repo` itself where git names none. The paths git lists below are named from
    // the top, not from the subdirectory git ran in.
    fn top(&self, repo: &str) -> String {
        let said = self.lines(repo, &["rev-parse", "--show-toplevel"]);
        said.into_iter().next().unwrap_or_else(|| repo.to_owned())
    }
}

// The question of a `commit -a`: the tracked files changed in the work tree.
const DISK_CHANGES: [&str; 2] = ["diff", "--name-only"];

fn joined(base: &str, tail: &str) -> String {
    Path::new(base).join(tail).to_string_lossy().into_owned()
}

// What `git add` would stage, by asking its dry run: `.` stays scoped, a directory expands, and -A and -u mean what git means by
// them.
fn added(told: &Told, repo: &str, args: &[String]) -> Vec<String> {
    let mut all = vec!["add", "--dry-run", "--ignore-missing"];
    all.extend(args.iter().map(String::as_str));
    let top = told.top(repo);
    told.lines(repo, &all)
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

// What the words of a `git commit` ask for, each option's value skipped.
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

// Reads the words of a commit. An option's value is no path and holds no flag, whether it is the next word (`-C HEAD`, `-am x`)
// or the rest of its own (`-m"a fix"`); past a `--` every word is a path.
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
// staged under `-i`. Returned as the files committed as they are staged, then those taken from the disk, each named from
// the repository's top.
fn committed(told: &Told, repo: &str, args: &[String]) -> (Vec<String>, Vec<String>) {
    let asked = asked(args);
    let listed = |args: &[&str]| told.lines(repo, args).into_iter();
    let (mut staged, mut disk) = (Vec::new(), Vec::new());
    if asked.paths.is_empty() || asked.include {
        staged.extend(listed(&["diff", "--cached", "--name-only"]));
    }
    if asked.all {
        disk.extend(listed(&DISK_CHANGES));
    }
    if !asked.paths.is_empty() {
        let mut query = vec!["status", "--porcelain", "--"];
        query.extend(asked.paths);
        disk.extend(listed(&query).map(|l| l.get(3..).unwrap_or("").to_owned()));
    }
    (staged, disk)
}

// The files a `git add` or `git commit` in this command would stage, asked of git.
// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.asked_of_git
#[must_use]
pub fn staged_by(cmd: &str, base: &str) -> BTreeSet<String> {
    let copies = copies_by(cmd, base);
    copies.into_iter().map(|(p, _)| p).collect()
}

// Each file of [`staged_by`] with whether the command takes its copy on disk (an add, `commit -a`, a commit naming it) or the one
// staged already. A file that an earlier add of the command stages again is the disk's; one that the command commits as it is
// staged and takes from the disk after that is given both ways.
pub(crate) fn copies_by(cmd: &str, base: &str) -> BTreeSet<(String, bool)> {
    copies_told(&Told::default(), cmd, base)
}

// [`copies_by`], its questions to git put through `told`.
fn copies_told(told: &Told, cmd: &str, base: &str) -> BTreeSet<(String, bool)> {
    let mut copies = BTreeSet::new();
    each_git(cmd, base, |repo, sub, args| match sub {
        "add" => copies.extend(added(told, repo, args).into_iter().map(|p| (p, true))),
        "commit" => {
            let (top, (staged, disk)) = (told.top(repo), committed(told, repo, args));
            copies.extend(disk.iter().map(|p| (joined(&top, p), true)));
            for p in staged.iter().map(|p| joined(&top, p)) {
                if !copies.contains(&(p.clone(), true)) {
                    copies.insert((p, false));
                }
            }
        }
        _ => {}
    });
    copies
}

// The files whose copy on disk this command would stage or commit and which carry a conflict there. A file committed as it is
// staged is left to [`index_conflicted`], since what lies on disk is not what lands.
// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.asked_of_git
fn disk_conflicted(told: &Told, cmd: &str, base: &str) -> BTreeSet<String> {
    let copies = copies_told(told, cmd, base).into_iter();
    let disk = copies.filter(|(_, on_disk)| *on_disk).map(|(p, _)| p);
    conflicted(&disk.collect()).into_iter().collect()
}

// The files that a `git commit` in this command would commit and whose staged copy carries a conflict. A commit takes the index,
// so a file mended on disk alone, or staged half-resolved in a merge, has to be read as it is staged.
// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.asked_of_git
fn index_conflicted(told: &Told, cmd: &str, base: &str) -> BTreeSet<String> {
    let (mut paths, mut restaged) = (BTreeSet::new(), BTreeSet::new());
    each_git(cmd, base, |repo, sub, args| {
        // a file that an earlier add of this command stages again lands as that add takes it: the copy on disk, which `added`
        // reads
        if sub == "add" {
            restaged.extend(added(told, repo, args));
            return;
        }
        // `--continue`, of a merge and its like, commits the index as a commit does
        let commits = sub == "commit" || args.iter().any(|a| a == "--continue");
        if !commits {
            return;
        }
        let (top, (mut staged, disk)) = (told.top(repo), committed(told, repo, args));
        // a tracked file changed in the work tree under -a, and a path the commit names, is staged again before the commit: its
        // staged copy is not what lands
        restaged.extend(disk.iter().map(|p| joined(&top, p)));
        staged.retain(|p| !restaged.contains(&joined(&top, p)));
        for p in marked(&top, staged) {
            let copy = in_repo(&top, &["show", &format!(":{p}")]);
            if copy.ok() && has_conflict(&copy.out) {
                paths.insert(joined(&top, &p));
            }
        }
    });
    paths
}

// `git -C <top> <args>` on the tree's own index: for a read that refreshes nothing, and so meets no lock and needs no private copy.
fn in_repo(top: &str, args: &[&str]) -> Said {
    let dir = if Path::new(top).is_dir() { top } else { "." };
    ask(Path::new(dir), "git", &[&["-C", top], args].concat(), "")
}

// How many files one `git grep` is given: enough for all but a great merge, whose names together could pass what a command line holds.
// PROCESS: GUESS
const ASKED_AT_ONCE: usize = 1000;

// Those of the `staged` files whose staged copy has a line that opens as one of the three markers does: the only ones that
// `has_conflict` can find one in, so only these are read whole. One `git grep` answers for them all; reading each by its own `git
// show`, on its own copy of the index, took 1.9 s at the median commit and 193 s at the worst. A single file is as quickly read, and
// where the grep fails every file is.
fn marked(top: &str, staged: Vec<String>) -> Vec<String> {
    if staged.len() < 2 {
        return staged;
    }
    let lines = ["<", "=", ">"].map(|c| c.repeat(7)).join("|");
    let pattern = format!("^({lines})");
    let mut out = Vec::new();
    for some in staged.chunks(ASKED_AT_ONCE) {
        // `-a`: a file git holds to be binary is read too, as `git show` reads it
        let mut args = vec!["--literal-pathspecs", "grep", "--cached", "--no-color"];
        args.extend(["-a", "-l", "-z", "-E", "-e", &pattern, "--"]);
        args.extend(some.iter().map(String::as_str));
        let said = in_repo(top, &args);
        match said.code {
            // 1 says that no line matched
            0 | 1 => out.extend(said.out.split_terminator('\0').map(str::to_owned)),
            _ => out.extend_from_slice(some),
        }
    }
    out
}

// The git verbs that can make a commit. Beside one of them no add is passed on the strength of a resolution that has not run yet.
const COMMITTING: [&str; 7] = [
    "commit",
    "merge",
    "cherry-pick",
    "revert",
    "rebase",
    "am",
    "pull",
];

// The files this command itself resolves: each that it changes or puts back to a committed text, as the tree guards read a
// command's writes. An append is no resolution, since the markers stay. The guard reads files before the command runs, so without
// this it would refuse a command that resolves a file and then adds it.
//
// None where the command also commits: a resolution that failed would then be in history, while an add alone leaves a staged copy
// that the next commit is judged by (`index_conflicted`). A change counts only for the adds after it, since a file whose last add
// comes before every change of it is staged with its markers. An add that the reader of writes does not show - `git stage`, or
// one in a string a shell runs - is taken to come after every change.
// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.conflict_refused
fn resolved(told: &Told, cmd: &str, base: &str) -> BTreeSet<PathBuf> {
    let mut commits = false;
    each_git(cmd, base, |_, sub, _| commits |= COMMITTING.contains(&sub));
    if commits {
        return BTreeSet::new();
    }
    let home = l7r_text::env::opt("HOME").unwrap_or_default();
    let real = |p: String| std::fs::canonicalize(p).ok();
    let (mut changed, mut early) = (BTreeSet::new(), BTreeSet::new());
    for act in acts(cmd, base, &home) {
        match act {
            Act::Changes(path) => changed.extend(real(path)),
            Act::Adds { args, .. } if dry_add(&args) => {}
            Act::Adds { dir, args } => {
                let staged: BTreeSet<PathBuf> = added(told, &dir, &args)
                    .into_iter()
                    .filter_map(real)
                    .collect();
                early.retain(|p| !staged.contains(p));
                early.extend(staged.difference(&changed).cloned());
            }
        }
    }
    changed.difference(&early).cloned().collect()
}

// How deep strings that a shell runs are read, one inside another. It is past any nesting a session writes, and makes the reading
// end.
// PROCESS: GUESS
const NESTED: usize = 8;

// The options of git itself that take the next word as their value, `--super-prefix` among them for an older git.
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

// What is called with each simple command found: its words and the directory it runs in.
type Simple<'a> = dyn FnMut(&[String], &str) + 'a;

// Calls `found` with each `git <sub> <args>` of a command and the repository it runs in, a `-C` followed. `git stage` is passed on
// as the `add` it is.
// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.asked_of_git
fn each_git(cmd: &str, base: &str, mut found: impl FnMut(&str, &str, &[String])) {
    each_command(cmd, base, |words, here| {
        if let Some(at) = words.iter().position(|t| names(t, "git")) {
            let Some(call) = git_call(&words[at + 1..], here) else {
                return;
            };
            let sub = if call.sub == "stage" { "add" } else { call.sub };
            // a dry run stages and commits nothing
            let dry =
                (sub == "add" && dry_add(call.args)) || (sub == "commit" && asked(call.args).dry);
            if !dry {
                found(&call.repo, sub, call.args);
            }
        }
    });
}

// Calls `found` with each simple command of `cmd`, its words unquoted and without redirects, and the directory it runs in. `cd`
// and the command's own assignments are followed, on every line, in a subshell, and in a text the command holds and a shell runs: a
// string, what a heredoc, a `<<<`, an `echo` or a `printf` gives it, and a script file the command wrote before running it.
pub fn each_command(cmd: &str, base: &str, mut found: impl FnMut(&[String], &str)) {
    let mut shell = Shell {
        here: base.to_owned(),
        vars: Vars::new(),
        wrote: Vars::new(),
    };
    each_command_in(cmd, &mut shell, NESTED, &mut found);
}

// Where a shell stands as its text is read: its directory, the variables the command has set, and the files it wrote whose text it
// holds, by path.
#[derive(Clone)]
struct Shell {
    here: String,
    vars: Vars,
    wrote: Vars,
}

impl Shell {
    fn file(&self, path: &str) -> String {
        normpath(&joined(&self.here, path))
    }

    // The text of the script file `path`, where the command wrote it and no other program is named to run it.
    fn script(&self, path: &str) -> Option<String> {
        let text = self.wrote.get(&self.file(path))?;
        let first = text.lines().next().unwrap_or_default();
        (!first.starts_with("#!") || first.contains("sh")).then(|| text.clone())
    }

    // Keeps the text a command of `words` (`text` as written, `fed` on its stdin) puts into a file: what an `echo` or a `printf`
    // prints, or what a `cat` or a `tee` is given.
    fn keep(&mut self, words: &[String], text: &str, fed: Option<&String>) {
        let at = command_at(words);
        let is = |p: &str| words.get(at).is_some_and(|w| names(w, p));
        let passes = is("cat") || is("tee");
        let Some(body) = printed(text).or_else(|| fed.filter(|_| passes).cloned()) else {
            return;
        };
        let mut files: Vec<&str> = Vec::new();
        for (i, w) in words.iter().enumerate() {
            let to = w.strip_prefix('1').unwrap_or(w);
            let named = to.trim_start_matches(['>', '|']);
            if to.starts_with('>') && named.is_empty() {
                files.extend(words.get(i + 1).map(String::as_str));
            } else if to.starts_with('>') {
                files.push(named);
            } else if i > at && is("tee") && !w.starts_with(['-', '<']) {
                files.push(w);
            }
        }
        let adds = words
            .iter()
            .any(|w| w.starts_with(">>") || w.starts_with("1>>") || (is("tee") && w == "-a"));
        let paths: Vec<String> = files.into_iter().map(|f| self.file(f)).collect();
        for path in paths {
            let held = self.wrote.entry(path).or_default();
            if !adds {
                held.clear();
            }
            held.push_str(&body);
            held.push('\n');
        }
    }
}

// `each_command` over the text of one shell, leaving `shell` as the text leaves it.
fn each_command_in(cmd: &str, shell: &mut Shell, deep: usize, found: &mut Simple) {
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
                    // a file a subshell wrote stands after it
                    let wrote = std::mem::take(&mut shell.wrote);
                    *shell = Shell { wrote, ..was };
                }
                continue;
            }
            Step::Run { text, fed } => (text, fed),
        };
        let raw =
            shlex(&text).unwrap_or_else(|| text.split_whitespace().map(str::to_owned).collect());
        let whole: Vec<String> = raw.iter().map(|t| expand(t, &shell.vars)).collect();
        shell.keep(&whole, &text, fed.as_ref());
        let mut toks = unredirected(whole);
        if let Some(set) = assigns(&toks) {
            shell.vars.extend(set);
            continue;
        }
        if toks.len() > 1 && toks[0] == "cd" {
            shell.here = joined(&shell.here, &toks[1]);
            continue;
        }
        if toks.iter().any(|t| names(t, "xargs")) {
            given(&mut toks, fed.as_deref().unwrap_or_default());
        }
        let first = |is: &dyn Fn(&str) -> bool| toks.iter().position(|t| is(t));
        let git = first(&|t| names(t, "git"));
        let ahead = |at: &usize| git.is_none_or(|g| *at < g);
        let head = toks.get(command_at(&toks)).map_or("", String::as_str);
        let run = first(&|t| SHELLS.iter().any(|s| names(t, s))).filter(ahead);
        if let Some(at) = first(&|t| t == "eval").filter(ahead) {
            each_command_in(&toks[at + 1..].join(" "), shell, deeper, found);
        } else if let Some((at, script)) =
            run.and_then(|at| script(&toks[at + 1..], fed, &|f| shell.script(f)).map(|s| (at, s)))
        {
            // the inner shell gets what is set for it alone, by `D=x bash -c` and `env D=x bash -c` alike
            let mut inner = shell.clone();
            inner
                .vars
                .extend(toks[..at].iter().filter_map(|t| assignment(t)));
            each_command_in(&script, &mut inner, deeper, found);
            shell.wrote = inner.wrote;
        } else if let Some(sourced) = [".", "source"]
            .contains(&head)
            .then(|| shell.script(toks.last()?))
            .flatten()
        {
            each_command_in(&sourced, shell, deeper, found);
        } else if let Some(script) = shell.script(head) {
            each_command_in(&script, &mut shell.clone(), deeper, found);
        } else {
            found(&toks, &shell.here);
        }
    }
}

// Puts the words an `xargs` reads, `text`, where it puts them: in the place of each `{}`, or after its command's own.
fn given(toks: &mut Vec<String>, text: &str) {
    if toks.iter().any(|t| t.contains("{}")) {
        for t in toks.iter_mut() {
            *t = t.replace("{}", text.trim());
        }
    } else {
        toks.extend(text.split_whitespace().map(str::to_owned));
    }
}

// The text that a shell given these words runs: its `-c` string, what its stdin holds where it names no script file, or the text of
// the one it names, where `file` holds it.
fn script(
    words: &[String],
    fed: Option<String>,
    file: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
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
            return fed.filter(|_| stdin).or_else(|| file(w));
        }
    }
    fed.filter(|_| !string)
}

// A command's words without its redirects, nor the file after a bare operator, so that none is read as a path git is given.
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

// One git call, its own options read past: where it runs, the options that name its git directory and work tree as they were
// given, and its subcommand with the words after it.
pub struct GitCall<'a> {
    pub repo: String,
    pub places: Vec<&'a str>,
    pub sub: &'a str,
    pub args: &'a [String],
}

// The git call of these words, those past `git`, made in `here`: every option of git's own is skipped, and each `-C` is followed.
// None where no subcommand follows.
#[must_use]
pub fn git_call<'a>(words: &'a [String], here: &str) -> Option<GitCall<'a>> {
    let (mut rest, mut repo, mut places) = (words, here.to_owned(), Vec::new());
    while let Some(w) = rest.first().filter(|w| w.starts_with('-')) {
        let takes = usize::from(VALUED.contains(&w.as_str()));
        if let Some(to) = rest.get(1).filter(|_| w == "-C") {
            repo = joined(&repo, to);
        }
        if ["--git-dir", "--work-tree"].contains(&w.split('=').next().unwrap_or(w)) {
            places.extend(rest.iter().take(1 + takes).map(String::as_str));
        }
        rest = rest.get(1 + takes..).unwrap_or_default();
    }
    let (sub, args) = rest.split_first()?;
    Some(GitCall {
        repo,
        places,
        sub,
        args,
    })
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
    let told = Told::default();
    let mut bad = disk_conflicted(&told, cmd, base);
    if !bad.is_empty() {
        let resolved = resolved(&told, cmd, base);
        bad.retain(|p| std::fs::canonicalize(p).map_or(true, |p| !resolved.contains(&p)));
    }
    bad.extend(index_conflicted(&told, cmd, base));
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
