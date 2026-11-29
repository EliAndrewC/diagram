//! A hand repair of `staging` or `develop` keeps the ref's tip (feature 464 T35). `NO_BRANCH_OK` lets a hand `git update-ref` of
//! either through, and the compare-and-swap's `<old>` was no protection: on 2026-11-29 ~09:10Z a commit made on 0e16c8857e was
//! swapped over staging after 464 T26's hand-in (b60c89c25c) had moved it, the `<old>` read after the move, so it matched, and T26
//! was off staging for two minutes. The hook runs before the command, so it reads the ref's tip itself and asks
//! `git merge-base --is-ancestor <tip> <new>`: a new value that drops the tip, or one it cannot read (a `$VAR`, a typo), is refused
//! with the cherry-pick onto the tip, whatever `NO_BRANCH_OK` says; `NO_BRANCH_REWIND_OK` is the separate escape for a drop meant.
//!
//! Two more holes, closed by the tier review of batch lane-21 (f26, f27): a repository the guard cannot read (a `$VAR` `-C`, a
//! `cd ~/clone`) is refused, asking for a literal path - it was read as a ref with no tip, a creation, and passed unjudged; and a
//! `-d` of a ref that has a tip drops the whole tip, so it is refused like any other drop (a delete then a re-creation in a second
//! command was the incident's swap with neither step judged). A ref with no tip in a repository that reads - a creation, or a
//! delete of nothing - still passes: there is no tip to lose.
// GUARD_EDIT_OK: repair r43 (lane-21's fix-up) - review f26 and f27: an unreadable repository and a delete of a tip are judged

use std::path::{Path, PathBuf};

use super::tiers::{branch, git_sub};
use crate::shared::{spelled, tool, tree};

/// The escape for a move that drops the tip on purpose.
pub const TOKEN: &str = "NO_BRANCH_REWIND_OK";

/// A hand `git update-ref` of `staging` or `develop` the guard refuses: how it drops the tip, or why it cannot tell.
#[derive(Debug, PartialEq, Eq)]
pub struct Rewind {
    pub branch: &'static str,
    /// The new value as the command wrote it; empty for a delete.
    pub new: String,
    pub repo: String,
    pub how: How,
}

/// How a hand move drops the ref's tip, or why the guard cannot tell.
#[derive(Debug, PartialEq, Eq)]
pub enum How {
    /// The new value, read as the commit `read`, does not descend from `tip`.
    Drops { tip: String, read: String },
    /// The new value cannot be read as a commit.
    Unread { tip: String },
    /// A `-d` of a ref whose tip is `tip`.
    Deletes { tip: String },
    /// The repository itself cannot be read (review f26).
    NoRepo,
}

/// The first `git update-ref <staging|develop> <new>` (or `-d`) of `cmd` that would drop the ref's tip, or whose repository or new
/// value cannot be read, the shell standing in `standing`.
#[must_use]
pub fn rewind(cmd: &str, standing: &str) -> Option<Rewind> {
    let mut dir = absolute(standing);
    tree::commands(cmd).into_iter().find_map(|seg| {
        let words: Vec<&str> = seg.split_whitespace().collect();
        let at = spelled::command_at(&words);
        if words.get(at) == Some(&"cd") {
            dir = joined(&dir, words.get(at + 1).copied().unwrap_or("~"));
            return None;
        }
        let (sub, c) = git_sub(&words)?;
        if words.get(sub) != Some(&"update-ref") {
            return None;
        }
        let (name, new) = moved(&words[sub + 1..])?;
        let repo = c.map_or_else(|| dir.clone(), |c| joined(&dir, c));
        let new = new.map(tree::shown);
        judged(&repo, name, new.as_deref()).map(|how| Rewind {
            branch: name,
            new: new.unwrap_or_default(),
            repo,
            how,
        })
    })
}

/// `dir` made absolute against the hook's own directory, where the event named none or a relative one.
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

/// `place` as the shell would stand there from `dir`, its quotes off (`"$CLONE"` stays the unreadable `$CLONE`).
fn joined(dir: &str, place: &str) -> String {
    let place = tree::shown(place);
    let place = place.trim_matches(['"', '\'']);
    if place.starts_with('/') {
        place.to_owned()
    } else {
        Path::new(dir).join(place).to_string_lossy().into_owned()
    }
}

/// The branch an update-ref's arguments write and the new value they give it, none for a delete; none at all for `--stdin` or
/// another ref.
fn moved<'a>(args: &[&'a str]) -> Option<(&'static str, Option<&'a str>)> {
    let mut positional = Vec::new();
    let mut delete = false;
    let mut words = args.iter().take_while(|a| !a.starts_with('#'));
    while let Some(a) = words.next() {
        match *a {
            "--stdin" => return None,
            "-d" => delete = true,
            "-m" => {
                words.next();
            }
            _ if a.starts_with('-') => {}
            _ => positional.push(*a),
        }
    }
    let name = branch(positional.first()?)?;
    if delete {
        return Some((name, None));
    }
    Some((name, Some(positional.get(1)?)))
}

/// How the move drops the tip in `repo` (`new` none for a delete); none where it keeps it, or the repository reads and the ref has
/// no tip yet.
fn judged(repo: &str, name: &str, new: Option<&str>) -> Option<How> {
    let git = |args: &[&str]| {
        let said = tool::ask(Path::new("/"), "git", &[&["-C", repo], args].concat(), "");
        said.ok().then_some(said.out)
    };
    let commit = |rev: &str| git(&["rev-parse", "--verify", "-q", &format!("{rev}^{{commit}}")]);
    if git(&["rev-parse", "--git-dir"]).is_none() {
        return Some(How::NoRepo);
    }
    let tip = commit(&format!("refs/heads/{name}"))?;
    let Some(new) = new else {
        return Some(How::Deletes { tip });
    };
    let Some(read) = commit(new.trim_matches(['"', '\''])) else {
        return Some(How::Unread { tip });
    };
    let keeps = git(&["merge-base", "--is-ancestor", &tip, &read]).is_some();
    (!keeps).then_some(How::Drops { tip, read })
}

/// The refusal: the tip the move drops, the cherry-pick onto it, the separate escape.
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
                 NO_BRANCH_OK=\"<why>\" git update-ref refs/heads/{b} HEAD {tip}"
            )
        }
        How::Unread { tip } => format!(
            "the guard cannot read `{}` as a commit in {repo}, so cannot tell whether moving `{b}` to it\n\
             keeps the tip {}. Spell the new value as a commit id.",
            r.new,
            short(tip)
        ),
        How::Deletes { tip } => {
            let tip = short(tip);
            format!(
                "deleting `{b}` drops its tip {tip}. Move it forward instead, in {repo}:\n  \
                 NO_BRANCH_OK=\"<why>\" git update-ref refs/heads/{b} <a commit descending from {tip}> {tip}"
            )
        }
        How::NoRepo => format!(
            "the guard cannot read a repository at {repo}, so cannot tell whether this\n\
             moves `{b}` off its tip. Name the repository by a literal path: git -C /the/clone update-ref ..."
        ),
    };
    format!(
        "BLOCKED (no-branch): {what}\n\n\
         NO_BRANCH_OK excuses a hand move, not one that drops the tip. To drop it on purpose, put\n\
         {TOKEN}=\"<why, two words or more>\" in the command as well."
    )
}

fn short(id: &str) -> &str {
    id.get(..10).unwrap_or(id)
}
