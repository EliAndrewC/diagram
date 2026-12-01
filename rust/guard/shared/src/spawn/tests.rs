use std::io;
use std::time::Duration;

use super::{output, passing, retried, spawn};

fn os(code: i32) -> io::Error {
    io::Error::from_raw_os_error(code)
}

/// A start that fails with each of `codes` in turn, then succeeds with the number of starts; `asked` counts them.
fn starts(
    codes: &[i32],
) -> (
    impl FnMut() -> io::Result<usize> + '_,
    std::rc::Rc<std::cell::Cell<usize>>,
) {
    let asked = std::rc::Rc::new(std::cell::Cell::new(0));
    let seen = asked.clone();
    let start = move || {
        let n = seen.get();
        seen.set(n + 1);
        codes.get(n).map_or(Ok(n + 1), |c| Err(os(*c)))
    };
    (start, asked)
}

#[test]
fn a_start_that_failed_with_efault_is_started_again_and_its_success_returned() {
    let (start, asked) = starts(&[14]);
    assert_eq!(retried(3, Duration::ZERO, start).unwrap(), 2);
    assert_eq!(asked.get(), 2);
}

#[test]
fn each_passing_reason_is_started_again_and_no_other() {
    for code in [4, 11, 12, 14] {
        assert!(passing(&os(code)), "{code}");
    }
    for code in [1, 2, 13, 7] {
        assert!(!passing(&os(code)), "{code}");
    }
    assert!(!passing(&io::Error::other("no os code")));
}

#[test]
fn a_missing_program_is_returned_at_once() {
    let (start, asked) = starts(&[2]);
    assert_eq!(
        retried(3, Duration::ZERO, start)
            .unwrap_err()
            .raw_os_error(),
        Some(2)
    );
    assert_eq!(asked.get(), 1);
}

#[test]
fn passing_failures_past_the_bound_return_the_last_naming_the_starts() {
    let (start, asked) = starts(&[14, 11, 14, 14]);
    let e = retried(3, Duration::ZERO, start).unwrap_err();
    assert_eq!(asked.get(), 3);
    assert_eq!(e.to_string(), "Bad address (os error 14) (started 3 times)");
}

#[test]
fn a_command_s_output_is_its_start_retried_and_its_streams_captured() {
    let mut cmd = std::process::Command::new("sh");
    cmd.args(["-c", "echo out; echo err >&2; exit 3"]);
    let o = output(&mut cmd).unwrap();
    assert_eq!(
        (o.stdout.as_slice(), o.stderr.as_slice()),
        (&b"out\n"[..], &b"err\n"[..])
    );
    assert_eq!(o.status.code(), Some(3));
    let missing = spawn(&mut std::process::Command::new("/nonexistent/t638")).unwrap_err();
    assert_eq!(missing.raw_os_error(), Some(2));
}
