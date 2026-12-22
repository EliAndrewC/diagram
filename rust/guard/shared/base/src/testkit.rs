// THE TESTS' OWN SETUP, shared by the five crates `l7r_shared` was split into and the guard (494 T40; `checks::testkit` before it): a
// test's directory, a clone and the develop branch layout made from files, and the command cases two crates' readers are held to.
// Compiled for a test build alone (`test-env`).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::tempdir::{Held, TempDir};
use crate::tool::{ask, Said};

pub mod git;

// What a stand-in launcher answers the words it is run with.
type Says = dyn Fn(&[&str]) -> Said;

thread_local! {
    // The launchers this test thread stands in for, by their script's path (491 T58).
    static LAUNCHERS: RefCell<BTreeMap<PathBuf, Rc<Says>>> = const { RefCell::new(BTreeMap::new()) };
}

// `bash <script> ...`, asked through [`crate::tool`] on this thread, answered by `says` with no process started (491 T58): a guard's
// question of its gate launcher, where the test is of what the guard does with the answer.
pub fn launcher(script: &Path, says: impl Fn(&[&str]) -> Said + 'static) {
    LAUNCHERS.with_borrow_mut(|l| l.insert(script.to_path_buf(), Rc::new(says)));
}

// What the launcher this thread stands in for answers; None for any other script, which is run.
pub(crate) fn launched(args: &[&str]) -> Option<Said> {
    let (script, words) = args.split_first()?;
    let says = LAUNCHERS.with_borrow(|l| l.get(Path::new(script)).cloned())?;
    Some(says(words))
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

// A fresh directory for one test, removed when the test lets it go.
pub fn dir(name: &str) -> TempDir {
    TempDir::new(&format!("guard-checks-{name}"))
}

// A clone under `dir`: `git init`, a feature pointer at `specs/999-x`.
//
// # Panics
//
// Where `git init` or a write fails: a test's setup, which stops the test that asked.
pub fn clone_at(name: &str) -> Held<PathBuf> {
    let d = dir(name);
    let root = std::fs::canonicalize(&d).unwrap();
    let said = ask(&root, "git", &["init", "-q"], "");
    assert!(said.ok(), "{}", said.err);
    std::fs::create_dir_all(root.join(".tooling")).unwrap();
    std::fs::write(
        root.join(".tooling/feature.json"),
        r#"{"feature_directory": "specs/999-x"}"#,
    )
    .unwrap();
    std::fs::create_dir_all(root.join("specs/999-x")).unwrap();
    d.hold(root)
}

// A worktree at `tree` of the repository whose common directory is `common`, from the files alone (no git): its `.git` file
// names `common/worktrees/<id>`, whose `commondir` is `../..`, as git writes them (463 T009: both layouts' trees).
//
// # Panics
//
// Where a write fails: a test's setup.
pub fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
}

// The develop branch layout under a fresh directory, from the files alone (463 T009): the checkout `<dir>/diagram` holding the
// common directory, and the trees `.worktrees/coordinator` and `.worktrees/b1`; with `named`, the registry's coordinator entry
// written (step 8's switch). Answers the checkout.
//
// # Panics
//
// Where a write fails: a test's setup.
pub fn new_layout(name: &str, named: bool) -> Held<PathBuf> {
    let d = dir(name);
    let checkout = std::fs::canonicalize(&d).unwrap().join("diagram");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let coordinator = checkout.join(".worktrees/coordinator");
    worktree(&common, &coordinator, "coordinator");
    worktree(&common, &checkout.join(".worktrees/b1"), "b1");
    if named {
        let entry = crate::builder_pool::Tree {
            tree: coordinator,
            feature: String::new(),
            tasks: vec![crate::builder_pool::COORDINATOR.to_owned()],
            since: String::new(),
        };
        crate::builder_pool::write(&common, &[entry]).unwrap();
    }
    d.hold(checkout)
}

// Feature 451 T02's cases (plan, T02 Approach; research R1): the command, and the targets it runs in command order.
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
        "scripts/gates/l7r-gate.sh rust test --crate rust/guard",
        &["rust-test"],
    ),
    ("make quick done", &["quick", "done"]),
    ("make -j done", &["done"]),
    ("make -C dir -I inc FULL=1 ./x land T=T02 2>&1", &["land"]),
    ("make static; make static", &["static", "static"]),
    ("bash -c \"cd x && make static\"", &["static"]),
    (
        "\"$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh\" rust test",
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
// canonical (451 T441): the tree's `.git` is a FILE, so a guard that joins its state onto `<tree>/.git` loses it.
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

// THE DEVELOP BRANCH LAYOUT (463 T018), made by git: the main checkout `<base>` holds the common directory, and its trees stand under
// `<base>/.worktrees/` - the coordinator's (the registry's reserved entry, which makes the shape `Layout`) and the lane's - each a
// `.git` FILE. The main checkout, the coordinator's tree and the lane's.
//
// # Panics
//
// Where a file or a child process fails: a test's setup.
#[must_use]
pub fn layout_trees(base: &Path) -> (PathBuf, PathBuf, PathBuf) {
    use crate::builder_pool::{write, Tree, COORDINATOR};
    std::fs::create_dir_all(base).unwrap();
    let main = base.canonicalize().unwrap();
    let m = main.display().to_string();
    let git = |args: &[&str]| assert!(ask(Path::new("/"), "git", args, "").ok(), "{args:?}");
    git(&["init", "-q", &m]);
    std::fs::write(main.join("a.md"), "a\n").unwrap();
    git(&["-C", &m, "add", "-A"]);
    git(&[
        "-C",
        &m,
        "-c",
        "user.email=t@t",
        "-c",
        "user.name=t",
        "commit",
        "-qm",
        "base",
    ]);
    let tree = |role: &str| {
        let t = main.join(crate::layout::WORKTREES).join(role);
        git(&[
            "-C",
            &m,
            "worktree",
            "add",
            "-q",
            "--detach",
            &t.display().to_string(),
        ]);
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

// A hang pin's deadline (451 T103's form, T113): the test `name` (its path in this crate) run again as a child with `var` set, which
// does the work and prints its answer; whether it passed within `secs`, and what it printed. A search that never ends is killed at
// the deadline and fails its test, rather than holding the run.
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

// Every text of up to `most` of `pieces`, the empty text first: a differential test's inputs, a scan held to the pattern it replaced
// on each (451 T103's form, T113).
//
// # Panics
//
// Where a file or a child process fails: a test's setup.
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

#[cfg(test)]
mod tests;
