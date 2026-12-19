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

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::protocol::{Answer, Event, Guard};
use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::log;
use l7r_base::session::Session;
use l7r_base::shape::shlex;
use l7r_base::state::field;
use l7r_base::tool::ask_git_private;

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

static ASSIGNMENT: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r"(?:^|[;&|\s])([A-Za-z_][A-Za-z0-9_]*)=([^\s;&|]+)")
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
    let start = line.trim_start_matches(|c: char| c.is_whitespace() || "#*:/;-".contains(c));
    let reason = start.strip_prefix(EXEMPT)?.trim();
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

fn expand(token: &str, vars: &[(String, String)]) -> String {
    vars.iter().fold(token.to_owned(), |t, (k, v)| {
        t.replace(&format!("${{{k}}}"), v)
            .replace(&format!("${k}"), v)
    })
}

fn assignments(cmd: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for caps in ASSIGNMENT.captures_iter(cmd).map_while(Result::ok) {
        let value = caps[2].trim_matches(|q| q == '"' || q == '\'').to_owned();
        match out.iter_mut().find(|(k, _)| *k == caps[1]) {
            Some(slot) => slot.1 = value,
            None => out.push((caps[1].to_owned(), value)),
        }
    }
    out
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

fn joined(base: &str, tail: &str) -> String {
    Path::new(base).join(tail).to_string_lossy().into_owned()
}

// What `git add`, by asking its dry run, would stage: `.` stays scoped, a directory expands, and -A and -u mean what git means by them.
fn added(repo: &str, args: &[String]) -> Vec<String> {
    let mut all = vec!["add", "--dry-run", "--ignore-missing"];
    all.extend(args.iter().map(String::as_str));
    git_lines(repo, &all)
        .iter()
        .filter_map(|l| {
            let line = l.trim();
            let tail = line
                .strip_prefix("add '")
                .or_else(|| line.strip_prefix("remove '"))?;
            Some(joined(repo, tail.strip_suffix('\'')?))
        })
        .collect()
}

// `-a` or `--all`: the commit stages every tracked change of the work tree first.
fn commits_all(args: &[String]) -> bool {
    args.iter().any(|f| {
        f == "--all" || (f.starts_with('-') && !f.starts_with("--") && f[1..].contains('a'))
    })
}

// The paths a commit names; a message is not a pathspec, so the argument of -m and its kin is dropped, a short cluster ending in
// one (`-am x`) as well.
fn pathspecs(args: &[String]) -> Vec<&str> {
    let takes = ["--message", "--file", "--author", "--date"];
    let takes_next = |a: &str| {
        takes.contains(&a)
            || (a.starts_with('-')
                && !a.starts_with("--")
                && (a.ends_with('m') || a.ends_with('F')))
    };
    let dropped: Vec<&String> = args
        .iter()
        .zip(args.iter().skip(1))
        .filter(|(a, _)| takes_next(a))
        .map(|(_, v)| v)
        .collect();
    args.iter()
        .filter(|a| !a.starts_with('-') && !dropped.contains(a))
        .map(String::as_str)
        .collect()
}

// A commit carries what is already staged; `-a` adds tracked changes; named paths add those.
fn committed(repo: &str, args: &[String]) -> Vec<String> {
    let mut out: Vec<String> = git_lines(repo, &["diff", "--cached", "--name-only"])
        .iter()
        .map(|p| joined(repo, p))
        .collect();
    if commits_all(args) {
        out.extend(
            git_lines(repo, &["diff", "--name-only"])
                .iter()
                .map(|p| joined(repo, p)),
        );
    }
    let keep = pathspecs(args);
    if !keep.is_empty() {
        let mut query = vec!["status", "--porcelain", "--"];
        query.extend(keep);
        out.extend(
            git_lines(repo, &query)
                .iter()
                .map(|l| joined(repo, l.get(3..).unwrap_or(""))),
        );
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
    let mut paths = BTreeSet::new();
    each_git(cmd, base, |repo, sub, args| {
        // a commit naming paths takes their work-tree copies alone, which `committed` reads
        if sub != "commit" || !pathspecs(args).is_empty() {
            return;
        }
        // under -a a tracked file changed in the work tree is staged again before the commit: its staged copy is not what lands
        let restaged = if commits_all(args) {
            git_lines(repo, &["diff", "--name-only"])
        } else {
            Vec::new()
        };
        let dir = if Path::new(repo).is_dir() { repo } else { "." };
        for p in git_lines(repo, &["diff", "--cached", "--name-only"]) {
            if restaged.contains(&p) {
                continue;
            }
            let staged = ask_git_private(Path::new(dir), repo, &["show", &format!(":{p}")]);
            if staged.ok() && has_conflict(&staged.out) {
                paths.insert(joined(repo, &p));
            }
        }
    });
    paths
}

// Each `git <sub> <args>` of a command with the repository it runs in: `cd`, `-C` and the command's own assignments followed.
// PROCESS: CONFLICT_MARKERS_NEVER_STAGED.asked_of_git
fn each_git(cmd: &str, base: &str, mut found: impl FnMut(&str, &str, &[String])) {
    let vars = assignments(cmd);
    let mut here = base.to_owned();
    for piece in cmd
        .split("&&")
        .flat_map(|p| p.split("||"))
        .flat_map(|p| p.split([';', '|']))
    {
        let raw =
            shlex(piece).unwrap_or_else(|| piece.split_whitespace().map(str::to_owned).collect());
        let toks: Vec<String> = raw.iter().map(|t| expand(t, &vars)).collect();
        if toks.len() > 1 && toks[0] == "cd" {
            here = joined(&here, &toks[1]);
            continue;
        }
        let Some(g) = toks.iter().position(|t| l7r_base::spelled::names(t, "git")) else {
            continue;
        };
        let mut rest = &toks[g + 1..];
        let mut repo = here.clone();
        while rest.len() >= 2 && (rest[0] == "-C" || rest[0] == "-c") {
            if rest[0] == "-C" {
                repo = joined(&here, &rest[1]);
            }
            rest = &rest[2..];
        }
        let Some((sub, tail)) = rest.split_first() else {
            continue;
        };
        let args: Vec<String> = tail
            .iter()
            .filter(|a| *a != "--dry-run" && *a != "-n")
            .cloned()
            .collect();
        found(&repo, sub, &args);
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
    if !cmd.contains("git") || !(cmd.contains("add") || cmd.contains("commit")) {
        return Vec::new();
    }
    let mut bad: BTreeSet<String> = conflicted(&staged_by(cmd, base)).into_iter().collect();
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
    let listed = bad
        .iter()
        .map(|p| format!("  {p}"))
        .collect::<Vec<_>>()
        .join("\n");
    vec![Answer::Refuse(format!(
        "\n\u{1b}[1mBLOCKED: this would stage a file that still carries a merge conflict.\u{1b}[0m\n{listed}\n\n\
Each file above still holds the triple `git merge` left in it. Resolve them and stage what you\n\
resolved - this guard will not pick which is which, because only you know that.\n\n\
Why this is refused rather than narrowed to the clean files: the harm is the COMMIT. The history\n\
here is never rewritten, so a marker that lands cannot be amended away - it took an hour to redo a\n\
merge from its base on 2026-09-13, and one file went unnoticed on 2026-09-12 until `make\n\
notes-census` could not parse it. `git add -A` is not the problem and is not blocked; an\n\
UNRESOLVED file is.\n\n\
A file that carries a marker on purpose - a fixture, a doc about merges - passes with\n\
CONFLICT_MARKERS_OK=\"<reason>\" in the command.\n"
    ))]
}

#[cfg(test)]
mod tests;
