// Git in memory for a test: a repository whose commits, refs and index are values this thread holds, its work tree files on disk as the
// guards read them. A fixture that runs the real `git init`, `add` and `commit` starts a process for each; here the fixture calls
// [`run`] with the same words, and every `git` the guard then asks through [`crate::tool`] is answered from the values. It stands in at
// `tool` and at [`crate::spawn`], not as a parameter of each guard, because every one of the guards' git questions passes one of the two;
// a subcommand it does not know goes to the real git where it is started through the second ([`output`]). A test build reads its thread's own environment in the same way (`env::VARS`). No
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

mod merge;
mod read;
mod state;
mod write;

use merge::let_go;
use state::Repo;

thread_local! {
    // The repositories this test thread made.
    static REPOS: RefCell<Vec<Repo>> = const { RefCell::new(Vec::new()) };
}

// An answer of `out`, as git prints it but for a list's last newline.
fn said(out: impl AsRef<str>) -> Said {
    Said {
        out: out.as_ref().to_owned(),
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

// `git <args>` in `dir` as this thread's repositories answer it, its last newlines off as `tool::ask` leaves them; None where the thread
// holds none, and the real git is asked.
pub(crate) fn answer(dir: &Path, args: &[&str]) -> Option<Said> {
    let mut said = asked(dir, args)?;
    said.out.truncate(said.out.trim_end_matches('\n').len());
    Some(said)
}

// [`answer`]'s, as git prints it but for a list's last newline. A repository whose directory is gone is let go first, so a later test of
// the same thread meets nothing of it.
fn asked(dir: &Path, args: &[&str]) -> Option<Said> {
    REPOS.with_borrow_mut(|repos| {
        repos.retain(|r| r.own.exists());
        if repos.is_empty() {
            return None;
        }
        let (at, words) = placed(dir, args);
        let Ok(at) = at.canonicalize() else {
            return Some(fails(128));
        };
        let Some(repo) = innermost(repos, &at) else {
            return Some(fails(128));
        };
        if words.starts_with(&["worktree", "add"]) {
            let tree = repo.linked(&at, words);
            repos.push(tree);
            return Some(fails(0));
        }
        if words.starts_with(&["worktree", "remove"]) {
            let before = repos.len();
            repos.retain(|r| !let_go(r, words));
            return Some(fails(if repos.len() < before { 0 } else { 128 }));
        }
        if words.starts_with(&["worktree", "list"]) {
            let common = repo.common.clone();
            let ours = repos.iter().filter(|r| r.common == common);
            return Some(said(ours.map(Repo::listed_tree).collect::<String>()));
        }
        let from = at.strip_prefix(&repo.top).unwrap_or(Path::new(""));
        let from = from.to_string_lossy().into_owned();
        Some(repo.git(&from, words))
    })
}

// The repository `at` stands in, the innermost: a linked tree may stand inside its checkout.
fn innermost<'a>(repos: &'a mut [Repo], at: &Path) -> Option<&'a mut Repo> {
    let holds = repos.iter_mut().filter(|r| at.starts_with(&r.top));
    holds.max_by_key(|r| r.top.as_os_str().len())
}

// What `cmd`, a git command made by hand and started through [`crate::spawn`] with `input` on its stdin, prints by [`asked`]. None where
// this thread holds no repository, or for a subcommand not known here (`for-each-ref`, `rev-list`): that goes to the real git.
pub(crate) fn output(cmd: &Command, input: &str) -> Option<Output> {
    if cmd.get_program() != "git" {
        return None;
    }
    let words: Vec<_> = cmd.get_args().map(OsStr::to_string_lossy).collect();
    let words: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
    let dir = cmd.get_current_dir().unwrap_or(Path::new("."));
    let rest = placed(dir, &words).1;
    state::known(rest.first()?)?;
    let said = if rest == ["cat-file", "--batch"] {
        batch(dir, &words, input)?
    } else {
        asked(dir, &words)?
    };
    let mut out = said.out;
    // a file's text stands as it is; the rest is lines
    let text = matches!(rest, ["show", spec] if spec.contains(':'));
    if !text && !out.is_empty() && !out.ends_with(['\n', '\0']) {
        out.push('\n');
    }
    Some(Output {
        status: ExitStatus::from_raw(said.code << 8),
        stdout: out.into_bytes(),
        stderr: said.err.into_bytes(),
    })
}

// `cat-file --batch`'s answer to `asks`, as [`asked`] gives another command's.
fn batch(dir: &Path, words: &[&str], asks: &str) -> Option<Said> {
    REPOS.with_borrow_mut(|repos| {
        if repos.is_empty() {
            return None;
        }
        let at = placed(dir, words).0.canonicalize().ok();
        let repo = at.and_then(|at| innermost(repos, &at));
        Some(repo.map_or_else(|| fails(128), |r| said(r.batch(asks))))
    })
}

// The stages of an unmerged `path` set as given - the merge base's text, the stopped side's and the incoming one's - as `git update-index
// --index-info` would.
//
// # Panics
//
// Where no repository of this thread is at `repo`: a test's setup.
pub fn stage(repo: &Path, path: &str, stages: [Option<&str>; 3]) {
    let top = repo.canonicalize().unwrap();
    REPOS.with_borrow_mut(|repos| {
        let repo = innermost(repos, &top).unwrap();
        repo.index.remove(path);
        let stages = stages.map(|s| s.map(str::to_owned));
        repo.stages.insert(path.to_owned(), stages);
    });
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
