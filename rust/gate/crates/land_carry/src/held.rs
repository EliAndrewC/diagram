// A repository in memory for this crate's tests (`l7r_held_git`): `git` started through `l7r_base::spawn`, by a fixture or by the code
// under test, is answered from values and no process runs. So are the two other programs `make builder-done` and `make task-add` start
// there: `flock` and `make -n quick`.

use std::path::PathBuf;
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use l7r_base::tempdir::TempDir;

// A Makefile whose `quick` has no check to run, for a tree a test files a task in. Its one line is of the kind the filing sets aside, so
// no check is started.
pub const QUICK: &str = "quick:\n\t@printf 'quick\\n'\n";

// Has this thread's `git` answered from the repositories it holds in memory; one it does not hold is the real git's. A lock is free,
// since each test runs its commands one after another and none describes another holder. `make -n quick` lists the line of [`QUICK`] where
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

// A program that printed `out` and exited 0.
fn said(out: &str) -> Output {
    Output {
        status: ExitStatus::default(),
        stdout: out.into(),
        stderr: Vec::new(),
    }
}

// `l7r_gate_land_base::testkit::repo`, held in memory.
pub fn repo(tag: &str) -> (TempDir, PathBuf) {
    answered();
    let dir = l7r_gate_core::ci::fixtures::scratch(tag);
    let root = dir.join("repo");
    l7r_held_git::run(&root.to_string_lossy(), &["init", "-q", "-b", "main"]);
    crate::tests::begun(&root);
    (dir, root)
}

// `l7r_gate_core::ci::fixtures::repo`, held in memory: one file committed, which `origin/main` holds too.
pub fn begun(tag: &str) -> TempDir {
    answered();
    let dir = l7r_gate_core::ci::fixtures::scratch(tag);
    l7r_held_git::run(&dir.path().to_string_lossy(), &["init", "-q", "-b", "main"]);
    l7r_gate_core::ci::fixtures::commit(&dir, "l7r/diagram/m.py", "x = 1\n");
    let main = ["update-ref", "refs/remotes/origin/main", "HEAD"];
    l7r_gate_core::ci::fixtures::git(&dir, &main);
    dir
}

// `git -C <dir> <args>` with its exit, for a command a test expects to stop.
pub fn asked(dir: &std::path::Path, args: &[&str]) -> Output {
    l7r_base::spawn::output(Command::new("git").arg("-C").arg(dir).args(args)).unwrap()
}
