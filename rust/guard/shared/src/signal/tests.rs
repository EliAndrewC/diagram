//! The guard on the new code alone (468 T190): [`arg`] read without a send, and [`send`] only with signal 0, which kill(2) delivers to
//! nobody, so a guard broken here still signals no process; the one live target is a child this test started.

use std::process::{Command, Stdio};

use super::{arg, first_refusal, send, send_all, Target};

#[test]
fn zero_one_and_past_i32_are_refused_and_the_rest_pass() {
    for p in [0_u32, 1, u32::MAX, 1 << 31] {
        assert_eq!(arg(Target::Process(p)), None, "process {p}");
        assert_eq!(arg(Target::Group(p)), None, "group {p}");
    }
    assert_eq!(arg(Target::Process(2)), Some(2));
    assert_eq!(arg(Target::Group(2)), Some(-2));
    assert_eq!(
        arg(Target::Process(i32::MAX.unsigned_abs())),
        Some(i32::MAX)
    );
    assert_eq!(arg(Target::Group(4242)), Some(-4242));
}

#[test]
fn a_refused_target_is_sent_nothing_and_said_once() {
    assert!(!send(Target::Group(1), 0));
    assert!(!send(Target::Process(0), 0));
    send_all(&[Target::Group(u32::MAX), Target::Process(1)], 0);
    let first = first_refusal(Target::Process(1 << 31), 0).unwrap();
    assert!(
        first.starts_with("signal: 0 to process 2147483648 not sent - ")
            && first.contains("468 T190")
    );
    assert_eq!(first_refusal(Target::Process(1 << 31), 0), None);
    let group = first_refusal(Target::Group(7), 0).unwrap();
    assert!(group.starts_with("signal: 0 to process group 7 not sent"));
}

#[test]
fn a_child_of_this_test_is_reached() {
    let mut child = Command::new("sleep")
        .arg("30")
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let pid = child.id();
    assert!(send(Target::Process(pid), 0));
    // the child leads no group of its own: a group signal to its pid finds none
    assert!(!send(Target::Group(pid), 0));
    let _ = child.kill();
    let _ = child.wait();
}
