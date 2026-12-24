// The landing crates' repositories in memory (`l7r_held_git`): `git` started through `l7r_base::spawn`, by a fixture or by the code under
// test, is answered from values and no process runs. So are the two other programs `make builder-done` and `make task-add` start there:
// `flock` and `make -n quick`. Each stands in place of the fixture of its name that asks the real git.

use std::cell::Cell;
use std::ffi::OsStr;
use std::os::unix::process::ExitStatusExt as _;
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
pub fn answered() {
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

// `flock` answered as a lock another holds, for the next `asks` times it is asked for one, and as a free one after. Letting a lock go is
// always answered.
pub fn lock_held(asks: usize) {
    let left = Cell::new(asks);
    let answers = move |cmd: &Command, input: &str| {
        if cmd.get_program() != "flock" {
            return l7r_held_git::output(cmd, input);
        }
        let asked = cmd.get_args().next() != Some(OsStr::new("--unlock"));
        let held = asked && left.get() > 0;
        left.set(left.get() - usize::from(held));
        Some(Output {
            status: ExitStatus::from_raw(i32::from(held) << 8),
            ..said("")
        })
    };
    l7r_base::spawn::answering(Some(Rc::new(answers)));
}

// A writer beside the one under test: before each of the next `swaps` swaps of the ref `name`, it moves the ref to whichever of `to` the
// ref does not stand at, so that the swap is lost. [`answered`] ends it.
pub fn rival(name: &str, to: [&str; 2], swaps: usize) {
    let (name, to) = (name.to_owned(), to.map(str::to_owned));
    let left = Cell::new(swaps);
    let answers = move |cmd: &Command, input: &str| {
        let words: Vec<_> = cmd.get_args().map(OsStr::to_string_lossy).collect();
        let swap = words
            .windows(2)
            .any(|w| w[0] == "update-ref" && w[1] == name);
        if swap && left.get() > 0 {
            left.set(left.get() - 1);
            let root = &words[1];
            let stands = l7r_held_git::run(root, &["rev-parse", &name]).out;
            let next = &to[usize::from(stands == to[0])];
            assert!(l7r_held_git::run(root, &["update-ref", &name, next]).ok());
        }
        l7r_held_git::output(cmd, input)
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

// [`repo`] with an `origin` beside it, a bare repository in memory that holds its `main`: the clone and the origin.
pub fn with_origin(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root) = repo(tag);
    let origin = dir.join("origin.git");
    let at = origin.to_string_lossy();
    fixtures::git(&root, &["init", "-q", "--bare", &at]);
    fixtures::git(&root, &["push", "-q", &at, "main:refs/heads/main"]);
    fixtures::git(&root, &["remote", "add", "origin", &at]);
    (dir, root, origin)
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
