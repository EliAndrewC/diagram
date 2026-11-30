//! The lane's two branches (feature 461 T132, plan D16): `staging` and `develop` are refs of the clone that only the tools move -
//! forward, by `git update-ref <ref> <new> <old>` inside `l7r-gate` - and that no tree ever checks out. A HAND command, typed in a
//! Bash tool call, that writes, deletes, renames, pushes or checks out either is refused here. Read per simple command
//! (`shared::tree::commands`: a quoted string or a heredoc's line is none), so a mention - `git log staging`, a commit message
//! naming `git branch -D develop` - is no invocation. The tools' own `git update-ref` runs inside `l7r-gate`, never through this hook.

use crate::shared::{spelled, tree};

/// What a refused command does to one of the two branches.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Move {
    /// Made, forced, deleted, renamed or copied (`git branch`), or written by `git update-ref` / `git symbolic-ref`.
    Write,
    /// Checked out without `--detach` (`git checkout`, `git switch`, `git worktree add`).
    Checkout,
    /// Pushed to as a destination (`git push`).
    Push,
}

impl Move {
    /// The firing log's detail key.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Write => "tier-branch-write",
            Self::Checkout => "tier-branch-checkout",
            Self::Push => "tier-branch-push",
        }
    }
}

/// A refused command: which move, the branch it names, and the simple command as written.
#[derive(Debug, PartialEq, Eq)]
pub struct Hit {
    pub what: Move,
    pub branch: &'static str,
    pub command: String,
}

pub(super) const BRANCHES: [&str; 2] = ["staging", "develop"];
/// git's own options that take the next word as their value.
const GIT_VALUED: [&str; 6] = [
    "-C",
    "-c",
    "--git-dir",
    "--work-tree",
    "--namespace",
    "--config-env",
];

/// The branch `word` names, if it names `staging` or `develop` (bare, `heads/` or `refs/heads/`, a push's `+` dropped).
pub(super) fn branch(word: &str) -> Option<&'static str> {
    let w = word.trim_start_matches('+');
    let w = w
        .strip_prefix("refs/heads/")
        .or_else(|| w.strip_prefix("heads/"))
        .unwrap_or(w);
    BRANCHES.iter().copied().find(|b| *b == w)
}

/// The first hand move of `cmd` on either branch, or none.
#[must_use]
pub fn hit(cmd: &str) -> Option<Hit> {
    tree::commands(cmd).into_iter().find_map(|seg| {
        let words: Vec<&str> = seg.split_whitespace().collect();
        let (what, name) = judged(&words, cmd)?;
        Some(Hit {
            what,
            branch: name,
            command: tree::shown(&seg),
        })
    })
}

/// Past a simple command's leaders and git's own options: where git's subcommand stands, and the directory `-C` names, if any.
pub(super) fn git_sub<'a>(words: &[&'a str]) -> Option<(usize, Option<&'a str>)> {
    let mut at = spelled::command_at(words);
    // a loop's or an `if`'s keyword leads its body's command
    while words
        .get(at)
        .is_some_and(|w| ["then", "do", "else", "!", "{"].contains(w))
    {
        at += 1 + spelled::command_at(&words[at + 1..]);
    }
    if !words.get(at).is_some_and(|w| spelled::names(w, "git")) {
        return None;
    }
    at += 1;
    let mut dir = None;
    while let Some(w) = words.get(at).filter(|w| w.starts_with('-')) {
        if *w == "-C" {
            dir = words.get(at + 1).copied();
        }
        at += if GIT_VALUED.contains(w) { 2 } else { 1 };
    }
    Some((at, dir))
}

/// One simple command's words judged: past its leaders and git's own options, its subcommand's move on a branch; `cmd` the whole
/// command, read for the refs an update-ref's `--stdin` takes.
fn judged(words: &[&str], cmd: &str) -> Option<(Move, &'static str)> {
    let (at, dir) = git_sub(words)?;
    // another repository under /host-l7r-repo is not this guard's business
    if dir.is_some_and(|p| p.contains("/host-l7r-repo")) {
        return None;
    }
    let sub = *words.get(at)?;
    let args = &words[at + 1..];
    match sub {
        "branch" => branch_move(args).map(|b| (Move::Write, b)),
        // 464 T52: `--stdin` names its refs in its input - a pipe's or a heredoc's text - so the whole command is read for them
        "update-ref" | "symbolic-ref" => args
            .iter()
            .find_map(|a| branch(a))
            .or_else(|| {
                args.contains(&"--stdin")
                    .then(|| super::descent::named(cmd).first().copied())
                    .flatten()
            })
            .map(|b| (Move::Write, b)),
        "checkout" | "switch" => checkout(args, sub == "switch").map(|b| (Move::Checkout, b)),
        "worktree" if args.first() == Some(&"add") => {
            worktree_add(&args[1..]).map(|b| (Move::Checkout, b))
        }
        "push" => push(args).map(|b| (Move::Push, b)),
        _ => None,
    }
}

/// `git branch` naming a branch with a writing option (`-f`, `-d`, `-D`, `-m`, `-M`, `-c`, `-C` and their long forms, a cluster
/// such as `-df` too), or with no option at all (`git branch staging` makes it). A listing (`--contains staging`) writes nothing.
fn branch_move(args: &[&str]) -> Option<&'static str> {
    let name = args
        .iter()
        .filter(|a| !a.starts_with('-'))
        .find_map(|a| branch(a))?;
    let opts: Vec<&&str> = args.iter().filter(|a| a.starts_with('-')).collect();
    let writes = opts.iter().any(|o| {
        ["--force", "--delete", "--move", "--copy"].contains(o)
            || (!o.starts_with("--") && o.chars().skip(1).any(|c| "fdDmMcC".contains(c)))
    });
    (writes || opts.is_empty()).then_some(name)
}

/// `git checkout` / `git switch` of a branch, unless detached (`--detach`, `switch -d`) or a path checkout (`checkout X -- path`).
fn checkout(args: &[&str], switch: bool) -> Option<&'static str> {
    if !switch && args.contains(&"--") {
        return None;
    }
    if args
        .iter()
        .any(|a| *a == "--detach" || (switch && *a == "-d"))
    {
        return None;
    }
    args.iter()
        .filter(|a| !a.starts_with('-'))
        .find_map(|a| branch(a))
}

/// `git worktree add <path> <branch>` checks the branch out in the new tree, unless `--detach` / `-d`; with `-b` / `-B` the branch
/// named is the new one, its value.
fn worktree_add(args: &[&str]) -> Option<&'static str> {
    if args.iter().any(|a| *a == "--detach" || *a == "-d") {
        return None;
    }
    if let Some(i) = args.iter().position(|a| *a == "-b" || *a == "-B") {
        return args.get(i + 1).and_then(|a| branch(a));
    }
    args.iter()
        .filter(|a| !a.starts_with('-'))
        .skip(1)
        .find_map(|a| branch(a))
}

/// `git push` with either branch as a refspec's destination (`staging`, `x:staging`, `:develop`, `--delete staging`), or `--all`,
/// `--branches` or `--mirror`, which push every local branch and so both.
fn push(args: &[&str]) -> Option<&'static str> {
    const VALUED: [&str; 5] = ["-o", "--push-option", "--repo", "--receive-pack", "--exec"];
    let (mut positional, mut skip) = (Vec::new(), false);
    for a in args {
        if skip {
            skip = false;
        } else if ["--all", "--branches", "--mirror"].contains(a) {
            return Some(BRANCHES[0]);
        } else if VALUED.contains(a) {
            skip = true;
        } else if !a.starts_with('-') {
            positional.push(*a);
        }
    }
    positional
        .iter()
        .skip(1)
        .find_map(|spec| branch(spec.rsplit(':').next().unwrap_or(spec)))
}

/// The refusal for `hit`: what was refused, that the two branches exist and are the tools', the route for that move, the escape.
#[must_use]
pub fn refusal(hit: &Hit) -> String {
    let b = hit.branch;
    let (did, route) = match hit.what {
        Move::Write => (
            "writes",
            format!(
                "The tools move them: make tiers-init makes both at origin/main, a hand-in (make builder-done) moves staging, the\n\
                 tiers' runners (make lane-start) move develop and staging. To read one: git log {b}, git show {b}:<path>."
            ),
        ),
        Move::Checkout => (
            "checks out",
            format!("To stand at it, detach: git switch --detach {b}; to read it: git log {b}."),
        ),
        Move::Push => (
            "pushes",
            "origin's copies are the tools' backups, pushed only when work is stuck (l7r-gate backup-push). Work\n\
             reaches GitHub through main: make land, or scripts/sync-with-main.sh done."
                .to_owned(),
        ),
    };
    let shown: String = hit.command.chars().take(200).collect();
    // 464 T128: the first refusal a session meets for staging names the filing's route, as the descent check's does
    let filing = super::descent::filing(b);
    format!(
        "BLOCKED (no-branch): `{shown}` {did} `{b}`. staging and develop are tool-owned:\n\
         never checked out, moved only by git update-ref <ref> <new> <old>.\n\n\
         {route}{filing}\n\n\
         To repair one by hand, put NO_BRANCH_OK=\"<why, two words or more>\" in the command."
    )
}
