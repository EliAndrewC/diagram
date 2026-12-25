// What a hand-in confirms of the builder's checks before it does anything, each green written by the script make builder-checks runs.

use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::write_executable;

use super::super::super::tests::has;
use super::super::tests::staged::{second, two};
use super::super::tests::{handed, landed, nothing_done};
use super::super::{none as clear, Named};
use super::{named, shown, WRITER};

mod e2e;

// The live script, since it is the code tested, over fixture trees.
fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .join(WRITER)
}

fn run(tree: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(script())
        .args(args)
        .current_dir(tree)
        .output()
        .unwrap();
    let said = [out.stdout, out.stderr].concat();
    (
        out.status.success(),
        String::from_utf8(said).unwrap().trim().to_owned(),
    )
}

// `make builder-checks`' record of a green naming `crates`, `make crate-checks`' where the first is `--tests`.
pub fn green(tree: &Path, crates: &[&str]) {
    let (_, held) = run(tree, &["tree"]);
    let (ok, said) = run(tree, &[&["record", held.as_str()][..], crates].concat());
    assert!(ok, "{said}");
}

// Two trees at `staging`'s tip, which holds the script and two crates.
fn world(tag: &str) -> (TempDir, PathBuf, PathBuf, PathBuf) {
    let (dir, root, t01, t02) = two(tag);
    for krate in ["one", "two"] {
        let manifest = format!("[package]\nname = \"{krate}\"\n");
        put(&root, &format!("rust/{krate}/Cargo.toml"), &manifest);
        put(
            &root,
            &format!("rust/{krate}/src/lib.rs"),
            "fn first() {}\n",
        );
    }
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    write_executable(&root.join(WRITER), "#!/bin/sh\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the crates"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    for tree in [&t01, &t02] {
        git(tree, &["checkout", "-q", "--detach", "refs/heads/staging"]);
    }
    (dir, root, t01, t02)
}

// Work of documents alone in a tree that never ran the checks, and one whose last green git has dropped.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_tree_with_no_green_says_so() {
    let (_dir, root, t01, _t02) = world("confirmed-none");
    put(&t01, "docs/a.md", "a\n");
    let none = "(none stands in this tree)";
    nothing_done(&root, &handed(&t01, "staged", &clear), 2, none);
    let gone = "0123456789012345678901234567890123456789 one\n";
    let at = git(&t01, &["rev-parse", "--absolute-git-dir"]);
    std::fs::write(Path::new(&at).join("builder-green"), gone).unwrap();
    nothing_done(&root, &handed(&t01, "staged", &clear), 2, none);
    put(&t01, "rust/one/src/lib.rs", "fn one() {}\n");
    let crates = "CRATE=\"rust/one\"";
    nothing_done(&root, &handed(&t01, "staged", &clear), 2, crates);
}

#[test]
fn a_crate_and_the_paths_shown_are_named_one_way() {
    assert_eq!(named("rust"), "rust");
    let paths: Vec<String> = (0..7).map(|n| format!("p{n}")).collect();
    assert_eq!(shown(&paths), "p0, p1, p2, p3, p4 (+2 more)");
}
