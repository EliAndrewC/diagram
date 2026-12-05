//! A handout's own branch (feature 463 T157, plan step 9 unit B3): `task/<feature>-<tasks>` is made and checked out by
//! `make builder-tree` alone, inside `l7r-gate`, whose `git` no Bash hook sees - so a hand command that MAKES a `task/` branch
//! (`git checkout -b`, `git switch -c`, `git branch <name>`, `git worktree add -b`) is refused, naming that maker. Read per simple
//! command (`shared::tree::commands`), so a `task/` name in a quoted argument - a `make builder-done` MSG, a `make task-add` TITLE -
//! is a mention. A hand delete or push of a `task/` branch is left as before (the easier route: the plan names none).
// GUARD_EDIT_OK: feature 463 T157 - a new operation: a hand-made task/ branch refused, naming make builder-tree as its one maker

use crate::shared::tree;

/// The prefix of a handout's branch.
const PREFIX: &str = "task/";

/// The refusal: what was refused, its one maker, the escape (message-check 2026-12-05: the command and the branch are the reader's
/// own, and the hand-in's keeping of its commit changes nothing the reader does).
pub const REFUSAL: &str = "BLOCKED (no-branch): a task/ branch is made by `make builder-tree T=<task>` (when hand-in-ref=branch), not \
by hand; for a tree of your own, ask the session for a handout.
Escape: put NO_BRANCH_OK=\"<why, two words or more>\" in the command.";

/// Does a simple command of `cmd` make a `task/` branch?
#[must_use]
pub fn made(cmd: &str) -> bool {
    tree::commands(cmd).into_iter().any(|seg| {
        let words: Vec<&str> = seg.split_whitespace().collect();
        named(&words).is_some()
    })
}

/// The `task/` branch one simple command's words make, if any.
fn named<'a>(words: &[&'a str]) -> Option<&'a str> {
    let (at, _) = super::tiers::git_sub(words)?;
    let sub = *words.get(at)?;
    let args = &words[at + 1..];
    let new = match sub {
        "worktree" if args.first() == Some(&"add") => value(&args[1..], &["-b", "-B"]),
        "branch" => branch_new(args),
        _ => super::CREATES
            .iter()
            .find(|(s, _)| *s == sub)
            .and_then(|(_, opts)| value(args, opts)),
    }?;
    let bare = new
        .strip_prefix("refs/heads/")
        .or_else(|| new.strip_prefix("heads/"))
        .unwrap_or(new);
    bare.starts_with(PREFIX).then_some(bare)
}

/// The word after the first of `opts` in `args`.
fn value<'a>(args: &[&'a str], opts: &[&str]) -> Option<&'a str> {
    let i = args.iter().position(|a| opts.contains(a))?;
    args.get(i + 1).copied()
}

/// The branch a `git branch` makes: its first name with no option, or only options that leave what is made unchanged
/// (`git branch [-f] [--track] [-q] <new> [<start>]`), its last with a move or a copy (`git branch -m [<old>] <new>`); none with any
/// other option (a delete, a listing, an upstream).
fn branch_new<'a>(args: &[&'a str]) -> Option<&'a str> {
    const MOVES: [&str; 6] = ["-m", "-M", "-c", "-C", "--move", "--copy"];
    let (opts, names): (Vec<&str>, Vec<&str>) = args.iter().partition(|a| a.starts_with('-'));
    if opts.iter().all(|o| unchanging(o)) {
        names.first().copied()
    } else if opts.iter().all(|o| unchanging(o) || MOVES.contains(o)) {
        names.last().copied()
    } else {
        None
    }
}

/// Is `opt` a `git branch` option that leaves what is made unchanged - a force, a tracking choice, quiet, a reflog or submodules
/// (463 T160: `git branch --track task/x origin/main` made a `task/` branch past the refusal)?
fn unchanging(opt: &str) -> bool {
    const SAME: [&str; 9] = [
        "-f",
        "--force",
        "-t",
        "--track",
        "--no-track",
        "-q",
        "--quiet",
        "--create-reflog",
        "--recurse-submodules",
    ];
    SAME.contains(&opt) || opt.starts_with("--track=")
}

#[cfg(test)]
mod tests {
    use super::named;

    #[test]
    fn the_branch_made_is_read_bare() {
        for (cmd, name) in [
            (
                "git branch -f refs/heads/task/463-T157 HEAD",
                "task/463-T157",
            ),
            ("git branch -c old heads/task/463-T157", "task/463-T157"),
            ("git switch -c task/463-T157+T158", "task/463-T157+T158"),
        ] {
            let words: Vec<&str> = cmd.split_whitespace().collect();
            assert_eq!(named(&words), Some(name), "{cmd}");
        }
    }
}
