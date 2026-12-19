// The probe (462 T639): a `flock` that gave no answer - not started, or ended with a code that is neither taken nor held - is no
// answer, asked again and then none, never the lock held; a free lock is free, one another open file holds is held.

use super::{answered, free};

fn lock_file(dir: &std::path::Path) -> std::fs::File {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("probe.lock"))
        .unwrap()
}

#[test]
fn a_flock_that_never_answers_is_none_and_one_that_answers_is_its_answer() {
    let dir = l7r_gate_core::ci::fixtures::repo("lane-probe");
    let f = lock_file(dir.path());
    // not started (ENOENT, the command's own, so not started again by `spawn`) and asked again to the bound
    assert_eq!(answered("/no/such/flock", &f, "-n"), None);
    // started, and ended with a code that is neither 0 nor 1: `sh` cannot open the script `0` (127)
    assert_eq!(answered("sh", &f, "-n"), None);
    assert_eq!(answered("flock", &f, "-n"), Some(true));
    assert_eq!(answered("flock", &f, "-u"), Some(true));
    assert!(free(&f));
}

#[test]
fn a_lock_another_open_file_holds_is_not_free() {
    let dir = l7r_gate_core::ci::fixtures::repo("lane-probe-held");
    let holder = lock_file(dir.path());
    assert_eq!(answered("flock", &holder, "-n"), Some(true));
    let other = lock_file(dir.path());
    assert!(!free(&other));
    assert_eq!(answered("flock", &holder, "-u"), Some(true));
    assert!(free(&other));
}

// 461 T14: let go before the file closes, so a copy of the descriptor still open holds nothing.
#[test]
fn a_released_lock_is_free_though_a_copy_of_its_descriptor_stays_open() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-probe-release");
    let held = lock_file(dir.path());
    assert_eq!(answered("flock", &held, "-n"), Some(true));
    let copy = held.try_clone().unwrap();
    super::release(held);
    assert!(free(&lock_file(dir.path())));
    drop(copy);
}
