// The wait's three ends, each reached by a test whatever the machine's timing; then a stand-in's loop condition, and a process
// found by its command line.

use std::cell::Cell;
use std::time::Duration;

use super::{named, stands, stands_by, until};
use karo_os::tempdir::TempDir;

// A condition true at the first look: no sleep is taken, and the wait answers at once.
#[test]
fn a_thing_already_done_is_answered_at_the_first_look() {
    let looks = Cell::new(0);
    let done = until(Duration::from_secs(5), Duration::from_secs(60), || {
        looks.set(looks.get() + 1);
        true
    });
    assert!(done);
    assert_eq!(looks.get(), 1);
}

// A condition that comes true at the third look: a sleep between each look, and the wait answers true.
#[test]
fn a_thing_done_late_is_looked_at_again_after_each_sleep() {
    let looks = Cell::new(0);
    let done = until(Duration::from_secs(5), Duration::from_millis(1), || {
        looks.set(looks.get() + 1);
        looks.get() == 3
    });
    assert!(done);
    assert_eq!(looks.get(), 3);
}

// A condition never true: the wait ends at its bound, false; a zero bound looks once.
#[test]
fn a_thing_never_done_ends_at_the_bound() {
    let looks = Cell::new(0);
    let done = until(Duration::ZERO, Duration::from_millis(1), || {
        looks.set(looks.get() + 1);
        false
    });
    assert!(!done);
    assert_eq!(looks.get(), 1);
}

// A shell looping under `held`: whether it still ran at a look 200 ms in, then whether it ended within 10 s of `gone`.
fn looped(held: &str, gone: impl FnOnce()) -> (bool, bool) {
    let mut shell = std::process::Command::new("sh")
        .args(["-c", &format!("while {held}; do sleep 0.02; done")])
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(200));
    let ran = shell.try_wait().unwrap().is_none();
    gone();
    let ended = until(Duration::from_secs(10), Duration::from_millis(20), || {
        shell.try_wait().unwrap().is_some()
    });
    let _ = shell.kill();
    let _ = shell.wait();
    (ran, ended)
}

// A test that panics lets its directory go while its process runs the others.
#[test]
fn a_stand_in_ends_once_its_test_s_directory_is_gone() {
    let dir = TempDir::new("poll-stands-dir");
    let held = stands(dir.path());
    assert_eq!(looped(&held, || drop(dir)), (true, true));
}

// A test that is killed leaves its directory standing; its process is what is gone.
#[test]
fn a_stand_in_ends_once_its_test_s_process_is_gone() {
    let dir = TempDir::new("poll-stands-pid");
    let mut test = std::process::Command::new("sleep").arg("30").spawn();
    let test = test.as_mut().unwrap();
    let held = stands_by(dir.path(), test.id());
    let killed = || {
        test.kill().unwrap();
        test.wait().unwrap();
    };
    assert_eq!(looped(&held, killed), (true, true));
}

#[test]
fn a_process_is_found_by_a_text_of_its_command_line_until_it_ends() {
    let text = format!("poll-named-{}", std::process::id());
    let mut child = std::process::Command::new("sh")
        .args(["-c", "read -r _", &text])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let found = until(Duration::from_secs(10), Duration::from_millis(20), || {
        named(&text)
    });
    let _ = child.kill();
    let _ = child.wait();
    assert!(found);
    assert!(!named(&text));
}
