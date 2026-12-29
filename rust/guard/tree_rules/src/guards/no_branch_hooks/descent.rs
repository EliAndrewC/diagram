// A hand repair of `staging` or `develop` keeps the ref's tip. `NO_BRANCH_OK` lets a hand move of either through, and git's own
// compare-and-swap does not protect the tip: an `<old>` read after a hand-in has moved the ref matches, and the hand-in is dropped. The
// hook runs before the command, so it reads the ref's tip itself and asks `git merge-base --is-ancestor <tip> <new>`: a new value that
// drops the tip is refused with the cherry-pick onto it, and one it cannot read (a `$VAR`, a typo) with a request for a commit id,
// whatever `NO_BRANCH_OK` says; `NO_BRANCH_REWIND_OK` is the separate escape for a drop meant.
//
// What else is judged, and why:
// - A repository the guard cannot read (a `$VAR` `-C`) is refused, asking for a literal path: read as a ref with no tip it would pass
//   unjudged. `~`, `~/...`, `$HOME` and `${HOME}` are the shell's own and read as the home; any other variable is unreadable.
// - A `-d` of a ref that has a tip drops the whole tip, so it is refused like any other drop: a delete and a re-creation in a second
//   command would be a drop with neither step judged. A ref with no tip in a repository that reads - a creation, or a delete of
//   nothing - passes: there is no tip to lose.
// - A hand-in can land between the hook's reading and the command's run. So a move of a ref with a tip must give `<old>`, and the new value
//   must descend from it; git's own compare-and-swap then checks the tip at the moment it moves. `<old>` is a swap only as a commit id: a
//   ref name (`staging`, `HEAD`, `staging@{0}`) git resolves again as it runs, so a hand-in landing between becomes the `<old>`.
// - The other commands that move either branch are judged as an update-ref is: a `git branch` that writes it (forced, deleted, renamed or
//   copied onto it), `git checkout -B`, `git switch -C` and a forced or deleting `git push .`. In none does the guard read an `<old>`, so
//   each is refused with the update-ref that takes one. A `git branch` that only lists or reads a branch is no move.
// - A `git update-ref --stdin` is refused, since what it moves a ref to cannot be read: for every branch the command names where the
//   command writes that input itself, and for both where it does not (a file redirected in, another command's output). Only a heredoc, a
//   here-string, or a `printf` or `echo` piped straight into the update-ref, writes its input - one elsewhere in the command
//   (`cat f | git update-ref --stdin && echo done`) does not.

use std::path::{Path, PathBuf};

use super::tiers::{branch, git_sub, BRANCHES};
use karo_os::tool;
use karo_text::spelled;
use karo_tree_walk::tree;

// The escape for a move that drops the tip on purpose.
// ESCAPE RECORDED ELSEWHERE: NO_BRANCH_REWIND_OK
pub const TOKEN: &str = "NO_BRANCH_REWIND_OK";

// A hand move of `staging` or `develop` the guard refuses: how it drops the tip, or why it cannot tell.
#[derive(Debug, PartialEq, Eq)]
pub struct Rewind {
    pub branch: &'static str,
    // The new value as the command wrote it; empty for a delete.
    pub new: String,
    pub repo: String,
    pub how: How,
}

// How a hand move drops the ref's tip, or why the guard cannot tell.
#[derive(Debug, PartialEq, Eq)]
pub enum How {
    // The new value, read as the commit `read`, does not descend from `tip`.
    Drops { tip: String, read: String },
    // The new value cannot be read as a commit.
    Unread { tip: String },
    // A `-d` of a ref whose tip is `tip`.
    Deletes { tip: String },
    // The repository itself cannot be read.
    NoRepo,
    // A `git update-ref --stdin` of a ref whose tip is `tip`: what it moves the ref to cannot be read.
    Stdin { tip: String },
    // A move to `read`, which keeps the tip `tip`, with no `<old>` git can swap on, so nothing checks the tip as it moves.
    NoOld { tip: String, read: String },
}

// The first hand move of `staging` or `develop` in `cmd` (an update-ref, or one of the other movers the file's opening names) that would
// drop the ref's tip, carries no `<old>` for git to swap on, or whose repository or values cannot be read, the shell standing in
// `standing`.
#[must_use]
pub fn rewind(cmd: &str, standing: &str) -> Option<Rewind> {
    let home = karo_text::env::var("HOME");
    let mut dir = absolute(standing);
    tree::fed(cmd).iter().find_map(|(seg, feeder)| {
        let words: Vec<&str> = seg.split_whitespace().collect();
        let at = spelled::command_at(&words);
        if words.get(at) == Some(&"cd") {
            dir = joined(&dir, words.get(at + 1).copied().unwrap_or("~"), &home, cmd);
            return None;
        }
        let (sub, c) = git_sub(&words)?;
        // a git with no subcommand (`git --version`) has none, and nothing past it
        let args = words.get(sub + 1..).unwrap_or_default();
        let m = match words.get(sub) {
            Some(&"update-ref") => updated(args, cmd, written(&words, feeder.as_deref()))?,
            Some(&"branch") => branched(args)?,
            Some(&"checkout") => reset(args, &["-B"])?,
            Some(&"switch") => reset(args, &["-C", "--force-create"])?,
            Some(&"push") => pushed(args)?,
            _ => return None,
        };
        let repo = c.map_or_else(|| dir.clone(), |c| joined(&dir, c, &home, cmd));
        let new = match m.to {
            To::Rev(r) => tree::shown(r),
            To::Delete | To::Stdin(_) => String::new(),
        };
        let old = m.old.map(tree::shown);
        // a `--stdin` may move any branch it names, so each is judged, not the first alone
        let names = match &m.to {
            To::Stdin(names) => names.clone(),
            _ => vec![m.name],
        };
        names.into_iter().find_map(|name| {
            judged(&repo, name, &m.to, &new, old.as_deref()).map(|how| Rewind {
                branch: name,
                new: new.clone(),
                repo: repo.clone(),
                how,
            })
        })
    })
}

// Does the command write the input of the update-ref `--stdin` whose words are `words`? A heredoc or here-string is the command's own
// text, and so is the output of a `printf` or `echo` piped straight into it (`feeder`; one elsewhere in the command, `&& echo done`,
// writes no input); a file redirected in (`<`, `<(...)`) or any other command's output is not.
fn written(words: &[&str], feeder: Option<&str>) -> bool {
    if words.iter().any(|w| w.starts_with("<<")) {
        return true;
    }
    if words.iter().any(|w| w.starts_with('<')) {
        return false;
    }
    feeder.is_some_and(|seg| {
        let ws: Vec<&str> = seg.split_whitespace().collect();
        ws.get(spelled::command_at(&ws))
            .is_some_and(|w| ["printf", "echo"].iter().any(|p| spelled::names(w, p)))
    })
}

// `dir` made absolute against the hook's own directory, where the event named none or a relative one.
fn absolute(dir: &str) -> String {
    // an absolute `dir` replaces the hook's own directory in the join
    std::env::current_dir()
        .unwrap_or_default()
        .join(dir)
        .components()
        .collect::<PathBuf>()
        .to_string_lossy()
        .into_owned()
}

// `place` as the shell would stand there from `dir`, its quotes off and `home` read where the shell reads it in `cmd` (`"$CLONE"`
// stays the unreadable `$CLONE`).
fn joined(dir: &str, place: &str, home: &str, cmd: &str) -> String {
    let place = homed(&tree::shown(place), home, cmd);
    if place.starts_with('/') {
        place
    } else {
        Path::new(dir).join(place).to_string_lossy().into_owned()
    }
}

// `place` unquoted, the home put in where the shell expands it: `~` and `~/...` unquoted, `$HOME` and `${HOME}` unquoted or
// double-quoted - the shell's own forms, no other variable; a single-quoted word, `~user` and an unset home stay as written. The
// walk hands a plain quoted word over without its quotes, so whether `cmd` quoted it is read from `cmd` itself.
fn homed(place: &str, home: &str, cmd: &str) -> String {
    let bare = place.trim_matches(['"', '\'']);
    let quoted = |q: char| place.starts_with(q) || cmd.contains(&format!("{q}{bare}"));
    if home.is_empty() || quoted('\'') {
        return bare.to_owned();
    }
    let tilde = (!quoted('"')).then(|| bare.strip_prefix('~')).flatten();
    let rest = tilde
        .or_else(|| bare.strip_prefix("${HOME}"))
        .or_else(|| bare.strip_prefix("$HOME"));
    match rest {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => format!("{home}{rest}"),
        _ => bare.to_owned(),
    }
}

// What a hand move writes into the ref.
#[derive(Debug, PartialEq, Eq)]
enum To<'a> {
    // The new value as written.
    Rev(&'a str),
    // The ref deleted (or renamed away).
    Delete,
    // Whatever `git update-ref --stdin` reads, which the guard cannot see: the branches it may move.
    Stdin(Vec<&'static str>),
}

// A hand move of one of the two branches: which, what it writes, and the `<old>` git swaps on, if the command gives one.
#[derive(Debug, PartialEq, Eq)]
struct Moved<'a> {
    name: &'static str,
    to: To<'a>,
    old: Option<&'a str>,
}

// An update-ref's arguments: the branch they write, its new value and `<old>`; none for another ref. `--stdin` names no ref on
// the line, so it is a move of every branch the whole command `cmd` names where the command writes its input (`written`: a
// heredoc's or a pipe's text), and of both where it does not.
fn updated<'a>(args: &[&'a str], cmd: &str, written: bool) -> Option<Moved<'a>> {
    let mut positional = Vec::new();
    let mut delete = false;
    let mut words = args.iter().take_while(|a| !a.starts_with('#'));
    while let Some(a) = words.next() {
        match *a {
            "--stdin" => {
                let names = if written {
                    named(cmd)
                } else {
                    BRANCHES.to_vec()
                };
                return Some(Moved {
                    name: names.first().copied()?,
                    to: To::Stdin(names),
                    old: None,
                });
            }
            "-d" => delete = true,
            "-m" => {
                words.next();
            }
            _ if a.starts_with('-') => {}
            _ => positional.push(*a),
        }
    }
    let name = branch(positional.first()?)?;
    let (to, old) = if delete {
        (To::Delete, positional.get(1))
    } else {
        (To::Rev(positional.get(1)?), positional.get(2))
    };
    Some(Moved {
        name,
        to,
        old: old.copied(),
    })
}

// Each of the two branches named anywhere in `cmd`, a quoted or heredoc word's too, in the order first named.
pub(super) fn named(cmd: &str) -> Vec<&'static str> {
    let mut names = Vec::new();
    for b in cmd
        .split(|c: char| c.is_whitespace() || ['"', '\''].contains(&c))
        .filter_map(branch)
    {
        if !names.contains(&b) {
            names.push(b);
        }
    }
    names
}

// A `git branch` that writes one of the two branches: forced or made at a start point (`HEAD` where none is given), a rename or copy
// onto it (its source's tip the new value), or a delete or rename away from it. None where it only reads it (a copy from it, a
// listing) or writes another ref. A make counts only with no option or a forced one: with any other option it is unforced, and git itself
// refuses to make a branch that already has a tip. `git branch` takes no `<old>`, so git never checks the tip it moves from.
fn branched<'a>(args: &[&'a str]) -> Option<Moved<'a>> {
    let opts: Vec<&str> = args
        .iter()
        .copied()
        .filter(|a| a.starts_with('-'))
        .collect();
    let has = |long: &str, short: &str| {
        opts.iter().any(|o| {
            *o == long || (!o.starts_with("--") && o.chars().skip(1).any(|c| short.contains(c)))
        })
    };
    let names: Vec<&str> = args
        .iter()
        .copied()
        .filter(|a| !a.starts_with('-'))
        .collect();
    let moved = |name, to| {
        Some(Moved {
            name,
            to,
            old: None,
        })
    };
    if has("--delete", "dD") {
        return moved(names.iter().find_map(|a| branch(a))?, To::Delete);
    }
    let renames = has("--move", "mM");
    if renames || has("--copy", "cC") {
        let (from, onto) = match names.as_slice() {
            [onto] => ("HEAD", *onto),
            [from, onto, ..] => (*from, *onto),
            [] => return None,
        };
        if let Some(name) = branch(onto) {
            return moved(name, To::Rev(from));
        }
        return if renames {
            moved(branch(from)?, To::Delete)
        } else {
            None
        };
    }
    if !opts.is_empty() && !has("--force", "f") {
        return None;
    }
    moved(
        branch(names.first()?)?,
        To::Rev(names.get(1).copied().unwrap_or("HEAD")),
    )
}

// A `git checkout -B` / `git switch -C` (`opts` the forcing options) of one of the two branches: reset to its start point (`HEAD` where
// none is given), with no `<old>` git checks, as with `git branch -f`.
fn reset<'a>(args: &[&'a str], opts: &[&str]) -> Option<Moved<'a>> {
    let at = args.iter().position(|a| opts.contains(a))?;
    let name = branch(args.get(at + 1)?)?;
    let start = args[at + 2..]
        .iter()
        .copied()
        .find(|a| !a.starts_with('-'))
        .unwrap_or("HEAD");
    Some(Moved {
        name,
        to: To::Rev(start),
        old: None,
    })
}

// A `git push .` - into the repository itself - onto one of the two branches: a delete (`:staging`, `--delete`), or a forced move
// (`+src:staging`, `-f`, `--force`, `--force-with-lease`) with no `<old>` the guard can read. None for a plain push,
// which git refuses unless it fast-forwards the ref from its tip as it moves, nor for a push to another repository.
fn pushed<'a>(args: &[&'a str]) -> Option<Moved<'a>> {
    const VALUED: [&str; 5] = ["-o", "--push-option", "--repo", "--receive-pack", "--exec"];
    let (mut positional, mut skip, mut forced, mut delete) = (Vec::new(), false, false, false);
    for a in args.iter().copied() {
        if skip {
            skip = false;
        } else if VALUED.contains(&a) {
            skip = true;
        } else if a == "-d" || a == "--delete" {
            delete = true;
        } else if a == "-f" || a == "--force" || a.starts_with("--force-with-lease") {
            forced = true;
        } else if !a.starts_with('-') {
            positional.push(a);
        }
    }
    if positional.first() != Some(&".") {
        return None;
    }
    positional[1..].iter().find_map(|spec| {
        let (src, dst) = spec.rsplit_once(':').unwrap_or((spec, spec));
        let name = branch(dst)?;
        let src = src.trim_start_matches('+');
        let to = if delete || src.is_empty() {
            To::Delete
        } else if forced || spec.starts_with('+') {
            To::Rev(src)
        } else {
            return None;
        };
        Some(Moved {
            name,
            to,
            old: None,
        })
    })
}

// How the move drops the tip in `repo` (`to` what it writes, `new` its value as shown, `old` the `<old>` git swaps on); none where it
// keeps the tip and git checks it as it moves, or the repository reads and the ref has no tip yet.
fn judged(repo: &str, name: &str, to: &To, new: &str, old: Option<&str>) -> Option<How> {
    let git = |args: &[&str]| {
        let said = tool::ask(Path::new("/"), "git", &[&["-C", repo], args].concat(), "");
        said.ok().then_some(said.out)
    };
    let commit = |rev: &str| {
        let rev = format!("{}^{{commit}}", rev.trim_matches(['"', '\'']));
        git(&["rev-parse", "--verify", "-q", &rev])
    };
    if git(&["rev-parse", "--git-dir"]).is_none() {
        return Some(How::NoRepo);
    }
    let tip = commit(&format!("refs/heads/{name}"))?;
    match to {
        To::Delete => return Some(How::Deletes { tip }),
        To::Stdin(_) => return Some(How::Stdin { tip }),
        To::Rev(_) => {}
    }
    let Some(read) = commit(new) else {
        return Some(How::Unread { tip });
    };
    // judged from the <old> git swaps on, where the command gives one it can read: what the ref holds as it moves. Only a commit id
    // is one: a ref name git resolves again as it runs, so a hand-in landing between would become the <old>
    let from = old.filter(|o| is_id(o)).and_then(commit);
    let base = from.clone().unwrap_or_else(|| tip.clone());
    if git(&["merge-base", "--is-ancestor", &base, &read]).is_none() {
        return Some(How::Drops { tip: base, read });
    }
    from.is_none().then_some(How::NoOld { tip, read })
}

// The refusal: the tip the move drops, the cherry-pick onto it, the separate escape.
#[must_use]
pub fn refusal(r: &Rewind) -> String {
    let (b, repo) = (r.branch, &r.repo);
    let what = match &r.how {
        How::Drops { tip, read } => {
            let (tip, new) = (short(tip), short(read));
            format!(
                "{new} does not descend from `{b}`'s tip {tip}: the tip's commits would leave `{b}`.\n\
                 Put the new work on the tip instead, in {repo}:\n  \
                 git switch --detach {tip} && git cherry-pick {tip}..{new}\n  \
                 NO_BRANCH_OK=\"<why: 2+ words, 8+ characters>\" git update-ref refs/heads/{b} HEAD {tip}"
            )
        }
        How::Unread { tip } => format!(
            "the guard cannot read `{}` as a commit in {repo}, so cannot tell whether moving `{b}` to it\n\
             keeps the tip {}. Spell the new value as a commit id:\n  \
             NO_BRANCH_OK=\"<why: 2+ words, 8+ characters>\" git update-ref refs/heads/{b} <commit id> {}",
            r.new,
            short(tip),
            short(tip)
        ),
        How::Deletes { tip } => {
            let tip = short(tip);
            format!(
                "deleting `{b}` drops its tip {tip}. Move it forward instead, in {repo}:\n  \
                 NO_BRANCH_OK=\"<why: 2+ words, 8+ characters>\" git update-ref refs/heads/{b} <a commit descending from {tip}> {tip}"
            )
        }
        How::Stdin { tip } => format!(
            "the guard cannot read what `git update-ref --stdin` moves `{b}` to, so cannot tell whether it\n\
             keeps the tip {}. Move it by its own line, in {repo}:\n  \
             NO_BRANCH_OK=\"<why: 2+ words, 8+ characters>\" git update-ref refs/heads/{b} <new> {}",
            short(tip),
            short(tip)
        ),
        How::NoOld { tip, read } => {
            let (tip, new) = (short(tip), short(read));
            format!(
                "this move of `{b}` gives git no <old> commit id to swap on, so a hand-in landing after this check\n\
                 would be dropped unseen. Give the tip's id as <old>, in {repo}:\n  \
                 NO_BRANCH_OK=\"<why: 2+ words, 8+ characters>\" git update-ref refs/heads/{b} {new} {tip}"
            )
        }
        How::NoRepo => format!(
            "the guard cannot read a repository at {repo}, so cannot tell whether this\n\
             moves `{b}` off its tip. Name the repository by a literal path:\n  \
             NO_BRANCH_OK=\"<why: 2+ words, 8+ characters>\" git -C /the/clone update-ref refs/heads/{b} <new> <old>"
        ),
    };
    let filing = filing(b);
    format!(
        "BLOCKED (no-branch): {what}{filing}\n\n\
         NO_BRANCH_OK excuses a hand move, not one that drops the tip. To drop it on purpose, put\n\
         {TOKEN}=\"<why: 2+ words, 8+ characters>\" in the command as well."
    )
}

// The route to `staging` that needs no hand move, `make file-staged`. Every refusal naming staging gives it, the first one a session
// meets (`tiers::refusal`) too.
pub(super) fn filing(b: &str) -> &'static str {
    if b == "staging" {
        "\n\nTo put the clone's commits on staging, commit them there and run make file-staged."
    } else {
        ""
    }
}

// Is `old` a commit id, full or abbreviated? A ref name is not: git resolves it again as it moves.
fn is_id(old: &str) -> bool {
    let id = old.trim_matches(['"', '\'']);
    (4..=64).contains(&id.len()) && id.chars().all(|c| c.is_ascii_hexdigit())
}

fn short(id: &str) -> &str {
    id.get(..10).unwrap_or(id)
}
