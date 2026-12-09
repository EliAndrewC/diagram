//! WHICH WAITING HAND-INS `origin/main` ALREADY HOLDS, ASKED IN TWO SPAWNS (feature 477 T249). What the lane holds ([`super::holds`])
//! and the heartbeat's stall ([`super::heartbeat::standing`]) each asked `git merge-base --is-ancestor <commit> origin/main` once a
//! waiting hand-in: 576 spawns, 20.9 s of a 44 s pool-idle Stop on 2026-12-09 (the GM saw the Stop pass 45 s). Here the same
//! question is asked of them all at once, kept in the Stop's one reading ([`super::Reading::on_main`]):
//!
//! - `git cat-file --batch-check` resolves each commit as written to its object, and says which are missing or no commit - a commit
//!   `merge-base` could not read is not held, as before;
//! - `git rev-list --stdin ^<main>` lists every commit the resolved ones reach that main does not: a commit is main's ancestor
//!   exactly when it is not listed (it reaches itself). One walk, from the hand-ins down to main, for all of them.
//!
//! A git that cannot be started or fails holds none, as a failed `merge-base` held none.
// GUARD_EDIT_OK: feature 477 T249 - the Stop's ancestry questions asked in two spawns, not one a waiting hand-in

use std::collections::HashSet;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

/// `git -C common <args>` fed `ask` on its stdin: its stdout where it started and succeeded, else none.
fn piped(common: &Path, args: &[&str], ask: String) -> Option<String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(common)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = crate::spawn::spawn(&mut cmd).ok()?;
    // written from its own thread: a reply larger than the pipe would otherwise stop git while the asks are still being written
    let writer = child.stdin.take().map(|mut stdin| {
        std::thread::spawn(move || {
            let _ = stdin.write_all(ask.as_bytes());
        })
    });
    let done = child.wait_with_output().ok();
    let _ = writer.map(std::thread::JoinHandle::join);
    done.filter(|d| d.status.success())
        .map(|d| String::from_utf8_lossy(&d.stdout).into_owned())
}

/// Of `commits` (as written), those the ref `main` of the repository at `common` contains by ancestry; no git spawned for none.
#[must_use]
pub fn contained<'a>(
    common: &Path,
    commits: impl IntoIterator<Item = &'a str>,
    main: &str,
) -> HashSet<String> {
    let asked: Vec<&str> = commits.into_iter().collect();
    held(common, &asked, main)
}

/// [`contained`]'s work over the commits collected, outside its generic body: a closure there is one function a caller's type,
/// and the coverage run counts a line no test runs in any one of them as unreached.
fn held(common: &Path, asked: &[&str], main: &str) -> HashSet<String> {
    if asked.is_empty() {
        return HashSet::new();
    }
    let ask: String = asked.iter().flat_map(|c| [*c, "\n"]).collect();
    let check = ["cat-file", "--batch-check=%(objectname) %(objecttype)"];
    let Some(kinds) = piped(common, &check, ask) else {
        return HashSet::new();
    };
    // one reply line an ask, in order: `<oid> commit`, else `<name> missing` (or `ambiguous`, or another kind)
    let resolved: Vec<(&str, &str)> = asked
        .iter()
        .zip(kinds.lines())
        .filter_map(|(c, l)| {
            l.split_once(' ')
                .filter(|(_, kind)| *kind == "commit")
                .map(|(oid, _)| (*c, oid))
        })
        .collect();
    if resolved.is_empty() {
        return HashSet::new();
    }
    let walk: String = resolved.iter().flat_map(|(_, oid)| [*oid, "\n"]).collect();
    let Some(off) = piped(common, &["rev-list", "--stdin", &format!("^{main}")], walk) else {
        return HashSet::new();
    };
    let off: HashSet<&str> = off.lines().collect();
    resolved
        .into_iter()
        .filter(|(_, oid)| !off.contains(oid))
        .map(|(c, _)| c.to_owned())
        .collect()
}

#[cfg(test)]
mod tests;
