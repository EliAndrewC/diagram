// The probe: a free lock is free, one that another open file holds is held, whether `l7r_base::tool::flock` or this module took it.

use super::{asked, free, TRY};

fn lock_file(dir: &std::path::Path) -> std::fs::File {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("probe.lock"))
        .unwrap()
}

// Catches a probe that no longer meets the locks `l7r_base::tool::flock` takes, which the runners' own locks are.
#[test]
fn a_lock_another_open_file_holds_is_not_free() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-probe-held");
    let holder = lock_file(dir.path());
    assert!(l7r_base::tool::flock(&holder, "-n"));
    let other = lock_file(dir.path());
    assert!(!free(&other));
    assert!(l7r_base::tool::flock(&holder, "-u"));
    assert!(free(&other));
    // The probe left nothing held behind it.
    assert!(free(&holder));
}

// Let go before the file closes, so a copy of the descriptor still open holds nothing.
#[test]
fn a_released_lock_is_free_though_a_copy_of_its_descriptor_stays_open() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-probe-release");
    let held = lock_file(dir.path());
    assert!(asked(&held, TRY));
    let copy = held.try_clone().unwrap();
    super::release(held);
    assert!(free(&lock_file(dir.path())));
    drop(copy);
}
