// The lane's tree's one lock: tried, waited for, named for its waiter, let go when dropped.

use std::os::unix::fs::MetadataExt as _;
use std::time::Duration;

use karo_gate_core::ci::fixtures::scratch;

use super::{held_by, holder, path, status_line, take, wait, LOCK};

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
    let waiter = std::thread::spawn(move || wait(&c, "the lane's batch 461-7, resumed"));
    // its `flock` stands in the kernel's list of those that wait for this file
    let inode = std::fs::metadata(path(&common)).unwrap().ino();
    let waits = || {
        let locks = std::fs::read_to_string("/proc/locks").unwrap();
        let on = format!(":{inode} ");
        locks.lines().any(|l| l.contains("->") && l.contains(&on))
    };
    assert!(karo_base::poll::until(
        Duration::from_secs(20),
        Duration::from_millis(2),
        waits
    ));
    assert!(!waiter.is_finished());
    assert_eq!(holder(&common), "a hand landing of 462 T563 (pid 2)");
    drop(first);
    let second = waiter.join().unwrap().unwrap();
    assert_eq!(holder(&common), "the lane's batch 461-7, resumed");
    // let go, its name cleared
    drop(second);
    assert_eq!(holder(&common), "");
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
    // `make lane`'s line says nothing where it cannot read the lock
    assert_eq!(status_line(&common), "");
}

#[test]
fn a_flock_that_could_not_be_run_is_said_naming_the_file() {
    let dir = scratch("tree-lock-noflock");
    let f = std::fs::File::create(dir.path().join("x")).unwrap();
    let said = held_by(false, f, dir.path(), "x").unwrap_err();
    let named = said.contains(LOCK) && said.contains("flock could not be run");
    assert!(named, "{said}");
}

// `make lane`'s line names the holder, and says the runner waits only where the runner is not the holder.
#[test]
fn a_held_tree_is_said_with_its_holder_and_a_free_one_not() {
    let dir = scratch("tree-lock-line");
    let common = dir.path();
    assert_eq!(status_line(common), "");
    let mut held = take(common, "a hand landing (pid 2)").unwrap().unwrap();
    assert_eq!(status_line(common), "lane: the lane's tree is held by a hand landing (pid 2) - the runner forms no batch until it lets go\n");
    held.name("the lane's batch 461-7");
    assert_eq!(
        status_line(common),
        "lane: the lane's tree is held by the lane's batch 461-7\n"
    );
}
