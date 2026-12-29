// The guard, tested so that a broken one still signals no process: [`arg`] is read without a send, and [`send`] is given only
// signal 0, which kill(2) delivers to nobody. The one live target is a child this test started.

use std::process::{Command, Stdio};

use super::{arg, first_refusal, send, send_all, tied, Target, GONE};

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

// Whether this process ignores SIGPIPE (13), by the kernel's own word.
fn pipe_signal_ignored() -> bool {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let mask = status.lines().find_map(|l| l.strip_prefix("SigIgn:"));
    u64::from_str_radix(mask.unwrap().trim(), 16).unwrap() & (1 << 12) != 0
}

// Catches a failed `exec` that leaves SIGPIPE at its default, as std's does: the process's next write to a closed pipe then
// ends it with no word (the `lane_watch` tests, code 141, 2026-12-28).
#[test]
fn an_exec_that_failed_leaves_the_pipe_signal_ignored() {
    assert!(pipe_signal_ignored());
    let failed = super::exec(&mut Command::new("/no/such/program"));
    assert_eq!(failed.kind(), std::io::ErrorKind::NotFound);
    assert!(pipe_signal_ignored());
}

// Catches a child whose asker ended before the signal was set, which the kernel would then never send: its start fails. Signal 0 sets
// none, so this thread is left as it was. The signal's own arrival: `tool`'s `what_a_killed_asker_asked_ends_with_it`.
#[test]
fn a_child_whose_asker_is_gone_is_not_started() {
    assert!(tied(std::os::unix::process::parent_id(), 0).is_ok());
    assert_eq!(tied(1 << 31, 0).unwrap_err().raw_os_error(), Some(GONE));
    // no signal has this number: the kernel's own refusal, EINVAL
    let refused = tied(std::os::unix::process::parent_id(), 4096);
    assert_eq!(refused.unwrap_err().raw_os_error(), Some(22));
}
