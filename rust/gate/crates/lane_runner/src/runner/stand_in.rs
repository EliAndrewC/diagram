// What the runners' tests stand in for: the programs a start asks (`git`, the launcher's build), answered in the test's own process,
// a runner that a start's spawn brings up, and a clock that each sleep moves. A test of what a start or a runner decides then starts
// no program and waits for nothing; the real ones run in each module's `e2e` and in the tests that end a process.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::rc::Rc;

use l7r_base::spawn::{answering, Answers};
use l7r_gate_core::ci::fixtures::{commit, git, scratch};
use l7r_gate_task_tree::told::Told;

use super::{Clock, UNBUILT};

// The answers in force on this thread; dropped, those before them are again.
pub(crate) struct Answered(Option<Rc<Answers>>);

impl Drop for Answered {
    fn drop(&mut self) {
        answering(self.0.take());
    }
}

// An exit code, a stdout and a stderr.
pub(crate) type Said = (i32, String, String);

pub(crate) fn ok(out: impl Into<String>) -> Said {
    (0, out.into(), String::new())
}

// From here on this thread's programs are answered by `answer`, given the program and its words, `git`'s without its `-C <dir>`.
// None: the program is started.
pub(crate) fn answer(answer: impl Fn(&str, &[&str]) -> Option<Said> + 'static) -> Answered {
    let given = move |c: &Command, _: &str| {
        let words: Vec<_> = c.get_args().map(|a| a.to_string_lossy()).collect();
        let words: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
        let words = words.strip_prefix(&["-C"]).map_or(&words[..], |w| &w[1..]);
        let (code, out, err) = answer(&c.get_program().to_string_lossy(), words)?;
        Some(Output {
            status: std::os::unix::process::ExitStatusExt::from_raw(code << 8),
            stdout: out.into_bytes(),
            stderr: err.into_bytes(),
        })
    };
    Answered(answering(Some(Rc::new(given))))
}

// The runner that a start's spawn brings up: this process, holding `lock` with its pid in the file, until [`Up::end`]. With `comes`
// false the spawn starts nothing that takes the lock.
pub(crate) struct Up {
    lock: PathBuf,
    pub(crate) comes: bool,
    held: Option<std::fs::File>,
    // Each spawn's words, the program first, and whether it was told to build nothing.
    pub(crate) spawned: Vec<(Vec<String>, bool)>,
}

impl Up {
    pub(crate) fn new(lock: PathBuf) -> Self {
        Self {
            lock,
            comes: true,
            held: None,
            spawned: Vec::new(),
        }
    }

    pub(crate) fn spawn(&mut self, c: &Command) {
        let words = std::iter::once(c.get_program()).chain(c.get_args());
        let words = words.map(|w| w.to_string_lossy().into_owned()).collect();
        let told = |k: &str| c.get_envs().any(|(n, v)| n == k && v.is_some());
        self.spawned.push((words, UNBUILT.iter().all(|k| told(k))));
        self.held = self.comes.then(|| holding(&self.lock));
    }

    // The runner gone, its lock let go.
    pub(crate) fn end(&mut self) {
        super::release(self.held.take().unwrap());
    }
}

// `ci::fixtures::repo` described and not made (`task_tree`'s `told`): one commit on `main`, `origin/main` at it. The locks are real,
// as the runner's tests read them.
pub(crate) fn repo(tag: &str) -> Told {
    let dir = scratch(tag);
    let root = dir.path().to_owned();
    let told = l7r_gate_task_tree::told::empty(dir, &root);
    told.real_locks();
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    commit(&root, "l7r/diagram/m.py", "x = 1\n");
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    told
}

// `lock` taken by this process, its pid in the file: a live runner as every reader of the lock tells one.
pub(crate) fn holding(lock: &Path) -> std::fs::File {
    let held = l7r_base::tool::flock_within(lock, 1.0).unwrap().unwrap();
    std::fs::write(lock, std::process::id().to_string()).unwrap();
    held
}

// `run` on a clock that each sleep moves, `at` called with the seconds gone after each; a lock is tried once.
pub(crate) fn on_clock<T>(at: &dyn Fn(f64), run: impl FnOnce(&Clock) -> T) -> T {
    let gone = Cell::new(0.0);
    run(&Clock {
        now: &|| 1_000.0 + gone.get(),
        sleep: &|s| {
            gone.set(gone.get() + s);
            at(gone.get());
        },
        take_s: 0.0,
    })
}
