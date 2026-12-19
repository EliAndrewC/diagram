// THE TESTS' OWN SETUP, shared by the five crates `l7r_shared` was split into and the guard (494 T40; `checks::testkit` before it): a
// test's directory, a clone and the develop branch layout made from files, and the command cases two crates' readers are held to.
// Compiled for a test build alone (`test-env`).

use std::path::{Path, PathBuf};

use crate::tempdir::{Held, TempDir};
use crate::tool::ask;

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
    std::fs::create_dir_all(root.join(".specify")).unwrap();
    std::fs::write(
        root.join(".specify/feature.json"),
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
