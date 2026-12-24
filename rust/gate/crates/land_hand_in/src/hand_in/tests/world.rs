// The repositories in memory these tests stand on (`l7r_held_git`): `git` started through `l7r_base::spawn`, by a fixture or by the code
// under test, is answered from values and no process runs. A test that needs git itself says so first ([`on_git`]).

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::git;

use super::super::super::tests::{fx, Fx};

// Has this thread's `git` answered from the repositories it holds in memory; one it does not hold is the real git's. A `flock` is told its
// lock is free, unless the test asks the real one ([`real_locks`]).
fn answered() {
    let answers = |cmd: &Command, input: &str| {
        if cmd.get_program() != "flock" {
            return l7r_held_git::output(cmd, input);
        }
        let free = || Output {
            status: ExitStatus::default(),
            stdout: Vec::new(),
            stderr: Vec::new(),
        };
        (!REAL_LOCKS.get()).then(free)
    };
    l7r_base::spawn::answering(Some(Rc::new(answers)));
}

// `root` made a repository in memory, its files left as they stand.
fn begun(root: &Path) {
    answered();
    l7r_held_git::run(&root.to_string_lossy(), &["init", "-q", "-b", "main"]);
    // where git keeps a branch's lock
    std::fs::create_dir_all(root.join(".git/refs/heads")).unwrap();
}

thread_local! {
    // Whether this test's fixtures stand on git itself ([`on_git`]).
    // PROCESS: NONE - a test's own switch, no process decision lies behind it.
    static ON_GIT: Cell<bool> = const { Cell::new(false) };
    // Whether this test's locks are `flock`'s own ([`real_locks`]).
    // PROCESS: NONE - a test's own switch, no process decision lies behind it.
    static REAL_LOCKS: Cell<bool> = const { Cell::new(false) };
}

// This test's locks are taken by `flock` itself from here on: one of them is held.
pub fn real_locks() {
    REAL_LOCKS.set(true);
}

// This test's fixtures made from here on are real repositories: it needs what the one in memory has not.
pub fn on_git() {
    ON_GIT.set(true);
}

// `l7r_gate_land_base::testkit::repo`, held in memory.
pub fn repo(tag: &str) -> (TempDir, PathBuf) {
    if ON_GIT.get() {
        return l7r_gate_land_base::testkit::repo(tag);
    }
    let dir = l7r_gate_core::ci::fixtures::scratch(tag);
    let root = dir.join("repo");
    begun(&root);
    l7r_gate_land_base::testkit::begun(&root);
    (dir, root)
}

// The landing's fixture, `fx`, its clone and its origin held in memory: the first commit made again from the files it stands on.
pub fn landing(tag: &str) -> Fx {
    let fx = fx(tag);
    if ON_GIT.get() {
        return fx;
    }
    begun(&fx.root);
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "start"]);
    let origin = fx.dir.join("origin.git");
    let origin = origin.to_string_lossy();
    git(&fx.root, &["clone", "-q", "--bare", ".", &origin]);
    git(&fx.root, &["remote", "add", "origin", &origin]);
    git(&fx.root, &["fetch", "-q", "origin"]);
    fx
}
