//! The working tree's ledger after a commit of one cycle's rows, and the commit's refusals.

use super::{commit, tree_after, with_rows};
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
    let ledger = d.join("dev/review-ledger.md");
    std::fs::create_dir_all(ledger.parent().unwrap()).unwrap();
    std::fs::write(&ledger, "h\n").unwrap();
    let outside = commit(&ledger, &rows(&["r"]), "m").unwrap_err();
    assert!(outside.contains("git rev-parse --show-prefix"), "{outside}");
    sh(&d, "git init -q");
    let unborn = commit(&ledger, &rows(&["r"]), "m").unwrap_err();
    assert!(unborn.contains("git rev-parse --verify HEAD"), "{unborn}");
}
