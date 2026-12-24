// Git in memory for the guards' tests ([`l7r_held_git`]), its answers given at [`crate::tool`] and [`crate::spawn`]. It stands in there,
// not as a parameter of each guard, because every one of the guards' git questions passes one of the two. A test build reads its
// thread's own environment in the same way (`env::VARS`). No normal build holds a line of this.

use std::path::Path;

use crate::tempdir::TempDir;
use crate::tool::Said;

pub(crate) use l7r_held_git::output;
pub use l7r_held_git::{dated, sharing, stage};

fn told(said: l7r_held_git::Said) -> Said {
    Said {
        code: said.code,
        out: said.out,
        err: said.err,
    }
}

// `git <args>` in `dir` as this thread's repositories answer it, its last newlines off as `tool::ask` leaves them; None where the thread
// holds none, and the real git is asked.
pub(crate) fn answer(dir: &Path, args: &[&str]) -> Option<Said> {
    l7r_held_git::answer(dir, args).map(told)
}

// A fixture's own `git -C <repo> <args>`: `init` makes the repository, and the rest is asked of it.
//
// # Panics
//
// Where the repository cannot be made, or the command is one this does not know: a test's setup.
pub fn run(repo: &str, args: &[&str]) -> Said {
    told(l7r_held_git::run(repo, args))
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
