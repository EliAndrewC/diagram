// The two branches, on a scratch repository with a bare origin: made once, moved forward, a lost swap told.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};

use super::{
    advance, advance_both, init, init_cli, tip, waited_ms, Swap, DEVELOP, MAIN, REF_LOCK_WAIT_MS,
    STAGING,
};
use crate::testkit::held::{repo, with_origin};
use crate::testkit::real_origin;

// A commit of one file on `root`'s checked-out `main`: its sha.
fn commit(root: &Path, file: &str, text: &str) -> String {
    put(root, file, text);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", file]);
    git(root, &["rev-parse", "HEAD"])
}

#[test]
fn a_program_waits_the_whole_time_for_a_ref_s_lock_and_a_test_a_short_one() {
    let program = l7r_gate_core::program::as_program(waited_ms);
    assert_eq!((waited_ms(), program), (2_000, REF_LOCK_WAIT_MS));
}

#[test]
fn init_makes_both_refs_at_origin_main_after_a_fetch_and_a_second_init_is_a_no_op() {
    let (_dir, root, _origin) = with_origin("tiers-init");
    let main = git(&root, &["rev-parse", "HEAD"]);
    // origin/main is unknown until the init's own fetch
    assert_eq!(tip(&root, MAIN), Ok(None));
    let said = init(&root).unwrap();
    assert_eq!(said.matches(" made at origin/main ").count(), 2, "{said}");
    assert_eq!(tip(&root, STAGING), Ok(Some(main.clone())));
    assert_eq!(tip(&root, DEVELOP), Ok(Some(main.clone())));
    // the clone's work goes on and is pushed; staging moves: a second init moves neither ref to the new main
    let next = commit(&root, "rust/next.rs", "fn next() {}\n");
    git(&root, &["push", "-q", "origin", "main:refs/heads/main"]);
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
    let (_dir, root, _origin) = with_origin("tiers-swap");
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

// Catches a move of the two branches that leaves one behind where the other's tip is no longer the one the caller read. The real git's:
// that it moves both or neither is what is asked.
#[test]
fn both_branches_move_at_once_or_neither_does() {
    let (_dir, root, _origin) = real_origin("tiers-both");
    let base = git(&root, &["rev-parse", "HEAD"]);
    let one = commit(&root, "rust/one.rs", "fn one() {}\n");
    let two = commit(&root, "rust/two.rs", "fn two() {}\n");
    git(&root, &["update-ref", STAGING, &one]);
    git(&root, &["update-ref", DEVELOP, &base]);
    let tips = || (tip(&root, STAGING), tip(&root, DEVELOP));
    let was = tips();
    let lost = advance_both(&root, &two, &one, &one).unwrap_err();
    assert!(lost.starts_with("neither branch moved - "), "{lost}");
    assert_eq!(tips(), was);
    let back = advance_both(&root, &base, &one, &base).unwrap_err();
    assert!(back.contains("moves only forward"), "{back}");
    assert_eq!(tips(), was);
    assert_eq!(advance_both(&root, &two, &one, &base), Ok(()));
    assert_eq!(tips(), (Ok(Some(two.clone())), Ok(Some(two))));
}

// Catches a swap that asks git for no longer wait than its own 0.1 s, too short for a lock another git holds a moment.
#[test]
fn a_swap_asks_git_to_wait_for_the_ref_s_lock_as_long_as_it_is_given() {
    let (_dir, root, _origin) = with_origin("tiers-swap-wait");
    let base = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &base]);
    let one = commit(&root, "rust/one.rs", "fn one() {}\n");
    let swap = || super::advance_within(&root, STAGING, &one, &base, 7_000);
    let (moved, asked) = crate::unfinished::asked(swap);
    assert_eq!(moved, Ok(Swap::Moved));
    let swap = ["-c", "core.filesRefLockTimeout=7000", "update-ref"];
    let waits = asked
        .iter()
        .filter(|a| a.starts_with(&swap.map(str::to_owned)));
    assert_eq!(waits.count(), 1, "{asked:?}");
}

mod e2e;
