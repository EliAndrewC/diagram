// A handout's own branch: `task/<feature>-<tasks>` is made and checked out by `make builder-tree` alone, inside `l7r-gate`, whose `git`
// no Bash hook sees - so a hand command that MAKES a `task/` branch is refused, naming that maker, whatever git command makes it: a
// `checkout`, `switch` or `worktree add` with a new branch, `git branch <name>`, `update-ref`, `symbolic-ref`, a fetch or pull into it,
// `stash branch`, a push to this repository itself (`git push . HEAD:task/x`). Read per simple command
// (`l7r_tree_walk::tree::commands`), so a `task/` name in a quoted argument - a `make builder-done` MSG, a `make task-add` TITLE - is a
// mention. A hand delete of a `task/` branch, or a push of one to GitHub, passes, by choice
// (`docs/process/NO_LOCAL_BRANCHES/history.md`).

use l7r_tree_walk::tree;

// The prefix of a handout's branch.
const PREFIX: &str = "task/";

// The refusal: what was refused, its one maker, the escape. It repeats neither the command nor the branch, which its reader has just
// written.
pub const REFUSAL: &str = "BLOCKED (no-branch): a task/ branch is made by `make builder-tree T=<task>` (when hand-in-ref=branch), not \
by hand; for a tree of your own, ask the session for a handout.
Escape: put NO_BRANCH_OK=\"<why, two words or more>\" in the command.";

// PROCESS: NO_LOCAL_BRANCHES.task_branch_by_handout
// Does a simple command of `cmd` make a `task/` branch?
#[must_use]
pub fn made(cmd: &str) -> bool {
    tree::fed(cmd).into_iter().any(|(seg, feeder)| {
        let shown: Vec<String> = seg.split_whitespace().map(tree::shown).collect();
        let words: Vec<&str> = shown.iter().map(|w| unquoted(w)).collect();
        named(&words).is_some() || by_stdin(&words, feeder.as_deref(), cmd)
    })
}

// `word` with the quotes around the whole of it dropped.
fn unquoted(word: &str) -> &str {
    ['"', '\'']
        .iter()
        .find_map(|q| word.strip_prefix(*q)?.strip_suffix(*q))
        .unwrap_or(word)
}

// The `task/` branch one simple command's words make, if any.
fn named<'a>(words: &[&'a str]) -> Option<&'a str> {
    let (at, _) = super::tiers::git_sub(words)?;
    let sub = *words.get(at)?;
    let args = &words[at + 1..];
    match sub {
        "worktree" if args.first() == Some(&"add") => value(&args[1..], &["-b", "-B"]),
        "stash" if args.first() == Some(&"branch") => args.get(1).copied(),
        "branch" => branch_new(args),
        "update-ref" | "symbolic-ref" => ref_written(args),
        "fetch" | "pull" => return args.iter().find_map(|a| task(a.rsplit_once(':')?.1)),
        "push" => pushed_here(args),
        _ => super::CREATES
            .iter()
            .find(|(s, _)| *s == sub)
            .and_then(|(_, opts)| {
                value(args, opts)
                    .or_else(|| value(args, &["--orphan"]))
                    .or_else(|| tracked(args))
            }),
    }
    .and_then(task)
}

// The bare name of the `task/` branch `name` spells (bare, `heads/` or `refs/heads/`), if it is one.
fn task(name: &str) -> Option<&str> {
    let bare = name
        .strip_prefix("refs/heads/")
        .or_else(|| name.strip_prefix("heads/"))
        .unwrap_or(name);
    bare.starts_with(PREFIX).then_some(bare)
}

// The value of the first of `opts` in `args`, as git reads it: the next word, a long option's own past its `=`, or the rest of a short
// one's word, which may open with flags that take no value (`-btask/x`, `-qb task/x`).
fn value<'a>(args: &[&'a str], opts: &[&str]) -> Option<&'a str> {
    args.iter().enumerate().find_map(|(i, a)| {
        let rest = opts.iter().find_map(|o| {
            if o.starts_with("--") {
                let rest = a.strip_prefix(o)?;
                return if rest.is_empty() {
                    Some(rest)
                } else {
                    rest.strip_prefix('=')
                };
            }
            let (flags, rest) = a.strip_prefix('-')?.split_once(&o[1..])?;
            flags.chars().all(|c| "dflqt".contains(c)).then_some(rest)
        })?;
        if rest.is_empty() {
            args.get(i + 1).copied()
        } else {
            Some(rest)
        }
    })
}

// The local branch `git checkout -t <remote>/<branch>` or `git switch -t` makes where no name is given: the remote's branch's own.
fn tracked<'a>(args: &[&'a str]) -> Option<&'a str> {
    args.iter()
        .find(|a| **a == "-t" || a.starts_with("--track"))?;
    let from = args.iter().find(|a| !a.starts_with('-'))?;
    let from = from.strip_prefix("refs/").unwrap_or(from);
    let from = from.strip_prefix("remotes/").unwrap_or(from);
    Some(from.split_once('/')?.1)
}

// The ref a `git update-ref [-m <why>] <ref> <new> [<old>]` or a `git symbolic-ref <ref> <target>` writes; none for a read (no second
// name) or a delete (`-d`, or an all-zero new value).
fn ref_written<'a>(args: &[&'a str]) -> Option<&'a str> {
    let mut names = Vec::new();
    let mut words = args.iter();
    while let Some(a) = words.next() {
        match *a {
            "-d" => return None,
            "-m" => {
                words.next();
            }
            _ if a.starts_with('-') => {}
            _ => names.push(*a),
        }
    }
    let new = names.get(1)?;
    (!new.chars().all(|c| c == '0')).then(|| names[0])
}

// The destination a `git push <path> <src>:<dst>` writes in a repository named by its place on this disk (`.`, `../b2`, `/diagram`,
// `file://`), this one or a tree of it as far as the words tell; none for a named remote or a URL (GitHub), for a delete (`:<dst>`,
// `--delete`), or for a path under `/host-l7r-repo`.
fn pushed_here<'a>(args: &[&'a str]) -> Option<&'a str> {
    const VALUED: [&str; 4] = ["-o", "--push-option", "--receive-pack", "--exec"];
    if args.iter().any(|a| *a == "--delete" || *a == "-d") {
        return None;
    }
    let mut names = args
        .iter()
        .enumerate()
        .filter(|(i, a)| !a.starts_with('-') && !(*i > 0 && VALUED.contains(&args[i - 1])))
        .map(|(_, a)| *a);
    let place = names.next()?;
    let on_disk = ["/", ".", "~", "file://"]
        .iter()
        .any(|p| place.starts_with(p));
    if !on_disk || place.contains("/host-l7r-repo") {
        return None;
    }
    names.find_map(|spec| {
        let (src, dst) = spec.split_once(':')?;
        (!src.trim_start_matches('+').is_empty()).then(|| task(dst))?
    })
}

// Does the command write the input of an `update-ref --stdin` (`descent::written`), and does that input make a `task/` branch? The input is
// the command's own text, so the whole of it is read: a `refs/heads/task/` name there is made unless a delete or a verify names it.
fn by_stdin(words: &[&str], feeder: Option<&str>, cmd: &str) -> bool {
    const SPARE: [&str; 4] = ["delete", "verify", "symref-delete", "symref-verify"];
    let reads = super::tiers::git_sub(words).is_some_and(|(at, _)| {
        words.get(at) == Some(&"update-ref") && words[at + 1..].contains(&"--stdin")
    });
    if !reads || !super::descent::written(words, feeder) {
        return false;
    }
    // a `printf` format's `\n` and `\0` part its words as the characters they stand for do
    let input = cmd.replace("\\n", " ").replace("\\0", " ");
    let input: Vec<&str> = input
        .split(|c: char| c.is_whitespace() || ['"', '\''].contains(&c))
        .filter(|w| !w.is_empty())
        .collect();
    input.iter().enumerate().any(|(i, w)| {
        w.starts_with("refs/heads/task/") && !(i > 0 && SPARE.contains(&input[i - 1]))
    })
}

// The branch a `git branch` makes: its first name with no option, or only options that leave what is made unchanged
// (`git branch [-f] [--track] [-q] <new> [<start>]`), its last with a move or a copy (`git branch -m [<old>] <new>`); none with any
// other option (a delete, a listing, an upstream).
fn branch_new<'a>(args: &[&'a str]) -> Option<&'a str> {
    let (opts, names): (Vec<&str>, Vec<&str>) = args.iter().partition(|a| a.starts_with('-'));
    if opts.iter().all(|o| unchanging(o)) {
        names.first().copied()
    } else if opts.iter().all(|o| unchanging(o) || moving(o)) {
        names.last().copied()
    } else {
        None
    }
}

// Is `opt` a `git branch` move or copy, alone or clustered with options that change nothing (`-fm`)?
fn moving(opt: &str) -> bool {
    ["--move", "--copy"].contains(&opt) || cluster(opt, "mMcCftq")
}

// Is `opt` one or more short options, each a letter of `letters`?
fn cluster(opt: &str, letters: &str) -> bool {
    opt.strip_prefix('-')
        .is_some_and(|o| !o.is_empty() && o.chars().all(|c| letters.contains(c)))
}

// Is `opt` a `git branch` option that leaves what is made unchanged - a force, a tracking choice, quiet, a reflog or submodules? With
// one of these (`git branch --track task/x origin/main`) the command still makes the branch.
fn unchanging(opt: &str) -> bool {
    const SAME: [&str; 6] = [
        "--force",
        "--track",
        "--no-track",
        "--quiet",
        "--create-reflog",
        "--recurse-submodules",
    ];
    SAME.contains(&opt) || cluster(opt, "ftq") || opt.starts_with("--track=")
}

#[cfg(test)]
mod tests {
    use super::named;

    // Asserts NO_LOCAL_BRANCHES.task_branch_by_handout.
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
