// The two branches against the real git, whose own refusal of a ref the repositories in memory do not make: a name taken as a
// directory, and a lock file held.

use super::super::{advance_within, REF_LOCK_WAIT_MS};
use super::{commit, git, init, tip, Swap, STAGING};
use crate::testkit::real_origin;

#[test]
fn a_ref_git_will_not_make_is_refused_with_its_words() {
    // a ref under staging's name as a directory: git cannot make staging itself
    let (_dir, root, _origin) = real_origin("tiers-init-blocked");
    let main = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/staging/old", &main]);
    let why = init(&root).unwrap_err();
    let said = why.starts_with("git update-ref refs/heads/staging failed: ");
    assert!(said, "{why}");
    assert_eq!(tip(&root, STAGING), Ok(None));
}

// Another git process holds the ref's lock.
#[test]
fn a_lock_let_go_within_the_wait_is_waited_out_and_one_held_past_it_is_refused() {
    let (_dir, root, _origin) = real_origin("tiers-swap-lock");
    let base = git(&root, &["rev-parse", "HEAD"]);
    init(&root).unwrap();
    let one = commit(&root, "rust/one.rs", "fn one() {}\n");
    let lock = root.join(".git/refs/heads/staging.lock");
    std::fs::write(&lock, "").unwrap();
    // held for good: refused in git's words, the ref where it stood
    let why = advance_within(&root, STAGING, &one, &base, 1).unwrap_err();
    assert!(why.contains("staging.lock"), "{why}");
    assert_eq!(tip(&root, STAGING), Ok(Some(base.clone())));
    // let go a moment later: waited out
    let holder = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(5));
        std::fs::remove_file(lock).unwrap();
    });
    let moved = advance_within(&root, STAGING, &one, &base, REF_LOCK_WAIT_MS);
    holder.join().unwrap();
    assert_eq!(moved, Ok(Swap::Moved));
    assert_eq!(tip(&root, STAGING), Ok(Some(one)));
}
