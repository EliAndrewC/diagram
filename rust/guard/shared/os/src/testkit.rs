// The setup that the tests of this crate and of the guard's and the gate's crates share: a test's directory, clones and the develop
// branch layout, made by git, by git in memory or from files alone, stand-ins for the gate's launcher and for any other program, and
// the command cases a reader of `make` commands is held to. Compiled for a test build alone (`testkit`).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::tempdir::{Held, TempDir};
use crate::tool::{ask, Said};

pub mod git;
pub mod knobs;
pub mod tasks;
pub use karo_git_seam::worktree;

// What a stand-in launcher answers the words it is run with.
type Says = dyn Fn(&[&str]) -> Said;
// What a stand-in program answers in a directory.
type SaysIn = dyn Fn(&Path, &[&str]) -> Said;

thread_local! {
    // The launchers this test thread stands in for, by their script's path.
    static LAUNCHERS: RefCell<BTreeMap<PathBuf, Rc<Says>>> = const { RefCell::new(BTreeMap::new()) };
    // The other programs it stands in for, by the name they are started by, each told the directory it is started in.
    static PROGRAMS: RefCell<BTreeMap<String, Rc<SaysIn>>> = const { RefCell::new(BTreeMap::new()) };
}

// Has `says` answer `bash <script> ...` where it is asked through [`crate::tool`] on this thread, with no process started: for a test of
// what a guard does with its gate launcher's answer.
pub fn launcher(script: &Path, says: impl Fn(&[&str]) -> Said + 'static) {
    LAUNCHERS.with_borrow_mut(|l| l.insert(script.to_path_buf(), Rc::new(says)));
}

// Moves the `scripts/` of `tree` into the kept build `build` and has this thread's programs started from that build, as in a project
// that holds none: for a test that such a project is served.
pub fn tools_elsewhere(tree: &Path, build: &Path) {
    std::fs::create_dir_all(build).unwrap();
    std::fs::rename(tree.join("scripts"), build.join("scripts")).unwrap();
    karo_text::env::set("KARO_GATE_STARTED", build.join("karo-gate"));
}

// The launcher `script` is run again on this thread: for a test of how it is run.
pub fn unlaunched(script: &Path) {
    LAUNCHERS.with_borrow_mut(|l| l.remove(script));
}

// What the launcher this thread stands in for answers; None for any other script, which is run.
pub(crate) fn launched(args: &[&str]) -> Option<Said> {
    let (script, words) = args.split_first()?;
    let says = LAUNCHERS.with_borrow(|l| l.get(Path::new(script)).cloned())?;
    Some(says(words))
}

// Has `says` answer the program `name` where it is asked through [`crate::tool`] on this thread, with no process started: `make`, `tmux`
// or a script of the tree's. `git` and a launcher run by `bash` have their own stand-ins ([`git`], [`launcher`]).
pub fn program(name: &str, says: impl Fn(&Path, &[&str]) -> Said + 'static) {
    PROGRAMS.with_borrow_mut(|p| p.insert(name.to_owned(), Rc::new(says)));
}

// What the program this thread stands in for answers; None for any other, which is run.
pub(crate) fn programmed(name: &str, dir: &Path, args: &[&str]) -> Option<Said> {
    let says = PROGRAMS.with_borrow(|p| p.get(name).cloned())?;
    Some(says(dir, args))
}

// A program's answer: its exit and what it printed.
#[must_use]
pub fn says(code: i32, out: &str) -> Said {
    Said {
        code,
        out: out.to_owned(),
        ..Said::default()
    }
}

// The guard-log entries that `f` writes on this thread, each `<guard> <event> <rule>`, in order of their text.
pub fn logged(f: impl FnOnce()) -> Vec<String> {
    let log = TempDir::new("logged");
    karo_text::env::set("GUARD_LOG_DIR", &*log);
    f();
    karo_text::env::unset("GUARD_LOG_DIR");
    let mut rows: Vec<String> = std::fs::read_dir(&*log)
        .unwrap()
        .map(|entry| {
            let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
            let row: serde_json::Value = serde_json::from_str(&text).unwrap();
            ["guard", "event", "rule"]
                .map(|k| row[k].as_str().unwrap().to_owned())
                .join(" ")
        })
        .collect();
    rows.sort();
    rows
}

// A fresh directory for one test, removed when the test lets it go.
pub fn dir(name: &str) -> TempDir {
    TempDir::new(&format!("guard-checks-{name}"))
}

// A clone under `dir`: `git init`, a feature pointer at `F999`.
//
// # Panics
//
// Where `git init` or a write fails: a test's setup, which stops the test that asked.
pub fn clone_at(name: &str) -> Held<PathBuf> {
    clone_by(name, |root| ask(root, "git", &["init", "-q"], ""))
}

// [`clone_at`], its repository held in memory ([`git`]).
//
// # Panics
//
// Where a write fails: a test's setup.
pub fn memory_clone_at(name: &str) -> Held<PathBuf> {
    clone_by(name, |root| {
        git::run(&root.to_string_lossy(), &["init", "-q"])
    })
}

fn clone_by(name: &str, init: impl Fn(&Path) -> Said) -> Held<PathBuf> {
    let d = dir(name);
    let root = std::fs::canonicalize(&d).unwrap();
    let said = init(&root);
    assert!(said.ok(), "{}", said.err);
    std::fs::create_dir_all(root.join(".tooling")).unwrap();
    std::fs::write(
        root.join(".tooling/feature.json"),
        r#"{"feature_directory": "specs/open/features/999-x"}"#,
    )
    .unwrap();
    std::fs::create_dir_all(root.join("specs/open/features/999-x")).unwrap();
    d.hold(root)
}

// The develop branch layout under a fresh directory, made from files alone: the checkout `<dir>/karo` holding the common directory,
// and the trees `.worktrees/coordinator` and `.worktrees/b1`. With `named`, the registry of trees holds the coordinator's entry too.
// Answers the checkout.
//
// # Panics
//
// Where a write fails: a test's setup.
pub fn new_layout(name: &str, named: bool) -> Held<PathBuf> {
    let d = dir(name);
    let checkout = std::fs::canonicalize(&d).unwrap().join("karo");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let coordinator = checkout.join(".worktrees/coordinator");
    worktree(&common, &coordinator, "coordinator");
    worktree(&common, &checkout.join(".worktrees/b1"), "b1");
    if named {
        let entry = karo_text::builder_pool::Tree {
            tree: coordinator,
            feature: String::new(),
            tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
            since: String::new(),
        };
        karo_text::builder_pool::write(&common, &[entry]).unwrap();
    }
    d.hold(checkout)
}

// Commands, each with the `make` targets it runs, in command order.
pub const T02_CASES: [(&str, &[&str]); 26] = [
    ("timeout 2400 make static", &["static"]),
    ("timeout -k 5 1800 make rust-test", &["rust-test"]),
    ("flock /tmp/x make rust-test", &["rust-test"]),
    ("flock -w 10 /tmp/x make rust-test", &["rust-test"]),
    ("(make hooks-test > log) &", &["hooks-test"]),
    ("{ make static; } &", &["static"]),
    ("VAR=x make static &", &["static"]),
    ("env X=1 make static &", &["static"]),
    ("nice -n 5 make static", &["static"]),
    ("time make static", &["static"]),
    ("if true; then make static; fi", &["static"]),
    ("sleep 1 & make static", &["static"]),
    ("cd x && make quick; make done", &["quick", "done"]),
    ("make -j 4 done", &["done"]),
    (
        "scripts/gates/karo-gate.sh rust test --crate rust/guard",
        &["rust-test"],
    ),
    ("make quick done", &["quick", "done"]),
    ("make -j done", &["done"]),
    ("make -C dir -I inc FULL=1 ./x land T=T02 2>&1", &["land"]),
    ("make static; make static", &["static", "static"]),
    ("bash -c \"cd x && make static\"", &["static"]),
    (
        "\"$(git rev-parse --show-toplevel)/scripts/gates/karo-gate.sh\" rust test",
        &["rust-test"],
    ),
    ("$(MAKE) done", &["done"]),
    ("make 9lives", &[]),
    ("echo make static", &[]),
    ("cat <<EOF\nmake static\nEOF", &[]),
    ("grep -n 'make static' Makefile", &[]),
];

// Write an executable a test will run, the file written by a child process.
//
// A thread that forks in another test copies every open descriptor until its child execs, so a
// script this process has just written can still be open for writing in that child and running
// it fails with "Text file busy". `install` holds the only descriptor that writes the file, and
// it has exited by the time this returns.
//
// # Panics
//
// Where a file or a child process fails: a test's setup.
pub fn write_executable(path: &std::path::Path, text: &str) {
    let draft = path.with_extension("draft");
    std::fs::write(&draft, text).unwrap();
    let done = std::process::Command::new("install")
        .args(["-m", "755"])
        .arg(&draft)
        .arg(path)
        .status();
    assert!(done.unwrap().success());
    std::fs::remove_file(&draft).unwrap();
}

// A real clone at `<base>/clone` and a linked worktree of it at `<base>/tree` (`git worktree add`, as a builder's pool tree is), both
// canonical. The tree's `.git` is a file, so a guard that joins its state onto `<tree>/.git` loses it.
//
// # Panics
//
// Where a file or a child process fails: a test's setup.
#[must_use]
pub fn linked_worktree(base: &std::path::Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let (clone, tree) = (base.join("clone"), base.join("tree"));
    std::fs::create_dir_all(&clone).unwrap();
    let git = |args: &[&std::ffi::OsStr]| {
        let done = std::process::Command::new("git")
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .output()
            .unwrap();
        assert!(done.status.success());
    };
    git(&["init".as_ref(), "-q".as_ref(), clone.as_os_str()]);
    git(&[
        "-C".as_ref(),
        clone.as_os_str(),
        "commit".as_ref(),
        "-q".as_ref(),
        "--allow-empty".as_ref(),
        "-m".as_ref(),
        "x".as_ref(),
    ]);
    git(&[
        "-C".as_ref(),
        clone.as_os_str(),
        "worktree".as_ref(),
        "add".as_ref(),
        "-q".as_ref(),
        "--detach".as_ref(),
        tree.as_os_str(),
    ]);
    (clone.canonicalize().unwrap(), tree.canonicalize().unwrap())
}

// [`linked_worktree`], its repository held in memory ([`git`]).
//
// # Panics
//
// Where a file fails: a test's setup.
#[must_use]
pub fn held_linked_worktree(base: &Path) -> (PathBuf, PathBuf) {
    let (clone, tree) = (base.join("clone"), base.join("tree"));
    std::fs::create_dir_all(&clone).unwrap();
    let (at, linked) = (clone.display().to_string(), tree.display().to_string());
    for words in [
        &["init", "-q"][..],
        &["commit", "-q", "--allow-empty", "-m", "x"],
        &["worktree", "add", "-q", "--detach", &linked],
    ] {
        assert!(git::run(&at, words).ok(), "{words:?}");
    }
    (clone.canonicalize().unwrap(), tree.canonicalize().unwrap())
}

// `git clone -q <from> <to>` of a repository held in memory ([`git`]), whose branch is `main`: the clone's own repository, its `origin`
// fetched and `main` on it.
//
// # Panics
//
// Where `from` is no such repository, or a file fails: a test's setup.
pub fn held_clone(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    let (at, origin) = (to.display().to_string(), from.display().to_string());
    assert!(git::run(&at, &["init", "-q", "-b", "main"]).ok());
    for words in [
        &["remote", "add", "origin", &origin][..],
        &["fetch", "-q", "origin"],
        &["reset", "-q", "--hard", "origin/main"],
    ] {
        assert!(ask(to, "git", words, "").ok(), "{words:?}");
    }
}

// The develop branch layout, its repository held in memory ([`git`]): the main checkout `<base>` holds the common directory, and its trees
// stand under `<base>/.worktrees/`, each with a `.git` file - the coordinator's, whose entry in the registry of trees is what marks the
// layout, and the lane's. Answers the main checkout, the coordinator's tree and the lane's.
//
// # Panics
//
// Where a file fails: a test's setup.
#[must_use]
pub fn layout_trees(base: &Path) -> (PathBuf, PathBuf, PathBuf) {
    use karo_text::builder_pool::{write, Tree, COORDINATOR};
    std::fs::create_dir_all(base).unwrap();
    let main = base.canonicalize().unwrap();
    let m = main.display().to_string();
    let git = |args: &[&str]| assert!(git::run(&m, args).ok(), "{args:?}");
    git(&["init", "-q"]);
    std::fs::write(main.join("a.md"), "a\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-qm", "base"]);
    let tree = |role: &str| {
        let t = main.join(karo_text::layout::WORKTREES).join(role);
        let at = t.display().to_string();
        git(&["worktree", "add", "-q", "--detach", &at]);
        t.canonicalize().unwrap()
    };
    let (coordinator, land) = (tree(COORDINATOR), tree("land"));
    let entry = Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    write(&main.join(".git"), &[entry]).unwrap();
    (main, coordinator, land)
}

// Whether work that could hang ends in time: the test `name` (its path in its crate) is run again as a child with `var` set, which does
// the work and prints its answer. Returns whether the child passed within `secs`, and what it printed. A search that never ends is
// killed at the deadline and fails its test, rather than holding the run.
//
// # Panics
//
// Where a file or a child process fails: a test's setup.
#[must_use]
pub fn passes_in_time(name: &str, var: &str, secs: u64) -> (bool, String) {
    use std::time::{Duration, Instant};
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env(var, "1")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(secs);
    let done = loop {
        let status = child.try_wait().unwrap();
        if status.is_some() || Instant::now() > deadline {
            break status;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let _ = child.kill();
    let out = child.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    (done.is_some_and(|s| s.success()), said)
}

// Every text of up to `most` of `pieces`, the empty text first: the inputs of a test that holds a scan to the pattern it stands in for,
// on each of them.
#[must_use]
pub fn texts_of(pieces: &[&str], most: usize) -> Vec<String> {
    let mut texts = vec![String::new()];
    let mut longest = vec![String::new()];
    for _ in 0..most {
        longest = longest
            .iter()
            .flat_map(|t| pieces.iter().map(move |p| format!("{t}{p}")))
            .collect();
        texts.extend(longest.iter().cloned());
    }
    texts
}

// [`texts_of`], then [`LONGER`] texts of up to six pieces more, drawn by a generator that starts the same on every run: a scan is held
// to its pattern on every short text and on a spread of long ones, at the cost of hundreds of texts where every long one is a hundred
// thousand and more.
#[must_use]
pub fn texts_by(pieces: &[&str], most: usize) -> Vec<String> {
    let mut texts = texts_of(pieces, most);
    let mut state = 0x4d59_5df4_d0f3_3173_u64;
    let mut drawn = |of: usize| {
        // Knuth's MMIX multiplier and increment; its high bits are the ones that spread
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap_or(0) % of
    };
    for _ in 0..LONGER {
        let count = most + 1 + drawn(6);
        texts.push((0..count).map(|_| pieces[drawn(pieces.len())]).collect());
    }
    texts
}

// How many longer texts [`texts_by`] draws.
// PROCESS: GUESS - at 1,000 a scan's test stands near 10 ms, and nine windows of short pieces are met in each text
const LONGER: usize = 1_000;

#[cfg(test)]
mod tests;
