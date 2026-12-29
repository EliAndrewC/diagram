// Git in memory for the guards' tests (`karo_held_git`, asked through [`karo_git_seam`]), its answers given at [`crate::tool`] and [`crate::spawn`]. It stands in there,
// not as a parameter of each guard, because every one of the guards' git questions passes one of the two. A test build reads its
// thread's own environment in the same way (`env::VARS`). No normal build holds a line of this.
// PROCESS: TESTS_DECIDE_ON_VALUES.no_process_started

use std::cell::Cell;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Output};

use crate::tempdir::TempDir;
use crate::tool::Said;

pub use karo_git_seam::{dated, sharing, stage};

thread_local! {
    // The `git` commands answered in memory on this thread ([`asked`]).
    // PROCESS: NONE - a test-only counter, no process decision lies behind it.
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

// How many `git` commands the code under test has asked on this thread that its repositories in memory answered, a fixture's own ([`run`])
// not among them: a test counts a reader's questions by it, as `spawn::SPAWNED` counts the children it starts.
#[must_use]
pub fn asked() -> usize {
    ASKED.get()
}

// `said`, counted where it is an answer.
fn counted<T>(said: Option<T>) -> Option<T> {
    ASKED.set(ASKED.get() + usize::from(said.is_some()));
    said
}

// [`karo_git_seam::output`], counted.
pub(crate) fn output(cmd: &Command, input: &str) -> Option<Output> {
    counted(karo_git_seam::output(cmd, input))
}

// The file whose path this variable holds is told of each real `git` a test starts, a line of the test's name: `make rust-test` counts them
// by it (`rustc`'s `git_starts.rs`).
pub const STARTS: &str = "KARO_GIT_STARTS";

// `cmd` is about to be started: a real `git` is told to the file [`STARTS`] names. The test is its thread's name, `-` on a thread that a
// test made itself.
pub(crate) fn starting(cmd: &Command) {
    if cmd.get_program() == "git" {
        let _ = std::env::var_os(STARTS).map(|at| tell(Path::new(&at)));
    }
}

fn tell(at: &Path) -> std::io::Result<()> {
    let line = format!("{}\n", std::thread::current().name().unwrap_or("-"));
    let mut file = std::fs::File::options()
        .create(true)
        .append(true)
        .open(at)?;
    file.write_all(line.as_bytes())
}

fn told(said: karo_git_seam::Said) -> Said {
    Said {
        code: said.code,
        out: said.out,
        err: said.err,
    }
}

// `git <args>` in `dir` as this thread's repositories answer it, its last newlines off as `tool::ask` leaves them; None where the thread
// holds none, and the real git is asked. `program` is the command as made, whose environment may set what git prints.
pub(crate) fn answer(program: &Command, dir: &Path, args: &[&str]) -> Option<Said> {
    counted(karo_git_seam::answer(program, dir, args)).map(told)
}

// A fixture's own `git -C <repo> <args>`: `init` makes the repository, and the rest is asked of it.
//
// # Panics
//
// Where the repository cannot be made, or the command is one this does not know: a test's setup.
pub fn run(repo: &str, args: &[&str]) -> Said {
    told(karo_git_seam::run(repo, args))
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
