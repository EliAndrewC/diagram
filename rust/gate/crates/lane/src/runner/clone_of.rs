//! THE CLONE A HAND-IN'S TREE IS IN (462 T641): the git common directory both hand-in starts ([`super::on_hand_in`],
//! [`super::on_hand_in_check_tier`]) run in, read so that a git that could not answer is never read as no clone. Why: the starts
//! asked `crate::lane::common_dir`, which reads any failed git as "not in a repository", so under load a hand-in at `staged`
//! started no correctness tier's runner and said nothing - the tier-start test's one red (stdout `handed in` alone, exit 0, 1 of 16
//! whole-crate runs at 4 copies beside 8 busy loops, 2026-12-01), reproduced 10 of 10 by a git failing that one call (exit 128).
//! T635's and T637's shape, a failed command read as an answer, at the hand-in's own read. Only git's own "not a git repository"
//! (or "cannot change to" a directory gone) is no clone; anything else is asked again for up to [`WAIT_S`], then said.
//!
//! "THE CLONE" HERE IS THE GIT COMMON DIRECTORY, in both layouts (463 T068): the clone's `.git` today, `/diagram/.git` in the
//! develop branch layout, the one directory every tree shares, asked from any of them - the lane's home (`l7r-lane/` under it). No
//! parent is taken, so nothing here names a tree; a caller wanting one asks `l7r_shared::layout` with it. Git is asked, not the
//! resolver's file read (`layout::common_dir`): the same answer, and git's own refusal words are what [`read`] tells no clone by.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_gate_core::Reply;

/// The seconds git is asked again for the clone before the hand-in says it could not answer (a GUESS knob, T637's
/// `GIT_DIR_WAIT_S` beside it: a git that fails under load answers on the next try; the wait is paid only where git failed).
pub(super) const WAIT_S: f64 = 30.0;

/// A git's exit code, stdout and stderr; `None` the code where it could not run or ended by a signal.
pub(super) type Said = (Option<i32>, String, String);

/// The clone of `cwd` for a hand-in's start of `runner`: its common directory, or `None` with `done` told why where that is not
/// silence - a git that never answered always, no clone only where `say_none` (the lane's start says it; the tier's, after it, not).
pub(super) fn for_hand_in(
    cwd: &Path,
    done: &mut Reply,
    runner: &str,
    say_none: bool,
) -> Option<PathBuf> {
    said(of(cwd), cwd, done, runner, say_none)
}

/// The clone `cwd` is in, git asked again for up to [`WAIT_S`] where it failed: `Ok(None)` only on git's own word that there is
/// none. Every read of the clone asks it - the hand-in's starts and, through `crate::lane::common_dir`, every lane verb and the hand
/// landing's hold (462 T643).
///
/// # Errors
///
/// Git gave no answer within [`WAIT_S`]: what it last said.
pub(crate) fn of(cwd: &Path) -> Result<Option<PathBuf>, String> {
    within(WAIT_S, &|| ask(cwd))
}

/// [`for_hand_in`] over what [`within`] found.
pub(super) fn said(
    found: Result<Option<PathBuf>, String>,
    cwd: &Path,
    done: &mut Reply,
    runner: &str,
    say_none: bool,
) -> Option<PathBuf> {
    match found {
        Ok(Some(common)) => Some(common),
        Ok(None) => {
            if say_none {
                let _ = writeln!(
                    done.stderr,
                    "lane: {} is in no git repository",
                    cwd.display()
                );
            }
            None
        }
        Err(e) => {
            let _ = writeln!(
                done.stderr,
                "lane: git could not say which clone {} is in ({e}) - {runner} is not started; run make lane-start",
                cwd.display()
            );
            None
        }
    }
}

/// The clone `ask` names: asked until it answers, for up to `wait_s`.
///
/// # Errors
///
/// Git gave no answer within `wait_s`: what it last said.
pub(super) fn within(wait_s: f64, ask: &dyn Fn() -> Said) -> Result<Option<PathBuf>, String> {
    let last = std::cell::RefCell::new(read(ask()));
    if last.borrow().is_err() {
        super::within(wait_s, || {
            let now = read(ask());
            let done = now.is_ok();
            *last.borrow_mut() = now;
            done
        });
    }
    last.into_inner()
}

/// One answer: exit 0 with a path the clone; git's own "not a git repository" or "cannot change to" (exit 128) no clone; anything
/// else no answer.
fn read((code, out, err): Said) -> Result<Option<PathBuf>, String> {
    match code {
        Some(0) if !out.trim().is_empty() => Ok(Some(PathBuf::from(out.trim()))),
        Some(128) if err.contains("not a git repository") || err.contains("cannot change to") => {
            Ok(None)
        }
        _ => Err(format!("exit {code:?}: {}", err.trim())),
    }
}

/// `git -C cwd rev-parse --path-format=absolute --git-common-dir`, its messages in git's own words (`LC_ALL=C`, which [`read`] reads).
fn ask(cwd: &Path) -> Said {
    l7r_gate_core::spawn::output(
        Command::new("git")
            .env("LC_ALL", "C")
            .arg("-C")
            .arg(cwd)
            .args(["rev-parse", "--path-format=absolute", "--git-common-dir"]),
    )
    .map_or((None, String::new(), String::new()), |o| {
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    })
}

#[cfg(test)]
mod tests;
