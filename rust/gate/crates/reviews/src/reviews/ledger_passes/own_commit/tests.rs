//! The working tree's ledger after a commit of one cycle's rows, and the commit's refusals.

use super::{attempt, commit, io, tree_after, tries, with_rows, written, At};
use crate::reviews::tests::{dir, sh};

fn rows(rs: &[&str]) -> Vec<String> {
    rs.iter().map(|r| (*r).to_owned()).collect()
}

#[test]
fn the_tree_keeps_the_other_rows_after_the_committed_text() {
    let head = "h\n";
    let committed = with_rows(head, &rows(&["mine"]));
    assert_eq!(committed, "h\nmine\n");
    // the other's row written first, mine after it: mine moves up into the committed text, the other's follows
    assert_eq!(
        tree_after("h\nother\nmine\n", head, &committed, &rows(&["mine"])).as_deref(),
        Some("h\nmine\nother\n")
    );
    // a row twice in the tree: one is mine, the other stays
    assert_eq!(
        tree_after("h\nmine\nmine", head, &committed, &rows(&["mine"])).as_deref(),
        Some("h\nmine\nmine")
    );
    // a tree that does not open with HEAD's text is left as it is
    assert_eq!(
        tree_after("x\nmine\n", head, &committed, &rows(&["mine"])),
        None
    );
    // a text with no last newline is given one before the rows
    assert_eq!(with_rows("h", &rows(&["a", "b"])), "h\na\nb\n");
    assert_eq!(with_rows("", &rows(&["a"])), "a\n");
}

#[test]
fn a_ledger_in_no_repository_or_with_no_head_is_refused() {
    let d = dir("own-commit-refused");
    let ledger = d.join("docs/records/review-ledger.md");
    std::fs::create_dir_all(ledger.parent().unwrap()).unwrap();
    std::fs::write(&ledger, "h\n").unwrap();
    let outside = commit(&ledger, &rows(&["r"]), "m").unwrap_err();
    assert!(outside.contains("git rev-parse --show-prefix"), "{outside}");
    sh(&d, "git init -q");
    let unborn = commit(&ledger, &rows(&["r"]), "m").unwrap_err();
    assert!(unborn.contains("git rev-parse --verify HEAD"), "{unborn}");
}

#[test]
fn each_failing_step_says_its_own_words() {
    // an I/O step of git that failed names its command; a write that failed names its path
    let failed = io::<()>(&["show", "x"], Err(std::io::Error::other("gone")));
    assert_eq!(failed, Err("git show x: gone".to_owned()));
    // each step's type of value, as `git` asks it
    let child = io::<std::process::Child>(&["a"], Err(std::io::Error::other("no git")));
    assert_eq!(child.err().as_deref(), Some("git a: no git"));
    let output = io::<std::process::Output>(&["b"], Err(std::io::Error::other("cut")));
    assert_eq!(output.err().as_deref(), Some("git b: cut"));
    let d = dir("own-commit-steps");
    let nowhere = d.join("no/such/dir/ledger.md");
    assert!(written(&nowhere, "x")
        .unwrap_err()
        .starts_with(&nowhere.display().to_string()));
    // HEAD moving under every try gives the rows up; a try that commits is the answer
    let mut asked = 0;
    let moved = tries(|| {
        asked += 1;
        Ok(None)
    });
    assert_eq!(asked, super::TRIES);
    assert!(moved.unwrap_err().starts_with("HEAD moved under each of"));
    assert_eq!(tries(|| Ok(Some("c".to_owned()))), Ok("c".to_owned()));
}

#[test]
fn a_try_at_a_head_that_moved_commits_nothing() {
    let d = dir("own-commit-moved");
    sh(
        &d,
        "git init -q && git config user.name t && git config user.email t@t && git commit -q --allow-empty -m one",
    );
    sh(
        &d,
        "git rev-parse HEAD > old && git commit -q --allow-empty -m two",
    );
    let old = std::fs::read_to_string(d.join("old")).unwrap();
    let at = At {
        ledger: &d.join("ledger.md"),
        top: d.to_path_buf(),
        rel: "ledger.md".to_owned(),
        index: d.join(".git/l7r-test.index"),
    };
    let tried = attempt(&at, old.trim(), &rows(&["r"]), "m");
    assert_eq!(tried, Ok(None));
}
