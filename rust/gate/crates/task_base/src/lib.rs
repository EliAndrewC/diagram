// What the task gate's crates share: the modules below, and here the git and file helpers.

pub mod carried;
pub mod held;
pub mod history;
pub mod lacked;
pub mod open_tasks;
pub mod paperwork_tree;
pub mod place;
pub mod project;
pub mod run_held;
#[cfg(any(test, feature = "testkit"))]
pub mod testkit;

use std::path::{Path, PathBuf};
use std::process::Command;

use fancy_regex::Regex;
use karo_gate_core::Reply;
use karo_records::features::lookup;
use karo_text::py_text::strip;

// The text of a file, every line end made `\n`. Strictly UTF-8: a byte that is not is an error, never a replacement character.
pub fn read_strict(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = String::from_utf8(bytes)
        .map_err(|e| format!("UnicodeDecodeError: {}: {e}", path.display()))?;
    Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
}

// The program run in place of `git` on this thread, given by tests alone: one that cannot start reaches the paths for a git that did not
// start, without breaking the host's git.
thread_local! {
    static GIT: std::cell::RefCell<Option<std::ffi::OsString>> = const { std::cell::RefCell::new(None) };
}

// A `git` command, unstarted: the program given on this thread ([`with_git`]), else `git`. Every git this crate starts is made here.
#[must_use]
pub fn git_command() -> Command {
    Command::new(
        GIT.with(|g| g.borrow().clone())
            .unwrap_or_else(|| "git".into()),
    )
}

// `f` run with `program` as this thread's git ([`git_command`]); the program given before is restored after.
#[cfg(any(test, feature = "testkit"))]
pub fn with_git<R>(program: impl Into<std::ffi::OsString>, f: impl FnOnce() -> R) -> R {
    let prior = GIT.with(|g| g.borrow_mut().replace(program.into()));
    let out = f();
    GIT.with(|g| *g.borrow_mut() = prior);
    out
}

// `git <args>` in `root`, started again where the start failed for a passing reason (`karo_gate_core::spawn`): its output, or why it did
// not start - an error, never an empty answer.
pub fn git_out(root: &Path, args: &[&str]) -> std::io::Result<std::process::Output> {
    karo_gate_core::spawn::output(git_command().arg("-C").arg(root).args(args))
}

// `git <args>` in `root` ([`git_out`]): its exit code (`None` when git could not start, its tries spent) and its stdout as text.
#[expect(
    clippy::must_use_candidate,
    reason = "its callers run many a git step for its effect alone"
)]
pub fn git(root: &Path, args: &[&str]) -> (Option<i32>, Vec<u8>) {
    git_out(root, args).map_or((None, Vec::new()), |o| (o.status.code(), o.stdout))
}

// `path` written with `data`; a failure's error names the path.
pub fn write_file(path: &Path, data: &[u8]) -> Result<(), String> {
    std::fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
}

// `git rev-parse <args>` in `root`: its output stripped, or "" where git says that `root` is in no repository, or is a directory that is
// gone. `LC_ALL=C` keeps git's messages in English, because only their words tell these two from another failure that also exits 128.
//
// # Errors
//
// Any other failure: the tree, git's exit status and its stderr, or why git did not start. It is never the "" above, since callers build
// paths from the answer and would build a relative one.
pub fn rev_parse(root: &Path, args: &[&str]) -> Result<String, String> {
    let asked = format!("git rev-parse {} in {}", args.join(" "), root.display());
    let o = unstarted(
        karo_gate_core::spawn::output(
            crate::git_command()
                .env("LC_ALL", "C")
                .arg("-C")
                .arg(root)
                .arg("rev-parse")
                .args(args),
        ),
        &format!("{asked} did not start: "),
    )?;
    let err = String::from_utf8_lossy(&o.stderr);
    match o.status.code() {
        Some(0) => Ok(strip(&String::from_utf8_lossy(&o.stdout)).to_owned()),
        Some(128) if err.contains("not a git repository") || err.contains("cannot change to") => {
            Ok(String::new())
        }
        code => Err(format!(
            "{asked} failed (exit {}): {}",
            exit_words(code),
            strip(&err)
        )),
    }
}

// A program's start, its error said after `before` (`<what> did not start: `). It is a function of its own so that a test can hand it a
// failed start.
pub fn unstarted(
    r: std::io::Result<std::process::Output>,
    before: &str,
) -> Result<std::process::Output, String> {
    r.map_err(|e| format!("{before}{e}"))
}

// An exit code's words: the code, or "by a signal" where a signal ended the program.
#[must_use]
pub fn exit_words(code: Option<i32>) -> String {
    code.map_or_else(|| "by a signal".to_owned(), |c| c.to_string())
}

// The git common directory as `rev-parse --path-format=absolute --git-common-dir` prints it, stripped ("" outside a repository), from
// `root`.
//
// # Errors
//
// A git that failed otherwise ([`rev_parse`]): what it said.
pub fn common_text(root: &Path) -> Result<String, String> {
    rev_parse(root, &["--path-format=absolute", "--git-common-dir"])
}

// `git rev-parse --show-toplevel` in `cwd`, stripped; `.` where `cwd` is in no repository.
//
// # Errors
//
// A git that failed otherwise ([`rev_parse`]): what it said.
pub fn toplevel_or_dot(cwd: &Path) -> Result<PathBuf, String> {
    let text = rev_parse(cwd, &["--show-toplevel"])?;
    Ok(if text.is_empty() {
        PathBuf::from(".")
    } else {
        PathBuf::from(text)
    })
}

// The time now, as seconds since the epoch.
#[must_use]
pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

// `%Y-%m-%dT%H:%M:%SZ` of a UTC time.
#[expect(clippy::many_single_char_names, reason = "the fields of a date")]
#[must_use]
pub fn utc_text(secs: u64) -> String {
    let (y, m, d, h, mi, s) = karo_os::log::civil(secs);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

#[must_use]
pub fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// A failure that ends the command: what it had printed, then the message after a `Traceback` line, exit 1 - the form of an uncaught
// Python exception.
#[must_use]
pub fn raised(tool: &str, stdout: String, stderr: &str, why: &str) -> Reply {
    reply(
        stdout,
        format!("{stderr}Traceback (most recent call last):\n  karo-gate {tool}\n{why}\n"),
        1,
    )
}

// A task pattern, compiled with no step limit. Under the limit `fancy_regex` gives up a word-boundary search past a million steps, about
// one a character, with an error that its iterators repeat without advancing: a scan over a megabyte of tasks and plans, which a large
// feature has, would never end.
#[must_use]
pub fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// The directory of the one feature that `key` names in the tree at `root`, open or closed; an error where it stands nowhere
// or twice.
//
// # Errors
//
// The lookup's [`lookup::Missed`], said.
pub fn feature_at(root: &Path, key: &str) -> Result<PathBuf, String> {
    lookup::feature(lookup::At::Tree(root), key)
        .map(|f| root.join(f.path))
        .map_err(|m| m.to_string())
}

// The path from the root of the feature `key` names at revision `rev` of the repository `root` stands in; none where it stands
// nowhere or twice.
#[must_use]
pub fn feature_path_at(root: &Path, rev: &str, key: &str) -> Option<String> {
    lookup::feature(lookup::At::Rev(root, rev), key)
        .ok()
        .map(|f| f.path)
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
