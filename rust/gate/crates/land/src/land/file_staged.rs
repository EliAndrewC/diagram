//! THE COORDINATOR'S FILING ONTO `staging` (feature 464 T61; the GM 2026-11-29, evening: "Why not file tasks in develop?"):
//! `make file-staged MSG="<subject>" [FILES="<new paths>"]` (`l7r-gate land --file-staged`), run in the clone while `hand-in-base`
//! is `staged`. Under the tiers the coordinating session never pushes to main: its commits - `make task-add`, `make task-withdraw`,
//! ledger rows, request.md, arbiter rulings - go onto `staging`, the correctness tier promotes them to `develop` with the hand-ins,
//! and the lane lands `develop`'s snapshot on main.
//!
//! The steps, in the clone:
//! 1. refused, nothing done, unless `hand-in-base` is `staged` (at `origin` and `clone` a filing goes to main by
//!    `scripts/sync-with-main.sh done`, as before), outside the clone's own tree (a pool tree hands in by `make builder-done`), on
//!    unfinished work (`unfinished::refusals_sparing`, the tick's staged archive writes spared) or where `staging` does not exist;
//! 2. the clone's tracked changes, the tick's staged archive writes (`specs/*/archive/**`, `plan-done.md`, `tasks-done.md`: 464 T81
//!    stages them, 464 T95 lets them through step 1, where any other staged path still refuses), and the new paths `FILES` names,
//!    committed on its HEAD as `MSG` (refused with none given);
//! 3. that HEAD brought under `staging` by the swap (`branches::advance`, the one function that moves it): a fast-forward where
//!    `staging`'s tip is already HEAD's ancestor, else HEAD merged onto the tip by the taking of main's rules and verified end
//!    (`take_main::merge_as`) - so the clone's HEAD is always an ancestor of `staging` after, and what is unfiled is
//!    `staging..HEAD`, which `make builder-tree` reads (`builder_tree/settled.rs`);
//! 4. a lost swap (a hand-in moved `staging` first) is done again on the tip that stands, at most [`take_main::TAKE_TRIES`] times;
//! 5. the clone left detached at `staging`'s new tip.
//!
//! A merge the rules cannot finish is aborted, the clone back at its own commit, `staging` unmoved, and the stop names the hand
//! merge that makes the next run a fast-forward. Why a merge and not the hand-in's re-commit of the delta on the tip: a merge keeps
//! the clone's own commit in `staging`'s ancestry, so the clone converges with main once the lane lands, and "what is not yet
//! filed" stays one ancestry question.

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_shared::builder_pool::Base;
use l7r_shared::speckit::archive;

use super::branches::{self, short, Swap, STAGING};
use super::take_main::{self, common_dir, TAKE_TRIES};
use super::unfinished::{git, lines, refusals_sparing};

/// A filing's end: `staging`'s tip before, its tip after and how it got there - or the files that stop.
type Filed = Result<(String, String, String), Vec<String>>;

/// What a filing came to: the reply's line, or why it stopped.
fn said(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

fn refused(why: &str) -> Reply {
    said(
        String::new(),
        format!("file-staged: refused - nothing done: {why}\n"),
        2,
    )
}

/// A git call that must succeed, its output where it does.
fn must(tree: &Path, args: &[&str]) -> Result<String, String> {
    let (rc, out) = git(tree, args)?;
    if rc != 0 {
        return Err(format!("git {} failed: {}", args.join(" "), out.trim()));
    }
    Ok(out.trim().to_owned())
}

/// Whether a staged `path` is the tick's own archive write (464 T81 stages them; 464 T95): a feature directory's `plan-done.md`,
/// `tasks-done.md` or anything under its `archive/` ([`l7r_shared::speckit::archive::WRITTEN`]) - committed by step 2 with `MSG`, as
/// tracked changes are, where any other staged path is a commit somebody began and refuses.
fn the_tick_s(path: &str) -> bool {
    let mut parts = path.splitn(3, '/');
    let (Some("specs"), Some(feature), Some(rest)) = (parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let under = |dir: &str| rest.strip_prefix(dir).is_some_and(|r| r.starts_with('/'));
    !feature.is_empty()
        && archive::WRITTEN.iter().any(|w| {
            if *w == archive::DIR {
                under(w)
            } else {
                rest == *w
            }
        })
}

/// Why the clone at `tree` files nothing yet (step 1), none where it may.
fn ground(tree: &Path) -> Result<Option<String>, String> {
    let common = common_dir(tree)?;
    match l7r_shared::tiers::hand_in_base(&common) {
        Ok(Base::Staged) => {}
        Ok(_) => return Ok(Some("hand-in-base is not staged, so a filing goes to main as before: scripts/sync-with-main.sh done (make tiers says the setting)".to_owned())),
        Err(why) => return Ok(Some(format!("the knob hand-in-base cannot be read ({why}) - make tiers"))),
    }
    let own = must(tree, &["rev-parse", "--path-format=absolute", "--git-dir"])?;
    if Path::new(&own) != common {
        return Ok(Some(format!("{} is a linked tree, not the clone - a builder's tree hands in by make builder-done; file from the clone", tree.display())));
    }
    let open = refusals_sparing(tree, &the_tick_s)?;
    if !open.is_empty() {
        return Ok(Some(format!(
            "unfinished work in the clone: {}",
            open.join("; ")
        )));
    }
    if branches::tip(tree, STAGING)?.is_none() {
        return Ok(Some(format!(
            "{STAGING} does not exist - make tiers-init makes it"
        )));
    }
    Ok(None)
}

/// Step 2: the clone's tracked changes and `files` committed on HEAD as `msg`; whether a commit was made.
fn committed(tree: &Path, msg: &str, files: &[String]) -> Result<Result<bool, String>, String> {
    let changed = !git(tree, &["status", "--porcelain", "--untracked-files=no"])?
        .1
        .trim()
        .is_empty();
    if !changed && files.is_empty() {
        return Ok(Ok(false));
    }
    if msg.trim().is_empty() {
        return Ok(Err("the clone holds changes to file and no MSG= names the commit: make file-staged MSG=\"<subject>\"".to_owned()));
    }
    must(tree, &["add", "-u"])?;
    if !files.is_empty() {
        let mut args = vec!["add", "--"];
        args.extend(files.iter().map(String::as_str));
        must(tree, &args)?;
    }
    must(tree, &["commit", "-q", "-m", msg])?;
    Ok(Ok(true))
}

/// Step 3 and 4: `head` brought under `staging`, a lost swap done again on the tip that stands; `between` the test seam between
/// the commit and the swap. The tip `staging` now holds and how it got there, or the files that stop.
fn filed(tree: &Path, head: &str, between: Option<&dyn Fn()>) -> Result<Filed, String> {
    let mut tip = branches::tip(tree, STAGING)?.unwrap_or_default();
    let first = tip.clone();
    for _ in 0..=TAKE_TRIES {
        let ahead = git(tree, &["merge-base", "--is-ancestor", &tip, head])?.0 == 0;
        let (to, how) = if ahead {
            (head.to_owned(), "a fast-forward".to_owned())
        } else {
            let subject = format!(
                "file-staged: the clone's {} filed onto staging {}",
                short(head),
                short(&tip)
            );
            match take_main::merge_as(tree, head, &tip, &subject)? {
                Ok((to, kept)) if kept.is_empty() => (to, "merged".to_owned()),
                Ok((to, kept)) => (to, format!("merged, resolved: {}", kept.join(", "))),
                Err(stops) => {
                    must(tree, &["checkout", "-q", "--detach", head])?;
                    return Ok(Err(stops));
                }
            }
        };
        if let Some(seam) = between {
            seam();
        }
        match branches::advance(tree, STAGING, &to, &tip)? {
            Swap::Moved => {
                must(tree, &["checkout", "-q", "--detach", &to])?;
                return Ok(Ok((first, to, how)));
            }
            Swap::Lost(stands) => {
                must(tree, &["checkout", "-q", "--detach", head])?;
                tip = stands;
            }
        }
    }
    Err(format!(
        "the swap of {STAGING} was lost {} times running (it stands at {}) - the clone's commit {} stands at its HEAD, unfiled; run make file-staged again",
        TAKE_TRIES + 1,
        short(&tip),
        short(head)
    ))
}

/// The filing, from the clone at `tree`: `msg` the commit's subject, `files` the new paths to add, `between` the test seam (none
/// outside the tests).
#[must_use]
pub fn file(tree: &Path, msg: &str, files: &[String], between: Option<&dyn Fn()>) -> Reply {
    match run(tree, msg, files, between) {
        Ok(reply) => reply,
        Err(why) => said(String::new(), format!("file-staged: {why}\n"), 1),
    }
}

fn run(
    tree: &Path,
    msg: &str,
    files: &[String],
    between: Option<&dyn Fn()>,
) -> Result<Reply, String> {
    if let Some(why) = ground(tree)? {
        return Ok(refused(&why));
    }
    let made = match committed(tree, msg, files)? {
        Ok(made) => made,
        Err(why) => return Ok(refused(&why)),
    };
    let head = must(tree, &["rev-parse", "HEAD"])?;
    let unfiled = must(tree, &["rev-list", "--count", &format!("{STAGING}..HEAD")])?;
    if unfiled == "0" {
        return Ok(said(
            format!(
                "file-staged: nothing to file - {STAGING} already holds the clone's HEAD {}\n",
                short(&head)
            ),
            String::new(),
            0,
        ));
    }
    match filed(tree, &head, between)? {
        Ok((from, to, how)) => Ok(said(
            format!(
                "file-staged: {} commit(s) of the clone{} filed onto {STAGING}, {} -> {} ({how}); the clone stands at it - the correctness tier promotes it to develop (make lane-start where it is not running)\n",
                unfiled,
                if made { ", one just committed," } else { "" },
                short(&from),
                short(&to)
            ),
            String::new(),
            0,
        )),
        Err(stops) => Ok(said(
            String::new(),
            format!(
                "file-staged: STOPPED - {STAGING} unmoved, the clone back at its commit {}: the merge onto {STAGING} stops on {} - merge it by hand in the clone (git -C {c} merge --no-edit {STAGING}, resolve, git -C {c} commit), then make file-staged again (a fast-forward)\n",
                short(&head),
                lines(&stops.join("\n")).join("; "),
                c = tree.display()
            ),
            1,
        )),
    }
}

/// `l7r-gate land --file-staged` (`make file-staged`), from the clone: `MSG` and `FILES` read from the environment, as
/// `make builder-done` reads MSG.
#[must_use]
pub fn cli(tree: &Path) -> Reply {
    let msg = std::env::var("MSG").unwrap_or_default();
    let files: Vec<String> = std::env::var("FILES")
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    file(tree, &msg, &files, None)
}

#[cfg(test)]
mod tests;
