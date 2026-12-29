// The repositories in memory these tests stand on (`karo_held_git`): `git` started through `karo_os::spawn`, by a fixture or by the code
// under test, is answered from values and no process runs. A test that needs git itself says so first ([`on_git`]).

use std::cell::{Cell, RefCell};
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use karo_os::tempdir::TempDir;

use super::super::super::tests::{fx, fx_uncommitted, Fx};

// Has this thread's `git` answered from the repositories it holds in memory; one it does not hold is the real git's. A `flock` is told its
// lock is free, unless the test asks the real one ([`real_locks`]).
fn answered() {
    let answers = |cmd: &Command, input: &str| {
        if cmd.get_program() != "flock" {
            let repo = || stepped(cmd).or_else(|| karo_held_git::output(cmd, input));
            return told(cmd).or_else(repo);
        }
        let free = || Output {
            status: ExitStatus::default(),
            stdout: Vec::new(),
            stderr: Vec::new(),
        };
        (!REAL_LOCKS.get()).then(free)
    };
    karo_os::spawn::answering(Some(Rc::new(answers)));
}

// What the test's own step ([`stepping`]) answers `cmd` with, its words those after `-C <dir>`; None where it leaves it to the repository.
fn stepped(cmd: &Command) -> Option<Output> {
    let step = STEP.with_borrow(Clone::clone)?;
    let mut words: Vec<String> = cmd
        .get_args()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    if words.first().is_some_and(|w| w == "-C") {
        words.drain(..2);
    }
    let (code, err) = step(&words)?;
    Some(Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: Vec::new(),
        stderr: err.into_bytes(),
    })
}

// What a program other than git prints, where the test gave its words ([`printing`]).
fn told(cmd: &Command) -> Option<Output> {
    let program = Path::new(cmd.get_program());
    let said = PRINTS.with_borrow(|p| {
        let of = p.iter().rev().find(|(name, _)| program.ends_with(name))?;
        Some(of.1.clone())
    })?;
    Some(Output {
        status: ExitStatus::default(),
        stdout: said.into_bytes(),
        stderr: Vec::new(),
    })
}

// `program`, a path's end, is not started from here on where the repositories are in memory: it prints `out` and exits 0.
pub fn printing(program: &'static str, out: &str) {
    PRINTS.with_borrow_mut(|p| p.push((program, out.to_owned())));
}

// `step` asked before the repository in memory of each git command from here on, given its words: Some is its exit and git's words on
// stderr, as a hook's refusal gives them.
pub fn stepping(step: impl Fn(&[String]) -> Option<(i32, String)> + 'static) {
    STEP.set(Some(Rc::new(step)));
}

// A step for [`stepping`]: git refuses every command whose words hold those of `of`, one after another, saying `why`.
pub fn refusing(of: &str, why: &str) -> impl Fn(&[String]) -> Option<(i32, String)> + 'static {
    let (of, why) = (format!(" {of} "), format!("{why}\n"));
    move |words| {
        let held = format!(" {} ", words.join(" ")).contains(&of);
        held.then(|| (1, why.clone()))
    }
}

// `root` made a repository in memory, its files left as they stand.
pub fn begun(root: &Path) {
    answered();
    karo_held_git::run(&root.to_string_lossy(), &["init", "-q", "-b", "main"]);
    // where git keeps a branch's lock
    std::fs::create_dir_all(root.join(".git/refs/heads")).unwrap();
}

type Step = Rc<dyn Fn(&[String]) -> Option<(i32, String)>>;

thread_local! {
    // The test's own answer to a git command, asked first ([`stepping`]).
    static STEP: RefCell<Option<Step>> = const { RefCell::new(None) };
    // The programs the test answers in place of a start, each with its words ([`printing`]).
    static PRINTS: RefCell<Vec<(&'static str, String)>> = const { RefCell::new(Vec::new()) };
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

// `karo_gate_land_base::testkit::repo`, held in memory.
pub fn repo(tag: &str) -> (TempDir, PathBuf) {
    if ON_GIT.get() {
        return karo_gate_land_base::testkit::repo(tag);
    }
    let dir = karo_gate_core::ci::fixtures::scratch(tag);
    let root = dir.join("repo");
    begun(&root);
    karo_gate_land_base::testkit::begun(&root);
    (dir, root)
}

// The landing's fixture, `fx`, its clone and its origin held in memory: its first commit made there of the files it stands on.
pub fn landing(tag: &str) -> Fx {
    if ON_GIT.get() {
        return fx(tag);
    }
    let fx = fx_uncommitted(tag);
    begun(&fx.root);
    karo_gate_land_run::testkit::over_origin(&fx.dir);
    fx
}
