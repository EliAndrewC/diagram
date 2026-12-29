// The questions a test's git in memory is asked, as calls to whatever `git` this program was given ([`hold`]): `karo_held_git`, which gives itself
// as a test program that names it starts. No library names `karo_held_git`, so an edit of it compiles no library again.
//
// A program that was given none asks the real git wherever code under test does ([`output`], [`answer`], [`given`]); a fixture's own call
// stops its test, telling the line that is missing ([`MISSING`]).

use std::path::Path;
use std::process::{Command, Output};
use std::sync::OnceLock;

// What git answered.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub code: i32,
    pub out: String,
    pub err: String,
}

impl Said {
    // Its exit was 0.
    #[must_use]
    pub fn ok(&self) -> bool {
        self.code == 0
    }
}

type Shared = Box<dyn Fn() + Send + Sync>;

// The git in memory: one function a question, each told at its caller below.
pub struct Git {
    pub answer: fn(&Command, &Path, &[&str]) -> Option<Said>,
    pub output: fn(&Command, &str) -> Option<Output>,
    pub given: fn(&Path, &[&str], &str) -> Option<Output>,
    pub run: fn(&str, &[&str]) -> Said,
    pub dated: fn(Option<u64>, &mut dyn FnMut()),
    pub sharing: fn() -> Shared,
    pub mirrored: fn(&Path),
    pub stage: fn(&Path, &str, [Option<&str>; 3]),
}

static GIT: OnceLock<&'static Git> = OnceLock::new();

// What a fixture says in a test program that was given no git in memory.
pub const MISSING: &str = "this test program holds no git in memory: name karo_held_git in the crate's [dev-dependencies], and \
                           `#[cfg(test)] use karo_held_git as _;` in its src/lib.rs";

// `git` answers this program from here on; one it holds already stands.
pub fn hold(git: &'static Git) {
    GIT.get_or_init(|| git);
}

fn held() -> &'static Git {
    GIT.get().expect(MISSING)
}

// `git <args>` in `dir` as this thread's repositories answer it, its last newlines off; None where the thread holds none, and the real git
// is asked. `program` is the command as made, whose environment may set what git prints.
#[must_use]
pub fn answer(program: &Command, dir: &Path, args: &[&str]) -> Option<Said> {
    (GIT.get()?.answer)(program, dir, args)
}

// What `cmd`, started with `input` on its stdin, prints by this thread's repositories; None where the real git is to be asked.
#[must_use]
pub fn output(cmd: &Command, input: &str) -> Option<Output> {
    (GIT.get()?.output)(cmd, input)
}

// [`output`]'s answer to `git <words>` started in `dir`.
#[must_use]
pub fn given(dir: &Path, words: &[&str], input: &str) -> Option<Output> {
    (GIT.get()?.given)(dir, words, input)
}

// A fixture's own `git -C <repo> <args>`: `init` makes the repository, and the rest is asked of it.
//
// # Panics
//
// Where the repository cannot be made, or the command is one the git in memory does not know: a test's setup. So too each below.
#[allow(
    clippy::must_use_candidate,
    reason = "a fixture runs a command for what it does"
)]
pub fn run(repo: &str, args: &[&str]) -> Said {
    (held().run)(repo, args)
}

// `make` run with each commit it makes dated `when`, as `GIT_COMMITTER_DATE` and `GIT_AUTHOR_DATE` date the real git's; none is now.
pub fn dated<T>(when: Option<u64>, make: impl FnOnce() -> T) -> T {
    let (mut make, mut made) = (Some(make), None);
    (held().dated)(when, &mut || made = make.take().map(|m| m()));
    made.unwrap()
}

// This thread's repositories given to the threads the test, or the code it runs, starts: for each of them to call.
#[must_use]
pub fn sharing() -> impl Fn() + Send + Sync {
    (held().sharing)()
}

// The repository at `repo` has its refs and each tree's HEAD written in its git directory from here on, as git leaves them: for code that
// reads those files itself.
pub fn mirrored(repo: &Path) {
    (held().mirrored)(repo);
}

// The stages of an unmerged `path` set as given - the merge base's text, the stopped side's and the incoming one's - as `git update-index
// --index-info` would.
pub fn stage(repo: &Path, path: &str, stages: [Option<&str>; 3]) {
    (held().stage)(repo, path, stages);
}

// The linked tree `tree` of the repository whose common directory is `common`, made from files alone: its `.git` file, and its own
// directory under `worktrees/<id>` pointing back.
//
// # Panics
//
// Where a write fails: a test's setup.
pub fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    let back = format!("{}\n", tree.join(".git").display());
    std::fs::write(gd.join("gitdir"), back).unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
}

#[cfg(test)]
mod tests;
