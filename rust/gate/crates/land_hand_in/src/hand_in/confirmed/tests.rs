// What a hand-in confirms of the builder's checks before it does anything, each green as the script make builder-checks runs writes it.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::write_executable;
use karo_os::tempdir::TempDir;

use super::super::super::tests::has;
use super::super::tests::printing;
use super::super::tests::staged::{second, two};
use super::super::tests::{handed, landed, nothing_done};
use super::super::{kept_work, none as clear, Named};
use super::{git_dir, named, shown, GREENS, KEEPER, WRITER};

mod e2e;
mod whole;

// The line `builder-green.sh` keeps of a green over what `tree` holds, naming `crates`: `make builder-checks`' own, `make crate-checks`'
// where the first is `--tests`. `e2e` tests that the live script writes the same tree and the same words.
pub fn green(tree: &Path, crates: &[&str]) {
    let held = kept_work::snapshot(tree).unwrap();
    let at = git_dir(tree).unwrap().join(GREENS);
    let before = std::fs::read_to_string(&at).unwrap_or_default();
    std::fs::write(at, format!("{before}{held} {}\n", crates.join(" "))).unwrap();
}

// Why the work in `tree` may not be handed in, "" where a green stands for all of it.
fn why(tree: &Path) -> String {
    super::refused(tree, None).unwrap().unwrap_or_default()
}

// Two trees at `staging`'s tip, which holds the script and two crates.
fn world(tag: &str) -> (TempDir, PathBuf, PathBuf, PathBuf) {
    let (dir, root, t01, t02) = two(tag);
    // the script the trees hold knows no green but the lines read here
    printing(WRITER, "");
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
    let (_dir, _root, t01, _t02) = world("confirmed-none");
    put(&t01, "docs/a.md", "a\n");
    let none = "(none stands in this tree)";
    has(&why(&t01), none);
    let gone = "0123456789012345678901234567890123456789 one\n";
    let at = git(&t01, &["rev-parse", "--absolute-git-dir"]);
    std::fs::write(Path::new(&at).join("builder-green"), gone).unwrap();
    has(&why(&t01), none);
    put(&t01, "rust/one/src/lib.rs", "fn one() {}\n");
    let crates = "CRATE=\"rust/one\"";
    has(&why(&t01), crates);
}

// Catches work with no green handed in from a project that holds none of the tools' scripts, as one older than them would be let in.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_project_with_no_scripts_is_asked_for_its_green_by_the_running_build() {
    let (_dir, root, t01, _t02) = world("confirmed-project");
    std::fs::remove_dir_all(t01.join("scripts")).unwrap();
    assert_eq!(why(&t01), "", "no build said to serve it");
    let build = TempDir::new("confirmed-build");
    std::fs::create_dir_all(build.path().join("scripts/gates")).unwrap();
    write_executable(&build.path().join(WRITER), "#!/bin/sh\n");
    karo_text::env::set("KARO_GATE_STARTED", build.path().join("karo-gate"));
    assert_eq!(why(&t01), "", "a tree of the tools' own");
    karo_text::env::set("KARO_PROJECT_TREE", &root);
    has(&why(&t01), "(none stands in this tree)");
    green(&t01, &[]);
    assert_eq!(why(&t01), "");
}

#[test]
fn a_crate_and_the_paths_shown_are_named_one_way() {
    assert_eq!(named("rust"), "rust");
    let paths: Vec<String> = (0..7).map(|n| format!("p{n}")).collect();
    assert_eq!(shown(&paths), "p0, p1, p2, p3, p4 (+2 more)");
}
