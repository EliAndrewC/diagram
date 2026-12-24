// A repository in memory for this crate's tests (`l7r_held_git`): `git` started through `l7r_base::spawn`, by a fixture or by the code
// under test, is answered from values and no process runs.

use std::path::PathBuf;
use std::process::{Command, Output};
use std::rc::Rc;

use l7r_base::tempdir::TempDir;

// Has this thread's `git` answered from the repositories it holds in memory; one it does not hold is the real git's.
fn answered() {
    let answers = |cmd: &Command, input: &str| l7r_held_git::output(cmd, input);
    l7r_base::spawn::answering(Some(Rc::new(answers)));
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
