//! The two branches (feature 461 T131), on a scratch repository with a bare origin: made once, moved forward, a lost swap told.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_shared::tempdir::TempDir;

use super::super::unfinished::tests::repo;
use super::{advance, init, init_cli, tip, Swap, DEVELOP, MAIN, STAGING};

/// A clone whose `origin` is a bare repository holding its `main`.
fn with_origin(tag: &str) -> (TempDir, PathBuf) {
    let (dir, root) = repo(tag);
    let origin = dir.join("origin.git");
    git(
        &root,
        &["clone", "-q", "--bare", ".", &origin.to_string_lossy()],
    );
    git(
        &root,
        &["remote", "add", "origin", &origin.to_string_lossy()],
    );
    (dir, root)
}

/// A commit of one file on `root`'s checked-out `main`: its sha.
fn commit(root: &Path, file: &str, text: &str) -> String {
    put(root, file, text);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", file]);
    git(root, &["rev-parse", "HEAD"])
}

#[test]
fn init_makes_both_refs_at_origin_main_after_a_fetch_and_a_second_init_is_a_no_op() {
    let (_dir, root) = with_origin("tiers-init");
    let main = git(&root, &["rev-parse", "HEAD"]);
    // origin/main is unknown until the init's own fetch
    assert_eq!(tip(&root, MAIN), Ok(None));
    let said = init(&root).unwrap();
    assert_eq!(said.matches(" made at origin/main ").count(), 2, "{said}");
    assert_eq!(tip(&root, STAGING), Ok(Some(main.clone())));
    assert_eq!(tip(&root, DEVELOP), Ok(Some(main.clone())));
    // the clone's work goes on and is pushed; staging moves: a second init moves neither ref to the new main
    let next = commit(&root, "rust/next.rs", "fn next() {}\n");
    git(&root, &["push", "-q", "origin", "main"]);
    assert_eq!(advance(&root, STAGING, &next, &main), Ok(Swap::Moved));
    let again = init_cli(&root);
    assert_eq!(again.code, 0, "{}", again.stderr);
    let nothing = again.stdout.matches(" - nothing to do").count();
    assert_eq!(nothing, 2, "{}", again.stdout);
    assert_eq!(tip(&root, STAGING), Ok(Some(next.clone())));
    assert_eq!(tip(&root, DEVELOP), Ok(Some(main)));
    assert_eq!(tip(&root, MAIN), Ok(Some(next)));
}

#[test]
fn init_is_refused_where_the_fetch_fails_or_origin_holds_no_main() {
    let (dir, root) = repo("tiers-init-refused");
    let said = init_cli(&root);
    assert_eq!(said.code, 2);
    assert!(
        said.stderr
            .starts_with("tiers-init: refused - git fetch origin failed in "),
        "{}",
        said.stderr
    );
    // an origin with no main
    let origin = dir.join("empty.git");
    git(&root, &["init", "-q", "--bare", &origin.to_string_lossy()]);
    git(
        &root,
        &["remote", "add", "origin", &origin.to_string_lossy()],
    );
    assert_eq!(
        init(&root),
        Err("origin/main names no commit after the fetch".to_owned())
    );
    assert_eq!(tip(&root, STAGING), Ok(None));
}

#[test]
fn a_ref_moves_forward_by_the_swap_and_a_lost_swap_or_a_move_back_is_refused() {
    let (_dir, root) = with_origin("tiers-swap");
    let base = git(&root, &["rev-parse", "HEAD"]);
    init(&root).unwrap();
    let one = commit(&root, "rust/one.rs", "fn one() {}\n");
    let two = commit(&root, "rust/two.rs", "fn two() {}\n");
    // forward
    assert_eq!(advance(&root, STAGING, &one, &base), Ok(Swap::Moved));
    assert_eq!(tip(&root, STAGING), Ok(Some(one.clone())));
    // a writer that still holds the old tip loses, is told the tip that stands, and moved nothing
    assert_eq!(
        advance(&root, STAGING, &two, &base),
        Ok(Swap::Lost(one.clone()))
    );
    assert_eq!(tip(&root, STAGING), Ok(Some(one.clone())));
    // it does its step again on that tip
    assert_eq!(advance(&root, STAGING, &two, &one), Ok(Swap::Moved));
    // never back, and never sideways
    let back = advance(&root, STAGING, &one, &two).unwrap_err();
    let forward = back.starts_with("refs/heads/staging moves only forward: ");
    assert!(forward, "{back}");
    assert_eq!(tip(&root, STAGING), Ok(Some(two.clone())));
    // a swap git refuses with the ref where the caller said: its words, not a lost swap
    let odd = advance(&root, "refs/heads/bad..name", &two, &one).unwrap_err();
    assert!(odd.starts_with("git update-ref refs/heads/bad..name "));
}

#[test]
fn a_ref_git_will_not_make_is_refused_with_its_words() {
    // a ref under staging's name as a directory: git cannot make staging itself
    let (_dir, root) = with_origin("tiers-init-blocked");
    let main = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/staging/old", &main]);
    let why = init(&root).unwrap_err();
    let said = why.starts_with("git update-ref refs/heads/staging failed: ");
    assert!(said, "{why}");
    assert_eq!(tip(&root, STAGING), Ok(None));
}
