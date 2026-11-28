//! The lane's tree's one lock (461 T113): tried, waited for, named for its waiter, let go when dropped; the script takes the same file.

use std::path::Path;
use std::time::Duration;

use l7r_gate_core::ci::fixtures::scratch;

use super::{held_by, holder, path, take, wait, LOCK};

#[test]
fn a_try_takes_a_free_lock_names_its_holder_and_lets_it_go_when_dropped() {
    let dir = scratch("tree-lock-try");
    let common = dir.path();
    let held = take(common, "the lane's batch 461-6 (runner pid 1)").unwrap();
    assert!(held.is_some());
    assert_eq!(holder(common), "the lane's batch 461-6 (runner pid 1)");
    // held: a second try gets nothing
    assert!(take(common, "another").unwrap().is_none());
    drop(held);
    assert!(take(common, "another").unwrap().is_some());
}

#[test]
fn a_wait_lasts_while_another_holds_it_and_takes_it_when_let_go() {
    let dir = scratch("tree-lock-wait");
    let common = dir.path().to_path_buf();
    let first = take(&common, "a hand landing of 462 T563 (pid 2)")
        .unwrap()
        .unwrap();
    let c = common.clone();
    let waiter =
        std::thread::spawn(move || wait(&c, "the lane's batch 461-7, resumed").map(|_| ()));
    std::thread::sleep(Duration::from_millis(300));
    assert!(!waiter.is_finished());
    assert_eq!(holder(&common), "a hand landing of 462 T563 (pid 2)");
    drop(first);
    assert_eq!(waiter.join().unwrap(), Ok(()));
    assert_eq!(holder(&common), "the lane's batch 461-7, resumed");
}

#[test]
fn a_free_lock_is_waited_for_at_once() {
    let dir = scratch("tree-lock-free");
    let held = wait(dir.path(), "the lane's start").unwrap();
    assert_eq!(holder(dir.path()), "the lane's start");
    drop(held);
}

#[test]
fn a_directory_that_cannot_hold_the_file_is_said_naming_it() {
    let dir = scratch("tree-lock-err");
    // a file where the common directory should be: the lock's file cannot be made under it
    let common = dir.path().join("not-a-dir");
    std::fs::write(&common, "x").unwrap();
    let said = take(&common, "x").unwrap_err();
    let named = said.contains(&path(&common).display().to_string());
    assert!(named, "{said}");
    let said = wait(&common, "x").unwrap_err();
    assert!(said.contains("not-a-dir"), "{said}");
    assert_eq!(holder(&common), "");
}

#[test]
fn a_flock_that_could_not_be_run_is_said_naming_the_file() {
    let dir = scratch("tree-lock-noflock");
    let f = std::fs::File::create(dir.path().join("x")).unwrap();
    let said = held_by(false, f, dir.path(), "x").unwrap_err();
    let named = said.contains(LOCK) && said.contains("flock could not be run");
    assert!(named, "{said}");
}

/// The script's step 1 opens the same file under the git common directory: one lock, two takers.
#[test]
fn land_alone_sh_takes_this_same_lock() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../scripts/land-alone.sh");
    let text = std::fs::read_to_string(script).unwrap();
    assert!(text.contains(&format!("L=\"$COMMON/{LOCK}\"")));
}
