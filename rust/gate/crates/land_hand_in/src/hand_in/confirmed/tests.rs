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

// Would catch a hand-in that goes on with a crate nobody tested, or one that asks for a build where only a document moved.
#[test]
fn a_hand_in_is_refused_until_a_green_stands_for_what_it_holds() {
    super::super::tests::on_git();
    let (_dir, root, t01, _t02) = world("confirmed");
    put(&t01, "rust/one/src/lib.rs", "fn one() {}\n");
    put(&t01, "rust/two/src/lib.rs", "fn two() {}\n");
    let refused = |why: &str| {
        let said = handed(&t01, "staged", &clear);
        nothing_done(&root, &said, 2, why);
        // refused before anything was applied
        assert!(!said.stderr.contains("the work applied onto"));
    };
    refused("run `make builder-checks CRATE=\"rust/one rust/two\"` to its green");
    green(&t01, &["one"]);
    refused("run `make builder-checks CRATE=\"rust/two\"` to its green");
    // each crate's own green counts, whichever run it was of
    green(&t01, &["rust/two/"]);
    // the code moved: the greens before it are of other code
    put(&t01, "rust/one/src/lib.rs", "fn one() { more() }\n");
    refused("CRATE=\"rust/one rust/two\"");
    green(&t01, &["one", "two"]);
    // a comment and a document since: the quick checks alone
    put(&t01, "rust/one/src/lib.rs", "// why\nfn one() { more() }\n");
    put(&t01, "specs/9002-y/notes.md", "a note\n");
    refused("since the last one these moved: rust/one/src/lib.rs, specs/9002-y/notes.md), and a hand-in checks nothing itself (516 T01) - run `make builder-checks` with no CRATE=");
    green(&t01, &[]);
    // the crates' tests alone are no green of the quick checks
    put(&t01, "docs/b.md", "b\n");
    green(&t01, &["--tests", "one", "two"]);
    refused("since the last one these moved: docs/b.md)");
    green(&t01, &[]);
    // a builder's scratch is no part of what is handed in
    put(&t01, "note.out", "scratch\n");
    landed(&handed(&t01, "staged", &clear));
}

// Work of documents alone in a tree that never ran the checks, and one whose last green git has dropped.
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

// A conflict resolved by hand in code is code nobody tested: asked again until its green, and then not of the whole tree.
#[test]
fn a_resume_is_asked_for_the_code_edited_since_its_stop() {
    super::super::tests::on_git();
    let (_dir, root, t01, t02) = world("confirmed-resume");
    let file = "rust/one/src/lib.rs";
    put(&t01, file, "fn ours() {}\n");
    green(&t01, &["one"]);
    put(&t02, file, "fn theirs() {}\n");
    green(&t02, &["one"]);
    landed(&second(&t02));
    nothing_done(&root, &handed(&t01, "staged", &clear), 2, "STOPPED");
    put(&t01, file, "fn ours() {}\nfn theirs() {}\n");
    git(&t01, &["add", "--", file]);
    for _ in 0..2 {
        let said = handed(&t01, "staged", &clear);
        nothing_done(&root, &said, 2, "CRATE=\"rust/one\"");
    }
    green(&t01, &["one"]);
    put(&t01, "docs/since.md", "a\n");
    let said = handed(&t01, "staged", &clear);
    landed(&said);
    has(&said.stdout, "refs/heads/staging moved to it");
}

// Would catch `ONTO_STAGING=1`, which asks no green, opening a way in for work nobody tested: its stop resumed by a plain hand-in, and the
// work it left on the tip, are each asked for every crate the work changes and for the quick checks.
#[test]
fn work_brought_onto_staging_is_handed_in_on_its_green_alone() {
    super::super::tests::on_git();
    for resumed in [true, false] {
        let (_dir, root, t01, t02) = world("confirmed-brought");
        let file = "rust/one/src/lib.rs";
        put(&t01, file, "fn ours() {}\n");
        put(&t01, "rust/two/src/lib.rs", "fn untested() {}\n");
        put(&t02, file, "fn theirs() {}\n");
        green(&t02, &["one"]);
        landed(&second(&t02));
        let args = ["T01".to_owned(), "9001".to_owned()];
        let bring = || super::super::onto_staging::run(&args, &t01, Named::default());
        nothing_done(&root, &bring(), 2, "STOPPED");
        put(&t01, file, "fn ours() {}\nfn theirs() {}\n");
        git(&t01, &["add", "--", file]);
        if !resumed {
            assert_eq!(bring().code, 0);
        }
        let refused = |why: &str| nothing_done(&root, &handed(&t01, "staged", &clear), 2, why);
        refused("CRATE=\"rust/one rust/two\"");
        green(&t01, &["one"]);
        refused("CRATE=\"rust/two\"");
        green(&t01, &["one", "two"]);
        put(&t01, "docs/since.md", "a\n");
        refused("since the last one these moved: docs/since.md)");
        green(&t01, &[]);
        landed(&handed(&t01, "staged", &clear));
    }
}

// The checks read the files as they went: a file moved meanwhile leaves no green, but for the lock their own builds write.
#[test]
fn a_green_over_files_that_moved_while_it_ran_is_not_kept() {
    super::super::tests::on_git();
    let (_dir, _root, t01, _t02) = world("confirmed-moved");
    let (_, held) = run(&t01, &["tree"]);
    put(&t01, "rust/Cargo.lock", "# written by the build\n");
    assert!(run(&t01, &["record", &held, "one"]).0);
    put(&t01, "docs/a.md", "a\n");
    let (ok, said) = run(&t01, &["record", &held, "one"]);
    assert!(!ok);
    has(&said, "these moved while the checks ran");
    has(&said, "docs/a.md");
    assert!(!run(&t01, &["other"]).0);
    // the index stands as it was
    assert_eq!(git(&t01, &["diff", "--cached", "--name-only"]), "");
}

#[test]
fn a_crate_and_the_paths_shown_are_named_one_way() {
    assert_eq!(named("rust"), "rust");
    let paths: Vec<String> = (0..7).map(|n| format!("p{n}")).collect();
    assert_eq!(shown(&paths), "p0, p1, p2, p3, p4 (+2 more)");
}

// An edit of the same size made in the clock tick the tree's index was written in is in both readings of the tree: the hand-in's and
// the green's. git tells such an edit by the index's mtime, no newer than the file's; a copy of the index with a new one hid it, so the
// work kept, and the green taken to stand for it, could lack a builder's last edit.
#[test]
fn an_edit_in_the_tick_the_index_was_written_in_is_read() {
    super::super::tests::on_git();
    let (_dir, _root, t01, _t02) = world("confirmed-tick");
    let path = t01.join("rust/one/src/lib.rs");
    // the tick is made by hand: the change time, which no test can set, left out of git's comparison
    git(&t01, &["config", "core.trustctime", "false"]);
    let tick = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
    let at_tick = |p: &Path| {
        let file = std::fs::File::options().write(true).open(p).unwrap();
        file.set_modified(tick).unwrap();
    };
    at_tick(&path);
    git(&t01, &["update-index", "--refresh"]);
    let was = git(&t01, &["write-tree"]);
    std::fs::write(&path, "fn other() {}\n").unwrap();
    at_tick(&path);
    let index = git(&t01, &["rev-parse", "--absolute-git-dir"]);
    at_tick(&Path::new(&index).join("index"));
    let kept = super::super::kept_work::snapshot(&t01).unwrap();
    assert_ne!(kept, was);
    assert_eq!(run(&t01, &["tree"]), (true, kept));
}
