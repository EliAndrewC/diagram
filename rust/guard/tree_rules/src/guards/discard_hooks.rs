// PROCESS: `UNCOMMITTED_WORK_NOT_DISCARDED`
//
// `discard-hooks`: A GIT COMMAND THAT WOULD DISCARD UNCOMMITTED WORK DOES NOT RUN UNANNOUNCED. A `git checkout -- <file>` typed into a
// command as a note is run by the shell all the same, and the file's uncommitted changes are gone. Judged are a checkout or restore of
// a PATH, and only one git says is actually modified, and a forced branch switch; a clean file, a plain branch switch and a
// `--staged`-only restore pass. `--ours`/`--theirs` on a file in conflict is resolution, not a discard, whatever left the conflict; a
// file only deleted has no text to lose, and a decision's `refs.json` is written again by the checks. A
// `git worktree remove` of a tree holding modified or untracked files is refused too, forced or not; a clean tree, or one holding
// only ignored files, passes. `DISCARD_OK` with a reason is the escape. A helper of the coordinating session's desk is refused every
// deletion besides, with no escape (`desk`).

use std::path::Path;
use std::time::Duration;

use karo_base::escape::{escape_or_refuse, Escape};
use karo_base::state::field;
use karo_hooks::guards::conflict_marker_hooks::{each_command, git_call, GitCall, LEADING};
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::log;
use karo_os::session::Session;
use karo_os::tool::{ask, ask_within, Said};
use karo_text::spelled::{command_at, names};

mod desk;

// The guard.
pub const GUARD: Guard = Guard {
    name: "discard-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// What git says to `args`, asked where `call` runs and of the git directory and work tree it names.
fn asked(call: &GitCall, args: &[&str]) -> Said {
    let all = [&["-C", call.repo.as_str()], &call.places[..], args].concat();
    ask_within(Path::new("."), "git", &all, Duration::from_secs(5))
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.any_spelling_read
// Where `git` stands among a simple command's words, where it is the program they run: past the shell's keywords, assignments and
// wrappers. An `echo git checkout` runs no git.
pub(super) fn git_at(words: &[String]) -> Option<usize> {
    let mut at = command_at(words);
    while words.get(at).is_some_and(|w| LEADING.contains(&w.as_str())) {
        at += 1 + command_at(&words[at + 1..]);
    }
    words.get(at).filter(|w| names(w, "git")).map(|_| at)
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.tree_removal_refused
// The worktree a `git worktree remove [--force] <tree>` deletes, as git resolves it (against `-C` or the cwd). Forced, git deletes its
// modified and untracked files with it and keeps no copy; unforced, git refuses a tree that holds them, so the guard loses nothing by
// refusing both alike and need not read the force.
fn removed_tree(repo: &str, sub: &str, args: &[String]) -> Option<String> {
    if sub != "worktree" || args.first().map(String::as_str) != Some("remove") {
        return None;
    }
    let tree = args[1..].iter().find(|a| !a.starts_with('-'))?;
    Some(Path::new(repo).join(tree).to_string_lossy().into_owned())
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.tree_removal_refused
// The uncommitted files - modified, staged or untracked; ignored ones (a build cache) are not work - of the worktree at `tree`, each
// named under the tree. Nothing when `tree` is no worktree's top (gone, or a plain directory git would refuse to remove).
fn tree_dirt(tree: &str) -> Vec<String> {
    let top = ask(
        Path::new("."),
        "git",
        &["-C", tree, "rev-parse", "--show-toplevel"],
        "",
    )
    .out;
    let same = |p: &str| std::fs::canonicalize(p).ok();
    if top.is_empty() || same(top.trim()) != same(tree) {
        return Vec::new();
    }
    let said = ask_within(
        Path::new("."),
        "git",
        &["-C", tree, "status", "--porcelain"],
        Duration::from_secs(5),
    );
    said.out
        .lines()
        .filter_map(|l| l.get(3..))
        .map(|f| format!("{}/{f}", tree.trim_end_matches('/')))
        .collect()
}

// The options of a checkout or a restore that take the next word as their value.
const CHECKOUT_VALUED: [&str; 6] = [
    "-b",
    "-B",
    "--orphan",
    "--conflict",
    "--pathspec-from-file",
    "-U",
];
const RESTORE_VALUED: [&str; 5] = ["-s", "--source", "--conflict", "--pathspec-from-file", "-U"];

// The words of a git subcommand: its options, each short one of a cluster (`-qf`) on its own, with the value written onto it; its
// other words before a `--`; and those after it, None where it has no `--`.
pub(super) struct Words<'a> {
    pub(super) options: Vec<(String, Option<String>)>,
    pub(super) free: Vec<&'a str>,
    pub(super) dashed: Option<Vec<&'a str>>,
}

impl Words<'_> {
    pub(super) fn has(&self, names: &[&str]) -> bool {
        self.options
            .iter()
            .any(|(o, _)| names.contains(&o.as_str()))
    }
}

// `valued` are the options that take the next word as their value; `sticky`, the short ones whose value may only be written onto them.
pub(super) fn read<'a>(args: &'a [String], valued: &[&str], sticky: &[&str]) -> Words<'a> {
    let mut words = Words {
        options: Vec::new(),
        free: Vec::new(),
        dashed: None,
    };
    let mut args = args.iter().map(String::as_str);
    while let Some(a) = args.next() {
        if a == "--" {
            words.dashed = Some(args.collect());
            break;
        }
        if a == "-" || !a.starts_with('-') {
            words.free.push(a);
        } else if a.starts_with("--") {
            let (name, value) = a.split_once('=').map_or((a, None), |(n, v)| (n, Some(v)));
            if value.is_none() && valued.contains(&a) {
                args.next();
            }
            words
                .options
                .push((name.to_owned(), value.map(str::to_owned)));
        } else {
            let mut letters = a[1..].chars();
            while let Some(c) = letters.next() {
                let name = format!("-{c}");
                if sticky.contains(&name.as_str()) {
                    let value = Some(letters.as_str().to_owned()).filter(|v| !v.is_empty());
                    words.options.push((name, value));
                    break;
                }
                let takes = valued.contains(&name.as_str());
                words.options.push((name, None));
                if takes {
                    // the rest of the cluster is its value, or the next word where nothing is left
                    if letters.next().is_none() {
                        args.next();
                    }
                    break;
                }
            }
        }
    }
    words
}

// What a call writes over: the paths it names, and whether their staged copies go too. Without that a file whose changes are all
// staged loses nothing, since what is written over it is its staged copy, or that copy stays.
struct Over<'a> {
    paths: Vec<&'a str>,
    staged_too: bool,
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused
// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.lossless_passes
fn restored<'a>(words: &Words<'a>) -> Option<Over<'a>> {
    let staged = words.has(&["--staged", "-S"]);
    if staged && !words.has(&["--worktree", "-W"]) {
        return None;
    }
    let dashed = words.dashed.iter().flatten();
    Some(Over {
        paths: words.free.iter().chain(dashed).copied().collect(),
        staged_too: staged,
    })
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused
// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.lossless_passes
// A checkout of paths writes over them, from the index or, with a revision before them, from that and over the index as well. One of
// a branch keeps every change, unless it is forced: then it writes over the whole tree (`:/`), and so does a forced branch creation.
// A lone word is asked of git, which takes it for a branch where one has its name, a file so named or not.
fn checked_out<'a>(call: &GitCall, words: &Words<'a>) -> Option<Over<'a>> {
    let rev = |w: &str| asked(call, &["rev-parse", "--verify", "--quiet", w]).ok();
    // git makes a branch of a remote's where the name is that alone
    let branch = |w: &str| w == "-" || rev(w) || rev(&format!("origin/{w}"));
    let (paths, staged_too) = match (&words.dashed, &words.free[..]) {
        _ if words.has(&["-b", "-B", "--orphan"]) => (Vec::new(), false),
        (Some(paths), free) => (paths.clone(), !free.is_empty()),
        (None, [one]) if !branch(one) => (vec![*one], false),
        (None, [first, rest @ ..]) if !rest.is_empty() => {
            if rev(first) {
                (rest.to_vec(), true)
            } else {
                (words.free.clone(), false)
            }
        }
        _ => (Vec::new(), false),
    };
    if !paths.is_empty() {
        return Some(Over { paths, staged_too });
    }
    words.has(&["-f", "--force"]).then(|| Over {
        paths: vec![":/"],
        staged_too: true,
    })
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused
// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.lossless_passes
// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.merge_side_passes
// The tracked files whose uncommitted changes this one git call would write over.
fn overwritten(call: &GitCall) -> Vec<String> {
    let (words, over) = match call.sub {
        "checkout" => {
            let words = read(call.args, &CHECKOUT_VALUED, &[]);
            let over = checked_out(call, &words);
            (words, over)
        }
        "restore" => {
            let words = read(call.args, &RESTORE_VALUED, &[]);
            let over = restored(&words);
            (words, over)
        }
        _ => return Vec::new(),
    };
    let Some(over) = over else {
        return Vec::new();
    };
    let side = words.has(&["--ours", "--theirs", "-2", "-3"]);
    let mut out = Vec::new();
    for path in over.paths {
        let args = ["status", "--porcelain", "--untracked-files=no", "--", path];
        let said = asked(call, &args).out;
        let lost = said.lines().filter(|l| loses(l, over.staged_too, side));
        out.extend(lost.filter_map(|l| l.get(3..)).map(str::to_owned));
    }
    out
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.lossless_passes
// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.merge_side_passes
// Whether the file of this line of `git status --porcelain` loses changes: those of its working copy, and its staged ones where the
// staged copy is written over too. A deletion holds no text to lose. With `side`, a conflict's side being chosen, a file in conflict
// loses nothing: git holds both sides in its index until the file is added.
fn loses(line: &str, staged_too: bool, side: bool) -> bool {
    let code = line.get(..2).unwrap_or("  ");
    if line.get(3..).is_some_and(generated) {
        return false;
    }
    if code.contains('U') || code == "AA" || code == "DD" {
        return !side;
    }
    let holds = |c: &str| !matches!(c, " " | "D");
    holds(&code[1..]) || (staged_too && holds(&code[..1]))
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.generated_list_passes
// Whether the file at `path` of the repository is a process decision's list of what cites it, which `make builder-checks` and the hand-in
// write again from the tree and nobody edits.
fn generated(path: &str) -> bool {
    path.strip_prefix("docs/process/")
        .and_then(|p| p.split_once('/'))
        .is_some_and(|(_, file)| file == "refs.json")
}

// The modified files the command's checkouts and restores would discard. Test-only: the guard itself reads `discards` whole, so outside
// the tests this would be dead code.
#[cfg(test)]
pub(crate) fn dirty(cmd: &str, base: &str) -> Vec<String> {
    discards(cmd, base).0
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused
// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.tree_removal_refused
// What the command would discard: the modified files its checkouts and restores overwrite, and the uncommitted files of the worktrees
// it removes, each worktree with its files.
//
// The commands are the shared reader's (`each_command`), so a mention, a quoted text and a heredoc written to a file are none, and
// `cd` is followed. Where it leads to no directory there is yet, or one that only the shell knows (`cd $W`), the git command is
// judged where the call itself runs, since a `cd` that fails leaves the shell there.
fn discards(cmd: &str, base: &str) -> (Vec<String>, Vec<(String, Vec<String>)>) {
    let mut out: Vec<String> = Vec::new();
    let mut trees: Vec<(String, Vec<String>)> = Vec::new();
    each_command(cmd, base, |words, here| {
        let here = if Path::new(here).is_dir() { here } else { base };
        let Some(call) = git_at(words).and_then(|at| git_call(&words[at + 1..], here)) else {
            return;
        };
        if let Some(tree) = removed_tree(&call.repo, call.sub, call.args) {
            let files = tree_dirt(&tree);
            if !files.is_empty() {
                trees.push((tree, files));
            }
        }
        for name in overwritten(&call) {
            if !out.contains(&name) {
                out.push(name);
            }
        }
    });
    (out, trees)
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let cwd = std::env::current_dir().unwrap_or_default();
    judge(event, session, &cwd.to_string_lossy())
}

pub(crate) fn judge(event: &Event, session: &Session, base: &str) -> Vec<Answer> {
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    if cmd.is_empty() {
        return Vec::new();
    }
    let shown: String = cmd.chars().take(200).collect();
    // before the escape, which is not a helper's to take
    if karo_lane_facts::agent::desk::of_desk() {
        if let Some(what) = desk::deletes(cmd, base) {
            let input = &event.input;
            log::fire("discard", "blocked", &shown, "desk-deletes", input, session);
            return vec![Answer::Refuse(desk::refusal(&what))];
        }
    }
    // PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.escape_with_reason
    match escape_or_refuse(cmd, "DISCARD_OK") {
        Escape::Escaped(why) => {
            log::fire(
                "discard",
                "escaped",
                &why,
                "discard-ok",
                &event.input,
                session,
            );
            return Vec::new();
        }
        Escape::Refused(text) => {
            log::fire(
                "discard",
                "blocked",
                &shown,
                "DISCARD_OK-no-reason",
                &event.input,
                session,
            );
            return vec![Answer::Refuse(text)];
        }
        Escape::None => {}
    }
    // every form judged holds these words, whatever stands between them
    if !cmd.contains("git")
        || !["checkout", "restore", "worktree"]
            .iter()
            .any(|w| cmd.contains(w))
    {
        return Vec::new();
    }
    let (found, trees) = discards(cmd, base);
    if found.is_empty() && trees.is_empty() {
        return Vec::new();
    }
    log::fire(
        "discard",
        "blocked",
        &shown,
        "would-discard-dirty",
        &event.input,
        session,
    );
    let text = match (found.is_empty(), trees.is_empty()) {
        (false, true) => refusal(&found),
        (true, false) => tree_refusal(&trees),
        _ => format!("{}\n\n{}", refusal(&found), tree_refusal(&trees)),
    };
    vec![Answer::Refuse(text)]
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.tree_removal_refused
// The refusal of a worktree removal: each unclean tree with its first few files, and the commit that keeps them, named.
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
#[must_use]
pub fn tree_refusal(trees: &[(String, Vec<String>)]) -> String {
    let each: Vec<String> = trees
        .iter()
        .map(|(tree, files)| {
            let listed = karo_base::listed::capped(
                &files.iter().map(|p| format!("  {p}")).collect::<Vec<_>>(),
                "  ",
                &format!("git -C {tree} status --short"),
            );
            format!(
                "{listed}\n  keep it: git -C {tree} add -A && git -C {tree} commit -m \"<what it holds>\""
            )
        })
        .collect();
    format!(
        "BLOCKED (discard): this worktree removal would delete UNCOMMITTED work (unrecoverable) - modified and untracked files:\n{}\n\n\
To discard instead: put DISCARD_OK=\"<why: 2+ words, 8+ characters>\" in the command.",
        each.join("\n")
    )
}

// PROCESS: UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused
// The refusal: the files it would discard - the first few and `git status --short` for the rest, since a `git checkout .` names every
// modified file of the tree - and the two ways on.
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
#[must_use]
pub fn refusal(found: &[String]) -> String {
    let listed = karo_base::listed::capped(
        &found.iter().map(|p| format!("  {p}")).collect::<Vec<_>>(),
        "  ",
        "git status --short",
    );
    format!(
        "BLOCKED (discard): this command would throw away UNCOMMITTED work, of which git keeps no copy, in:\n{listed}\n\
Meant: commit first, or DISCARD_OK=\"<reason: 2+ words, 8+ characters>\" in the command. Not meant: the shell read text as an\n\
instruction; rewrite the command without the checkout."
    )
}

#[cfg(test)]
mod tests;
