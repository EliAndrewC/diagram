// The programs and the repository a test stands on, answered in the test's own process: a fake `cargo` and the test binaries it names are
// functions (`run.rs`'s `run_seen` asks [`answer`] first in a test build), and `git` is asked of a repository in memory
// (`l7r_held_git`). A run of the checks starts a dozen or two of them, and on a loaded host those starts were nearly all of a test's time.
// The `e2e` modules hold both to the real thing.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Command, Output};
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::super::run::Ran;
use super::{scratch, world_at, Held, TempDir, World};

// One start of a fake program: what a script would read as `$0`'s directory, `$*`, its working directory and its environment.
pub(super) struct Call<'a> {
    pub(super) beside: &'a Path,
    pub(super) words: &'a [String],
    pub(super) dir: &'a Path,
    env: &'a BTreeMap<String, String>,
}

impl Call<'_> {
    // Its first two words, which tell a cargo call.
    pub(super) fn opens(&self, with: &str) -> bool {
        self.words.join(" ").starts_with(with)
    }

    pub(super) fn var(&self, name: &str) -> &str {
        self.env.get(name).map_or("", String::as_str)
    }

    // Whether the file `name` lies beside the program: how a test tells a fake to change its answer.
    pub(super) fn told(&self, name: &str) -> bool {
        self.beside.join(name).exists()
    }

    // The crate its last word, a manifest, is of.
    pub(super) fn krate(&self) -> String {
        let manifest = Path::new(self.words.last().unwrap());
        let dir = manifest.parent().and_then(Path::file_name);
        dir.unwrap_or_default().to_string_lossy().into_owned()
    }
}

type Fake = dyn Fn(&Call) -> Ran + Send + Sync;

// The fake programs by their paths. The process's and not a thread's, since the checks run a crate's binaries on threads of their own; each
// path is in its test's own scratch directory, so no test meets another's.
// PROCESS: NONE - a test's seam, no process decision lies behind it.
static FAKES: Mutex<BTreeMap<String, Arc<Fake>>> = Mutex::new(BTreeMap::new());

fn fakes() -> MutexGuard<'static, BTreeMap<String, Arc<Fake>>> {
    FAKES.lock().unwrap_or_else(PoisonError::into_inner)
}

// What the fake at `program` answers; none where no test gave one, or where a script was since written over it, and the program is
// started.
pub(in crate::rustc) fn answer(
    dir: Option<&Path>,
    program: &str,
    words: &[String],
    env: &BTreeMap<String, String>,
) -> Option<Ran> {
    let fake = fakes().get(program).cloned()?;
    if std::fs::read(program).is_ok_and(|b| b.starts_with(b"#!")) {
        return None;
    }
    Some(fake(&Call {
        beside: Path::new(program).parent().unwrap(),
        words,
        dir: dir.unwrap_or(Path::new(".")),
        env,
    }))
}

// An exit and what was printed.
pub(super) fn says(code: i32, out: &str) -> Ran {
    Ran {
        code,
        stdout: out.to_owned(),
        stderr: String::new(),
    }
}

// The commonest fake: it passes and says nothing.
pub(super) fn passes(_: &Call) -> Ran {
    says(0, "")
}

// An exit and its error.
pub(super) fn errs(code: i32, err: &str) -> Ran {
    Ran {
        code,
        stdout: String::new(),
        stderr: err.to_owned(),
    }
}

// Has `fake` answer for the program `at`, which need not exist.
pub(super) fn give(at: &Path, fake: impl Fn(&Call) -> Ran + Send + Sync + 'static) {
    fakes().insert(at.display().to_string(), Arc::new(fake));
}

// `line` on the end of the file `log` beside a program, in one write, since a crate's binaries run beside another's.
pub(super) fn noted(beside: &Path, log: &str, line: &str) {
    let to = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(beside.join(log));
    to.unwrap()
        .write_all(format!("{line}\n").as_bytes())
        .unwrap();
}

// A world of `root` whose cargo is `fake`, its words noted in `calls` as `world_with`'s script notes them.
pub(super) fn world_of(
    root: &Path,
    fake: impl Fn(&Call) -> Ran + Send + Sync + 'static,
) -> Held<World> {
    let target = scratch("rustc-target");
    let cargo = target.join("cargo");
    give(&cargo, move |c| {
        noted(c.beside, "calls", &c.words.join(" "));
        fake(c)
    });
    let world = world_at(root, &target, cargo.display().to_string());
    target.hold(world)
}

// A test binary at `at` that notes its run as `exe <name> <words>` and answers `fake`; `tag` makes another binary. The file holds the tag alone,
// for the keys that read a binary's bytes.
pub(super) fn binary(at: &Path, tag: &str, fake: impl Fn(&Call) -> Ran + Send + Sync + 'static) {
    std::fs::write(at, format!("# {tag}\n")).unwrap();
    let name = at.file_name().unwrap().to_string_lossy().into_owned();
    give(at, move |c| {
        noted(
            c.beside,
            "calls",
            &format!("exe {name} {}", c.words.join(" ")),
        );
        fake(c)
    });
}

// The line of cargo's JSON that names the test binary `exe` beside it, of a target of `kind`.
pub(super) fn names(c: &Call, exe: &str, kind: &str) -> String {
    format!(
        "{{\"executable\":\"{}\",\"target\":{{\"kind\":[\"{kind}\"],\"name\":\"x\"}}}}\n",
        c.beside.join(exe).display()
    )
}

// A program's end with nothing printed.
fn silent(code: i32) -> Output {
    Output {
        // a wait's status holds the exit in its second byte
        status: std::process::ExitStatus::from_raw(code << 8),
        stdout: Vec::new(),
        stderr: Vec::new(),
    }
}

// This thread's `git` answering as it does outside any repository, and a lock's `flock` free, till this is dropped: tests may run in turn on one thread, and the
// next may ask the real one.
pub(super) struct Outside;

impl Drop for Outside {
    fn drop(&mut self) {
        l7r_base::spawn::answering(None);
    }
}

pub(super) fn outside() -> Outside {
    let answers =
        |cmd: &Command, _: &str| Some(silent(if cmd.get_program() == "git" { 128 } else { 0 }));
    l7r_base::spawn::answering(Some(Rc::new(answers)));
    Outside
}

// `git`, asked through `l7r_base::spawn` on this thread, answered of the repositories it holds in memory; of any other, the real one
// is asked. A lock's `flock` is free while `root`, the last held, stands: a test of the run lock itself stands in `runlock.rs`, which gives no repository.
fn answered(root: &Path) {
    let root = root.to_path_buf();
    let answers = move |cmd: &Command, input: &str| -> Option<Output> {
        if cmd.get_program() == "flock" && root.exists() {
            return Some(silent(0));
        }
        l7r_held_git::output(cmd, input)
    };
    l7r_base::spawn::answering(Some(Rc::new(answers)));
}

// `root` made a repository in memory, with no commit yet.
pub(super) fn held(root: &Path) {
    answered(root);
    l7r_held_git::run(&root.to_string_lossy(), &["init", "-q"]);
}

// `git <words>` in `root` as the test's own committer, in memory where `root` is held so: its output.
pub(super) fn git(root: &Path, words: &[&str]) -> String {
    let mut git = Command::new("git");
    git.arg("-C").arg(root);
    git.args(["-c", "user.name=t", "-c", "user.email=t@t"]);
    git.args(["-c", "core.hooksPath=/dev/null"]).args(words);
    let done = l7r_base::spawn::output(&mut git).unwrap();
    assert!(done.status.success(), "git {words:?}: {done:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

// Every file of `root` committed.
pub(super) fn commit(root: &Path, message: &str) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", message]);
}

// `two_crates` in a repository in memory.
pub(super) fn crates_held() -> (TempDir, std::path::PathBuf, std::path::PathBuf) {
    let (root, a, b) = super::two_crates();
    held(&root);
    (root, a, b)
}
