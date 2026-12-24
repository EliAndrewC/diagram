// The landing crates' repositories in memory (`l7r_held_git`): `git` started through `l7r_base::spawn`, by a fixture or by the code under
// test, is answered from values and no process runs. So are the two other programs `make builder-done` and `make task-add` start there:
// `flock` and `make -n quick`. Each stands in place of the fixture of its name that asks the real git.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures;

// A Makefile whose `quick` has no check to run, for a tree a test files a task in. Its one line is of the kind the filing sets aside, so
// no check is started.
pub const QUICK: &str = "quick:\n\t@printf 'quick\\n'\n";

// Has this thread's `git` answered from the repositories it holds in memory; one it does not hold is the real git's. A lock is free,
// since each test runs its commands one after another; one that describes a holder asks [`locks_real`]. `make -n quick` lists the line of [`QUICK`] where
// that is the tree's Makefile; any other Makefile is the real make's.
fn answered() {
    let answers = |cmd: &Command, input: &str| match cmd.get_program().to_str() {
        Some("flock") => Some(said("")),
        Some("make") => {
            let makefile = cmd.get_current_dir()?.join("Makefile");
            let held = std::fs::read_to_string(makefile).is_ok_and(|text| text == QUICK);
            held.then(|| said("printf 'quick\\n'\n"))
        }
        _ => l7r_held_git::output(cmd, input),
    };
    l7r_base::spawn::answering(Some(Rc::new(answers)));
}

// Has this thread's `git` alone answered, for a test that asks whether a lock is held: its `flock` is the real one.
pub fn locks_real() {
    let answers = |cmd: &Command, input: &str| l7r_held_git::output(cmd, input);
    l7r_base::spawn::answering(Some(Rc::new(answers)));
}

// A program that printed `out` and exited 0.
fn said(out: &str) -> Output {
    Output {
        status: ExitStatus::default(),
        stdout: out.into(),
        stderr: Vec::new(),
    }
}

// `git init` at `root`, in memory: its `main` holds nothing yet.
pub fn init(root: &Path) {
    answered();
    l7r_held_git::run(&root.to_string_lossy(), &["init", "-q", "-b", "main"]);
}

// `testkit::repo`, held in memory.
pub fn repo(tag: &str) -> (TempDir, PathBuf) {
    let dir = fixtures::scratch(tag);
    let root = dir.join("repo");
    init(&root);
    super::begun(&root);
    (dir, root)
}

// `fixtures::repo`, held in memory: one file committed, which `origin/main` holds too.
pub fn bare(tag: &str) -> TempDir {
    let dir = fixtures::scratch(tag);
    init(&dir);
    fixtures::commit(&dir, "l7r/diagram/m.py", "x = 1\n");
    fixtures::git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    dir
}

// `git -C <dir> <args>` with its exit, for a command a test expects to stop.
pub fn asked(dir: &Path, args: &[&str]) -> Output {
    l7r_base::spawn::output(Command::new("git").arg("-C").arg(dir).args(args)).unwrap()
}
