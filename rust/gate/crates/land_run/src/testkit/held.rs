// The landing's fixture with no process of its own: its clone and its origin are repositories in memory (`karo_held_git`), and the stub
// tools are answered by [`stub`], which says and logs what the script `STUB` would. A test that needs git itself takes `super::fx`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::io::Write as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use karo_gate_core::ci::fixtures::{git, scratch};

use super::{copy_tree, files, key, landing, reviewed, Fx};

// What a stub tool does before it answers, given its command: what it prints first.
type Does = dyn Fn(&Command) -> String;

thread_local! {
    // What each stub's call does, by the path its answers share (`<stub dir>/<key>`).
    // PROCESS: NONE - a test's own table, no process decision lies behind it.
    static DOES: RefCell<HashMap<PathBuf, Rc<Does>>> = RefCell::default();
}

// `super::fx`, held in memory.
#[must_use]
pub fn held(tag: &str) -> Fx {
    let dir = scratch(tag);
    copy_tree(files(), &dir);
    let root = dir.join("repo");
    // a lock is free, since a test's landings run one after another
    let answers = |cmd: &Command, input: &str| match cmd.get_program().to_str() {
        Some("flock") => Some(said(0, "")),
        _ => stub(cmd).or_else(|| karo_git_seam::output(cmd, input)),
    };
    karo_os::spawn::answering(Some(Rc::new(answers)));
    karo_git_seam::run(&root.to_string_lossy(), &["init", "-q", "-b", "main"]);
    reviewed(&root);
    over_origin(&dir);
    landing(dir)
}

// The clone at `dir`'s `repo`, a repository in memory with no commit yet: its files committed as its first, and its bare origin holding
// that commit.
pub fn over_origin(dir: &Path) {
    let root = dir.join("repo");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "start"]);
    let origin = dir.join("origin.git");
    let origin = origin.to_string_lossy();
    git(&root, &["clone", "-q", "--bare", ".", &origin]);
    git(&root, &["remote", "add", "origin", &origin]);
    git(&root, &["fetch", "-q", "origin"]);
}

// A program that ended with `code`, saying `why` on its stderr.
fn said(code: i32, why: &str) -> Output {
    Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: Vec::new(),
        stderr: why.into(),
    }
}

impl Fx {
    // Every `git <sub>` from here on fails, saying `refused`, as a commit does whose hook refuses it: the repository in memory runs no hook.
    pub fn refuses(&self, sub: &'static str) {
        let before = karo_os::spawn::answering(None).unwrap();
        let answers = move |cmd: &Command, input: &str| {
            let git = cmd.get_program() == "git" && cmd.get_args().any(|a| a == sub);
            git.then(|| said(1, "refused\n"))
                .or_else(|| before(cmd, input))
        };
        karo_os::spawn::answering(Some(Rc::new(answers)));
    }

    // The stub's call `line` does `act` before it answers, and prints what `act` gives: of a [`held`] fixture's stubs, in this process.
    pub fn does(&self, line: &str, act: impl Fn(&Command) -> String + 'static) {
        let at = self.stub.join(key(line));
        DOES.with_borrow_mut(|d| d.insert(at, Rc::new(act)));
    }

    // [`Fx::does`], printing nothing.
    pub fn acts(&self, line: &str, act: impl Fn() + 'static) {
        self.does(line, move |_| {
            act();
            String::new()
        });
    }
}

// What `cmd` is given for the variable `name`, as a shell reads one it was not given: empty.
#[must_use]
pub fn given(cmd: &Command, name: &str) -> String {
    let mut set = cmd.get_envs().filter(|(k, _)| *k == OsStr::new(name));
    let value = set.next().and_then(|(_, v)| v);
    value.unwrap_or_default().to_string_lossy().into_owned()
}

// `text` added to the stubs' log, as a script of a stub's would.
pub fn logged(log: &Path, text: &str) {
    let mut file = std::fs::File::options()
        .create(true)
        .append(true)
        .open(log)
        .unwrap();
    file.write_all(text.as_bytes()).unwrap();
}

// What the stub tool `cmd` names says, as the script `STUB` would, its call logged. None where `cmd` is no tool of a fixture's, or
// where the test gave this call a shell script (`.sh`): the script itself runs then.
fn stub(cmd: &Command) -> Option<Output> {
    let dir = PathBuf::from(given(cmd, "STUB_DIR"));
    let program = Path::new(cmd.get_program());
    // one that is not there cannot start, nor one whose directory is gone
    let starts = program.is_file() && cmd.get_current_dir()?.is_dir();
    if !starts || !program.starts_with(dir.parent()?) {
        return None;
    }
    let mut line = program.file_name()?.to_string_lossy().into_owned();
    for a in cmd.get_args() {
        line = line + " " + &a.to_string_lossy();
    }
    let at = dir.join(key(&line));
    let file = |kind: &str| PathBuf::from(format!("{}.{kind}", at.display()));
    if file("sh").exists() {
        return None;
    }
    logged(&dir.join("log"), &(line + "\n"));
    let act = DOES.with_borrow(|d| d.get(&at).cloned());
    let mut stdout = act.map_or_else(Vec::new, |act| act(cmd).into_bytes());
    stdout.extend(std::fs::read(file("out")).unwrap_or_default());
    Some(Output {
        status: ExitStatus::from_raw(code(&file("rcs"), &file("rc")) << 8),
        stdout,
        stderr: std::fs::read(file("err")).unwrap_or_default(),
    })
}

// The stub's exit: the next of `rcs`, taken off it, where there is that file; else the one `rc` holds; else 0.
fn code(rcs: &Path, rc: &Path) -> i32 {
    let first = |text: &str| {
        text.lines()
            .next()
            .unwrap_or_default()
            .trim()
            .parse()
            .unwrap_or(0)
    };
    let Ok(queued) = std::fs::read_to_string(rcs) else {
        return first(&std::fs::read_to_string(rc).unwrap_or_default());
    };
    let rest = queued.split_once('\n').map_or("", |(_, rest)| rest);
    std::fs::write(rcs, rest).unwrap();
    first(&queued)
}
