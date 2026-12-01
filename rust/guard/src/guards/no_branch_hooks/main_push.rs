//! UNDER THE TIERS NOBODY BUT THE LANE PUSHES TO MAIN (feature 464 T61; the GM 2026-11-29, evening: "Why not file tasks in
//! develop?" ... "Sounds good, I agree with your proposal, so please do that."). While the clone's `hand-in-base` is `staged`, main
//! moves only by the lane landing `develop`'s snapshot; a coordinator's filing goes onto `staging` by `make file-staged`, which the
//! correctness tier promotes to `develop` with the hand-ins. So a session's push to main is refused, naming that command: a
//! `git push` whose refspec writes `main`, `scripts/sync-with-main.sh done` or `push`, and `make land-tooling`. The lane's runner
//! pushes from its own process, never through a session's Bash call, so this hook never sees it; at `origin` and `clone` everything
//! passes as before. `MAIN_PUSH_OK` with a reason is the escape (a repair the GM asked for by hand).
//!
//! The repository is read where the command stands - the event's `cwd`, a `cd`, a `git -C`, a `make -C`, an absolute script
//! path - and a command whose place the hook cannot tell (no `cwd` and no literal path) passes: the knob is a clone's.
// GUARD_EDIT_OK: feature 464 T61 - a new operation: a session's push to main refused at hand-in-base staged, naming make file-staged
// GUARD_EDIT_OK: feature 463 T011 - fixing a guard: the staged read's common directory from the layout resolver, both layouts

use std::path::Path;

use super::tiers::git_sub;
use crate::shared::builder_pool::Base;
use crate::shared::{layout, spelled, tiers, tree};

/// The escape.
pub const TOKEN: &str = "MAIN_PUSH_OK";

/// A push to main the hook refuses at `staged`: the command as written and the repository it stands in.
#[derive(Debug, PartialEq, Eq)]
pub struct Push {
    pub command: String,
    pub repo: String,
}

/// Whether a refspec word writes main: `main`, `HEAD:main`, `+x:refs/heads/main`.
fn to_main(word: &str) -> bool {
    let dest = word
        .rsplit(':')
        .next()
        .unwrap_or(word)
        .trim_start_matches('+');
    dest == "main" || dest == "refs/heads/main"
}

/// `place` as the shell would stand there from `dir` ("" where `dir` is unknown and `place` relative).
fn joined(dir: &str, place: &str) -> String {
    let place = tree::shown(place);
    let place = place.trim_matches(['"', '\'']);
    if place.starts_with('/') {
        place.to_owned()
    } else if dir.is_empty() {
        String::new()
    } else {
        Path::new(dir).join(place).to_string_lossy().into_owned()
    }
}

/// The repository a push to main among `words` (one simple command) stands in, from `dir`; none where it is no such push.
fn pushes(words: &[&str], dir: &str) -> Option<String> {
    if let Some((sub, c)) = git_sub(words) {
        let writes = words.get(sub) == Some(&"push")
            && words[sub + 1..]
                .iter()
                .take_while(|w| !w.starts_with('#'))
                .any(|w| !w.starts_with('-') && to_main(w));
        return writes.then(|| c.map_or_else(|| dir.to_owned(), |c| joined(dir, c)));
    }
    let at = spelled::command_at(words);
    let word = *words.get(at)?;
    if spelled::names(word, "sync-with-main.sh") {
        if !matches!(words.get(at + 1), Some(&("done" | "push"))) {
            return None;
        }
        let script = joined(dir, word);
        let clone = Path::new(&script).parent().and_then(Path::parent);
        return Some(clone.map_or_else(String::new, |c| c.to_string_lossy().into_owned()));
    }
    if spelled::names(word, "make") && words[at + 1..].contains(&"land-tooling") {
        let c = words[at + 1..]
            .windows(2)
            .find(|w| w[0] == "-C")
            .map(|w| w[1]);
        return Some(c.map_or_else(|| dir.to_owned(), |c| joined(dir, c)));
    }
    None
}

/// Whether the repository at `repo` is a tree of a clone whose `hand-in-base` is `staged`: its git common directory from the layout
/// resolver (463 T011, FR-008; it was `git rev-parse --git-common-dir`), so a builder's or the coordinator's tree under
/// `/diagram/.worktrees/` (its `.git` a file) reads the coordinator's record, and no git is started. A place that is no directory is
/// none, as `git -C` refused it.
fn staged(repo: &str) -> bool {
    let at = Path::new(repo);
    at.is_dir()
        && layout::common_dir(at).is_some_and(|c| tiers::hand_in_base(&c) == Ok(Base::Staged))
}

/// The first push to main of `cmd` from a staged clone, the shell standing in `standing` ("" where the event named none).
#[must_use]
pub fn hit(cmd: &str, standing: &str) -> Option<Push> {
    // the cheap test first: a command naming none of the three never asks git
    if !(cmd.contains("push") || cmd.contains("sync-with-main") || cmd.contains("land-tooling")) {
        return None;
    }
    let mut dir = standing.to_owned();
    tree::commands(cmd).into_iter().find_map(|seg| {
        let words: Vec<&str> = seg.split_whitespace().collect();
        let at = spelled::command_at(&words);
        if words.get(at) == Some(&"cd") {
            dir = joined(&dir, words.get(at + 1).copied().unwrap_or("~"));
            return None;
        }
        let repo = pushes(&words, &dir).filter(|r| !r.is_empty())?;
        staged(&repo).then(|| Push {
            command: tree::shown(&seg),
            repo,
        })
    })
}

/// The refusal: why main is the lane's, and the command that files instead.
#[must_use]
pub fn refusal(p: &Push) -> String {
    format!(
        "BLOCKED (no-branch): a push to main from a clone whose hand-in-base is staged:\n  {}\n\n\
         Under the tiers only the lane moves main (it lands develop's snapshot). File the clone's commits onto\n\
         staging instead, in {}:\n  \
         make file-staged MSG=\"<the commit's subject>\" [FILES=\"<new paths>\"]\n\
         The correctness tier promotes them to develop, and the lane lands them on main. To push by hand\n\
         anyway (a repair the GM asked for), put {TOKEN}=\"<why, two words or more>\" in the command.\n\n\
         (rust/guard/src/guards/no_branch_hooks/main_push.rs; 464 T61)",
        p.command, p.repo
    )
}

#[cfg(test)]
mod tests;
