// Git in memory for a test: a repository whose commits, refs and index are values this thread holds, its work tree files on disk as the
// guards read them. A fixture that runs the real `git init`, `add` and `commit` starts a process for each; here the fixture calls
// [`run`] with the same words, and every `git` the guard then asks through [`crate::tool`] is answered from the values. It stands in at
// `tool`, not as a parameter of each guard, because most of the guards' git questions pass there; those started through [`crate::spawn`]
// go to the real git, but for `ls-tree` ([`output`]). A test build reads its thread's own environment in the same way (`env::VARS`). No
// normal build holds a line of this.
//
// A test thread with no such repository asks the real git. `git/tests/e2e.rs` runs one script of these commands on both and compares
// each answer. A command or option this does not know panics, so a guard's new question is never answered wrongly.

use std::cell::RefCell;
use std::ffi::OsStr;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};

use crate::tempdir::TempDir;
use crate::tool::Said;

mod read;
mod state;
mod write;

use state::Repo;

thread_local! {
    // The repositories this test thread made.
    static REPOS: RefCell<Vec<Repo>> = const { RefCell::new(Vec::new()) };
}

// An answer of `out`, its last newlines off as `tool::ask` leaves it.
fn said(out: impl AsRef<str>) -> Said {
    Said {
        out: out.as_ref().trim_end_matches('\n').to_owned(),
        ..Said::default()
    }
}

// An answer of the exit `code` alone, with nothing said: a refusal, or at 0 a success.
fn fails(code: i32) -> Said {
    Said {
        code,
        ..Said::default()
    }
}

// Git's own options read past: the directory its `-C`s end at, and the words from its subcommand on.
fn placed<'a>(dir: &Path, args: &'a [&'a str]) -> (PathBuf, &'a [&'a str]) {
    let (mut at, mut rest) = (dir.to_path_buf(), args);
    while let [opt @ ("-C" | "-c"), value, more @ ..] = rest {
        if *opt == "-C" {
            at.push(value);
        }
        rest = more;
    }
    (at, rest)
}

// `git <args>` in `dir` as this thread's repositories answer it; None where the thread holds none, and the real git is asked. One
// whose directory is gone is let go first, so a later test of the same thread meets nothing of it.
pub(crate) fn answer(dir: &Path, args: &[&str]) -> Option<Said> {
    REPOS.with_borrow_mut(|repos| {
        repos.retain(|r| r.own.exists());
        if repos.is_empty() {
            return None;
        }
        let (at, words) = placed(dir, args);
        let Ok(at) = at.canonicalize() else {
            return Some(fails(128));
        };
        // the innermost: a linked tree may stand inside its checkout
        let holds = repos.iter_mut().filter(|r| at.starts_with(&r.top));
        let Some(repo) = holds.max_by_key(|r| r.top.as_os_str().len()) else {
            return Some(fails(128));
        };
        if words.starts_with(&["worktree", "add"]) {
            let tree = repo.linked(&at, words);
            repos.push(tree);
            return Some(fails(0));
        }
        let from = at.strip_prefix(&repo.top).unwrap_or(Path::new(""));
        let from = from.to_string_lossy().into_owned();
        Some(repo.git(&from, words))
    })
}

// What `cmd`, a `git ls-tree` made by hand and started through [`crate::spawn::output`], prints by [`answer`]: the listing that a
// feature's lookup asks for at a revision. None where this thread holds no repository, or for any other command: those asked that way
// (`for-each-ref`, `rev-list`) go to the real git.
pub(crate) fn output(cmd: &Command) -> Option<Output> {
    if cmd.get_program() != "git" {
        return None;
    }
    let words: Vec<_> = cmd.get_args().map(OsStr::to_string_lossy).collect();
    let words: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
    let dir = cmd.get_current_dir().unwrap_or(Path::new("."));
    if placed(dir, &words).1.first() != Some(&"ls-tree") {
        return None;
    }
    let said = answer(dir, &words)?;
    Some(Output {
        status: ExitStatus::from_raw(said.code << 8),
        stdout: said.out.into_bytes(),
        stderr: said.err.into_bytes(),
    })
}

// A fixture's own `git -C <repo> <args>`: `init` makes the repository, and the rest is asked of it.
//
// # Panics
//
// Where the repository cannot be made, or the command is one this does not know: a test's setup.
pub fn run(repo: &str, args: &[&str]) -> Said {
    let (mut at, words) = placed(Path::new(repo), args);
    if words.first() == Some(&"init") {
        // `init <directory>`, named whole
        if let Some(named) = words.last().filter(|w| w.starts_with('/')) {
            at = PathBuf::from(named);
        }
        // a linked tree's `.git` file stands as the fixture wrote it
        if !at.join(".git").exists() {
            std::fs::create_dir_all(at.join(".git")).unwrap();
        }
        let made = Repo::new(at.canonicalize().unwrap());
        REPOS.with_borrow_mut(|repos| repos.push(made));
        return fails(0);
    }
    answer(Path::new("/"), &[&["-C", repo], args].concat()).unwrap()
}

// A repository of its own directory, which no test looks in: while it is held, every other directory of this thread is outside any
// repository, answered with no process started.
#[must_use]
pub fn elsewhere() -> TempDir {
    let d = TempDir::new("git-elsewhere");
    run(&d.path().to_string_lossy(), &["init", "-q"]);
    d
}

#[cfg(test)]
mod tests;
