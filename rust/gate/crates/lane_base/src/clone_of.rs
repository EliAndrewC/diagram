// The clone a directory is in, read so that a git that could not answer is never read as no clone. Under load git can fail a call
// it would answer a moment later. Read as "not in a repository", that failure would leave a hand-in's runner unstarted and
// nothing said. Only git's own "not a git repository" (or "cannot change to" a directory that is gone) means no clone; anything
// else is asked again for up to [`WAIT_S`] and then said.
//
// "The clone" here is the git common directory, the one directory every tree of the clone shares, with the lane's home
// (`karo-lane/`) under it. It names no tree: a caller wanting one asks `karo_text::layout` with it. Git is asked, although
// `layout::common_dir` reads the same answer from the files, because git's own words are what tells no clone from no answer
// ([`read`]).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_gate_core::Reply;

// GUESS knob: the seconds git is asked again for the clone before the caller is told it could not answer. A git that fails under
// load usually answers on the next try, and the wait is paid only where git failed.
pub const WAIT_S: f64 = 30.0;

// A git's exit code, stdout and stderr; `None` the code where it could not run or ended by a signal.
pub type Said = (Option<i32>, String, String);

// The clone of `cwd` for a hand-in's start of `runner`, or none, with the reason added to `done`: always where git never
// answered, and where there is no clone only if `say_none`. Two starts follow a hand-in, and only the lane's says it, so it is
// said once.
pub fn for_hand_in(cwd: &Path, done: &mut Reply, runner: &str, say_none: bool) -> Option<PathBuf> {
    said(of(cwd), cwd, done, runner, say_none)
}

// The clone `cwd` is in, git asked again for up to [`WAIT_S`] where it failed: `Ok(None)` only on git's own word that there is
// none.
//
// # Errors
//
// Git gave no answer within [`WAIT_S`]: what it last said.
pub fn of(cwd: &Path) -> Result<Option<PathBuf>, String> {
    within(WAIT_S, &|| ask(cwd))
}

// [`for_hand_in`] over what [`within`] found.
pub fn said(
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

// The clone `ask` names: asked until it answers, for up to `wait_s`.
//
// # Errors
//
// Git gave no answer within `wait_s`: what it last said.
pub fn within(wait_s: f64, ask: &dyn Fn() -> Said) -> Result<Option<PathBuf>, String> {
    let last = std::cell::RefCell::new(read(ask()));
    if last.borrow().is_err() {
        crate::locks::within(wait_s, || {
            let now = read(ask());
            let done = now.is_ok();
            *last.borrow_mut() = now;
            done
        });
    }
    last.into_inner()
}

// One answer: exit 0 with a path the clone; git's own "not a git repository" or "cannot change to" (exit 128) no clone; anything
// else no answer.
fn read((code, out, err): Said) -> Result<Option<PathBuf>, String> {
    match code {
        Some(0) if !out.trim().is_empty() => Ok(Some(PathBuf::from(out.trim()))),
        Some(128) if err.contains("not a git repository") || err.contains("cannot change to") => {
            Ok(None)
        }
        _ => Err(format!("exit {code:?}: {}", err.trim())),
    }
}

// `git -C cwd rev-parse --path-format=absolute --git-common-dir`, its messages in git's own words (`LC_ALL=C`, which [`read`] reads).
fn ask(cwd: &Path) -> Said {
    karo_gate_core::spawn::output(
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
