// A span's revert applied at a prefix: the revert's own diff where it applies, else the ejected commit reverted, else the error
// naming both.

use l7r_gate_core::ci::fixtures::{commit, git};
use l7r_gate_task_tree::told::{self, Told};

use super::bisect::apply_revert;
use super::events;

// `f.txt` written `x` by `e`, then `y`, then `z`; each of `r1` (made at `y`) and `r2` (made at `z`) its deletion, the revert's
// stand-in: (the tree, e, the commit at y, r1, r2).
fn chain(tag: &str) -> (Told, String, String, String, String) {
    let dir = l7r_os::tempdir::TempDir::new(tag);
    let root = dir.join("r");
    let dir = told::empty(dir, &root);
    let at = |rel: &str, text: &str| {
        commit(&root, rel, text);
        git(&root, &["rev-parse", "HEAD"])
    };
    at("a.txt", "a\n");
    let e = at("f.txt", "x\n");
    let y = at("f.txt", "y\n");
    let gone = |at: &str| {
        git(&root, &["checkout", "-q", "--detach", at]);
        git(&root, &["rm", "-q", "f.txt"]);
        git(&root, &["commit", "-qm", "revert"]);
        git(&root, &["rev-parse", "HEAD"])
    };
    let r1 = gone(&y);
    git(&root, &["checkout", "-q", "--detach", &y]);
    let z = at("f.txt", "z\n");
    let r2 = gone(&z);
    (dir, e, y, r1, r2)
}

#[test]
fn a_revert_whose_diff_stops_falls_back_to_the_ejected_commit_s_revert_and_else_names_both() {
    let (dir, e, y, r1, r2) = chain("check-apply-revert");
    let root = dir.join("r");
    // at e: r1 deletes a `y` the tree does not hold, so e itself is reverted
    git(&root, &["checkout", "-q", "--detach", &e]);
    assert_eq!(apply_revert(&root, &e, &r1), Ok(()));
    assert!(!root.join("f.txt").exists());
    git(&root, &["reset", "-q", "--hard"]);
    // at y: neither r2 (made at z) nor e's revert (of x) applies
    git(&root, &["checkout", "-q", "--detach", &y]);
    let said = apply_revert(&root, &e, &r2).unwrap_err();
    assert!(said.starts_with("neither the revert "), "{said}");
    assert!(said.contains(&e[..10]), "{said}");
}
