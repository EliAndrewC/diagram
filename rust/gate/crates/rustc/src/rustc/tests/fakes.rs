// The programs and the repository a test stands on, answered in the test's own process: a fake `cargo` and the test binaries it names are
// functions (`run.rs`'s `run_seen` asks [`answer`] first in a test build), and `git` is asked of a repository in memory
// (`karo_held_git`). A run of the checks starts a dozen or two of them, and on a loaded host those starts were nearly all of a test's time.
// The `e2e` modules hold both to the real thing.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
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
    pub(super) input: &'a str,
    env: &'a BTreeMap<String, String>,
}

impl Call<'_> {
    // Its words as a script's `$*`.
    pub(super) fn line(&self) -> String {
        self.words.join(" ")
    }

    // Its first two words, which tell a cargo call.
    pub(super) fn opens(&self, with: &str) -> bool {
        self.line().starts_with(with)
    }

    // Whether it opens with `with` and holds each of `parts`: a script's `case "$*" in <with>*<part>*)`.
    pub(super) fn is(&self, with: &str, parts: &[&str]) -> bool {
        let line = self.line();
        line.starts_with(with) && parts.iter().all(|p| line.contains(p))
    }

    // The word after `flag`.
    pub(super) fn after(&self, flag: &str) -> Option<&Path> {
        let at = self.words.iter().position(|w| w == flag);
        at.map(|i| Path::new(&self.words[i + 1]))
    }

    // Where it runs, as `pwd` says it.
    pub(super) fn cwd(&self) -> String {
        std::fs::canonicalize(self.dir)
            .unwrap()
            .display()
            .to_string()
    }

    // The text of the file `name` beside the program, empty where there is none.
    pub(super) fn text(&self, name: &str) -> String {
        std::fs::read_to_string(self.beside.join(name)).unwrap_or_default()
    }

    pub(super) fn var(&self, name: &str) -> &str {
        self.env.get(name).map_or("", String::as_str)
    }

    // Whether the file `name` lies beside the program: how a test tells a fake to change its answer.
    pub(super) fn told(&self, name: &str) -> bool {
        self.beside.join(name).exists()
    }

    // How many of the calls noted beside it, this one among them, open with `with`.
    pub(super) fn nth(&self, with: &str) -> usize {
        let calls = self.text("calls");
        calls.lines().filter(|l| l.starts_with(with)).count()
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
    input: &str,
) -> Option<Ran> {
    // a program started on a few cores is asked as itself
    let (program, words) = match words {
        [_, _, exe, words @ ..] if program == "taskset" => (exe.as_str(), words),
        _ => (program, words),
    };
    let fake = fakes().get(program).cloned()?;
    if std::fs::read(program).is_ok_and(|b| b.starts_with(b"#!")) {
        return None;
    }
    Some(fake(&Call {
        beside: Path::new(program).parent().unwrap(),
        words,
        dir: dir.unwrap_or(Path::new(".")),
        input,
        env,
    }))
}

// The `TMPDIR`s of the runs that started a real program, which alone can leave a process behind (`left.rs`).
// PROCESS: NONE - a test's seam, no process decision lies behind it.
static STARTED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

// Notes a real program started with `env`.
pub(in crate::rustc) fn started(env: &BTreeMap<String, String>) {
    let mut all = STARTED.lock().unwrap_or_else(PoisonError::into_inner);
    all.extend(env.get("TMPDIR").cloned());
}

// Whether a real program was started with the `TMPDIR` `tmp`.
pub(in crate::rustc) fn started_in(tmp: &Path) -> bool {
    let all = STARTED.lock().unwrap_or_else(PoisonError::into_inner);
    all.contains(&tmp.display().to_string())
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

// A cargo for the coverage run. Its build writes a test binary, whose bytes end in the file `version` beside the cargo, and names it in the
// build's JSON; the binary notes each run in `runs`, and where and how it ran in `ran-in`, and fails with the words of `failtest` while that
// lies there; a green one's stderr is the file `slow`, where there is one. Its report notes what the build directory holds in `report-saw` and writes the `lcov` the test put beside it.
pub(super) fn lcov_cargo(c: &Call) -> Ran {
    if c.opens("llvm-cov show-env") {
        return says(0, "export FOO='bar'\nnot an assignment\n");
    }
    let deps = Path::new(c.var("CARGO_TARGET_DIR")).join("debug/deps");
    if c.opens("llvm-cov report") {
        let held = std::fs::read_dir(&deps).into_iter().flatten().flatten();
        let mut names: Vec<String> = held
            .map(|e| e.file_name().to_string_lossy().into_owned() + "\n")
            .collect();
        names.sort();
        std::fs::write(c.beside.join("report-saw"), names.concat()).unwrap();
        if let Some(out) = c.after("--output-path") {
            std::fs::write(out, c.text("lcov")).unwrap();
        }
    }
    if !c.opens("test --no-run") {
        return says(0, "");
    }
    let exe = deps.join("karo_x-keep");
    std::fs::create_dir_all(&deps).unwrap();
    std::fs::write(&exe, format!("# a test binary\n{}", c.text("version"))).unwrap();
    let cargo = c.beside.to_path_buf();
    give(&exe, move |b| {
        let of = b.var("CARGO_MANIFEST_DIR");
        noted(&cargo, "runs", of);
        let how = format!("{of} {} {}", b.var("LLVM_PROFILE_FILE"), b.line());
        std::fs::write(cargo.join("ran-in"), format!("{}\n{how}\n", b.cwd())).unwrap();
        match std::fs::read_to_string(cargo.join("failtest")) {
            Ok(words) => says(1, &(words + "boom\n")),
            Err(_) => errs(
                0,
                &std::fs::read_to_string(cargo.join("slow")).unwrap_or_default(),
            ),
        }
    });
    let of = c.after("--manifest-path").unwrap_or(Path::new(""));
    says(
        0,
        &format!(
            "{{\"reason\":\"compiler-artifact\",\"package_id\":\"x\",\"fresh\":false,\"executable\":\"{}\",\"manifest_path\":\"{}\"}}\nnot json\n{{\"reason\":\"x\"}}\n",
            exe.display(),
            of.display()
        ),
    )
}

// `rustfmt` in the world's toolchain directory: it notes where it ran and its words in `rustfmt-calls`, squeezes runs of spaces from its
// input, and fails on an input holding `BROKEN`, as rustfmt fails on a file that does not parse.
pub(super) fn rustfmt(world: &World) {
    let at = world.path_dir.join("rustfmt");
    std::fs::write(&at, "# rustfmt\n").unwrap();
    give(&at, |c| {
        noted(
            c.beside,
            "rustfmt-calls",
            &format!("{} {}", c.cwd(), c.line()),
        );
        if c.input.contains("BROKEN") {
            return errs(1, "error: this file contains an unclosed delimiter\n");
        }
        let mut out = String::new();
        for x in c.input.trim_end_matches('\n').chars() {
            if x != ' ' || !out.ends_with(' ') {
                out.push(x);
            }
        }
        says(0, &(out + "\n"))
    });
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
        karo_os::spawn::answering(None);
    }
}

pub(super) fn outside() -> Outside {
    let answers =
        |cmd: &Command, _: &str| Some(silent(if cmd.get_program() == "git" { 128 } else { 0 }));
    karo_os::spawn::answering(Some(Rc::new(answers)));
    Outside
}

// This thread's `git` answering under `root` as outside any repository, while `root` stands and holds none; elsewhere, and to make one
// there (`init`), the real one is asked.
pub(super) fn bare(root: &Path) {
    let root = root.to_path_buf();
    let answers = move |cmd: &Command, _: &str| {
        let words: Vec<_> = cmd.get_args().take(2).collect();
        let under = words.len() == 2 && words[0] == "-C" && Path::new(words[1]).starts_with(&root);
        let init = cmd.get_args().any(|word| word == "init");
        let none = under && !init && root.exists() && !root.join(".git").exists();
        (cmd.get_program() == "git" && none).then(|| silent(128))
    };
    karo_os::spawn::answering(Some(Rc::new(answers)));
}

// `git`, asked through `karo_os::spawn` on this thread, answered of the repositories it holds in memory; of any other, the real one
// is asked. A lock's `flock` is free while `root`, the last held, stands: a test of the run lock itself stands in `runlock.rs`, which gives no repository.
fn answered(root: &Path) {
    let root = root.to_path_buf();
    let answers = move |cmd: &Command, input: &str| -> Option<Output> {
        if cmd.get_program() == "flock" && root.exists() {
            return Some(silent(0));
        }
        karo_held_git::output(cmd, input)
    };
    karo_os::spawn::answering(Some(Rc::new(answers)));
}

// `root` made a repository in memory, with no commit yet.
pub(super) fn held(root: &Path) {
    answered(root);
    karo_held_git::run(&root.to_string_lossy(), &["init", "-q"]);
}

// What this thread's git is asked from here on to read of files at a commit, a run of git each: what it was given on its input. The
// answers stay those given before ([`held`]).
pub(super) fn reads() -> Rc<RefCell<Vec<String>>> {
    let reads = Rc::new(RefCell::new(Vec::new()));
    let (seen, inner) = (Rc::clone(&reads), karo_os::spawn::answering(None).unwrap());
    let answers = move |cmd: &Command, input: &str| {
        if cmd.get_args().any(|w| w == "show" || w == "cat-file") {
            seen.borrow_mut().push(input.to_owned());
        }
        inner(cmd, input)
    };
    karo_os::spawn::answering(Some(Rc::new(answers)));
    reads
}

// `git <words>` in `root` as the test's own committer, in memory where `root` is held so: its output.
pub(super) fn git(root: &Path, words: &[&str]) -> String {
    let mut git = Command::new("git");
    git.arg("-C").arg(root);
    git.args(["-c", "user.name=t", "-c", "user.email=t@t"]);
    git.args(["-c", "core.hooksPath=/dev/null"]).args(words);
    let done = karo_os::spawn::output(&mut git).unwrap();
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
