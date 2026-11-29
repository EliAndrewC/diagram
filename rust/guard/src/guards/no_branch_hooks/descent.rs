//! A hand repair of `staging` or `develop` keeps the ref's tip (feature 464 T35). `NO_BRANCH_OK` lets a hand `git update-ref` of
//! either through, and the compare-and-swap's `<old>` was no protection: on 2026-11-29 ~09:10Z a commit made on 0e16c8857e was
//! swapped over staging after 464 T26's hand-in (b60c89c25c) had moved it, the `<old>` read after the move, so it matched, and T26
//! was off staging for two minutes. The hook runs before the command, so it reads the ref's tip itself and asks
//! `git merge-base --is-ancestor <tip> <new>`: a new value that drops the tip, or one it cannot read (a `$VAR`, a typo), is refused
//! with the cherry-pick onto the tip, whatever `NO_BRANCH_OK` says; `NO_BRANCH_REWIND_OK` is the separate escape for a drop meant.

use std::path::Path;

use super::tiers::{branch, git_sub};
use crate::shared::{spelled, tool, tree};

/// The escape for a move that drops the tip on purpose.
pub const TOKEN: &str = "NO_BRANCH_REWIND_OK";

/// A hand `git update-ref` whose new value does not descend from the ref's tip, or cannot be read.
#[derive(Debug, PartialEq, Eq)]
pub struct Rewind {
    pub branch: &'static str,
    pub tip: String,
    pub new: String,
    /// The new value as a commit, None where the guard could not read it.
    pub read: Option<String>,
    pub repo: String,
}

/// The first `git update-ref <staging|develop> <new>` of `cmd` that would drop the ref's tip, the shell standing in `standing`.
#[must_use]
pub fn rewind(cmd: &str, standing: &str) -> Option<Rewind> {
    let mut dir = standing.to_owned();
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
        judged(&repo, name, &tree::shown(new)).map(|(tip, read)| Rewind {
            branch: name,
            tip,
            new: tree::shown(new),
            read,
            repo,
        })
    })
}

/// `place` as the shell would stand there from `dir`.
fn joined(dir: &str, place: &str) -> String {
    if place.starts_with('/') {
        place.to_owned()
    } else {
        Path::new(dir).join(place).to_string_lossy().into_owned()
    }
}

/// The branch an update-ref's arguments write and the new value they give it; none for a delete, `--stdin` or another ref.
fn moved<'a>(args: &[&'a str]) -> Option<(&'static str, &'a str)> {
    let mut positional = Vec::new();
    let mut words = args.iter().take_while(|a| !a.starts_with('#'));
    while let Some(a) = words.next() {
        match *a {
            "-d" | "--stdin" => return None,
            "-m" => {
                words.next();
            }
            _ if a.starts_with('-') => {}
            _ => positional.push(*a),
        }
    }
    Some((branch(positional.first()?)?, positional.get(1)?))
}

/// The tip and the new value read in `repo`, where the move would drop the tip; none where it keeps it or the ref has no tip yet.
fn judged(repo: &str, name: &str, new: &str) -> Option<(String, Option<String>)> {
    let commit = |rev: &str| {
        let said = tool::ask(
            Path::new("/"),
            "git",
            &[
                "-C",
                repo,
                "rev-parse",
                "--verify",
                "-q",
                &format!("{rev}^{{commit}}"),
            ],
            "",
        );
        said.ok().then_some(said.out)
    };
    let tip = commit(&format!("refs/heads/{name}"))?;
    let Some(read) = commit(new.trim_matches(['"', '\''])) else {
        return Some((tip, None));
    };
    let keeps = tool::ask(
        Path::new("/"),
        "git",
        &["-C", repo, "merge-base", "--is-ancestor", &tip, &read],
        "",
    )
    .ok();
    (!keeps).then_some((tip, Some(read)))
}

/// The refusal: the tip the move drops, the cherry-pick onto it, the separate escape.
#[must_use]
pub fn refusal(r: &Rewind) -> String {
    let (b, tip) = (r.branch, short(&r.tip));
    let what = match &r.read {
        Some(new) => {
            let new = short(new);
            format!(
                "{new} does not descend from `{b}`'s tip {tip}: the tip's commits would leave `{b}`.\n\
                 Put the new work on the tip instead, in {}:\n  \
                 git switch --detach {tip} && git cherry-pick {tip}..{new}\n  \
                 NO_BRANCH_OK=\"<why>\" git update-ref refs/heads/{b} HEAD {tip}",
                r.repo
            )
        }
        None => format!(
            "the guard cannot read `{}` as a commit in {}, so cannot tell whether moving `{b}` to it\n\
             keeps the tip {tip}. Spell the new value as a commit id.",
            r.new, r.repo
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
