use std::io;
use std::time::Duration;

use super::{answering, fed, fed_bytes, output, passing, retried, spawn};

fn os(code: i32) -> io::Error {
    io::Error::from_raw_os_error(code)
}

// A start that fails with each of `codes` in turn, then succeeds with the number of starts; `asked` counts them.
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

// Would catch: a large input deadlocking against a large reply, or a start that failed read as an empty answer.
#[test]
fn a_command_fed_its_stdin_answers_what_it_read() {
    let big = "line\n".repeat(60_000);
    let mut cat = std::process::Command::new("cat");
    assert_eq!(fed(&mut cat, big.clone()).unwrap().stdout, big.as_bytes());
    let missing = fed(
        &mut std::process::Command::new("/nonexistent/t36"),
        String::new(),
    );
    assert_eq!(missing.unwrap_err().raw_os_error(), Some(2));
}

// Would catch: bytes that are no text changed on their way in, or the command's own words for a failure lost.
#[test]
fn a_command_fed_bytes_has_them_as_they_are_and_its_words_are_kept() {
    let mut sh = std::process::Command::new("sh");
    sh.args(["-c", "cat; echo why >&2; exit 3"]);
    let o = fed_bytes(&mut sh, vec![b'a', 0xe9, 0]).unwrap();
    assert_eq!((o.status.code(), &*o.stdout), (Some(3), &b"a\xe9\0"[..]));
    assert_eq!(o.stderr, b"why\n");
}

// Would catch: a given answer not used, one leaking past its giver, or a command it does not answer never started.
// Asserts TESTS_DECIDE_ON_VALUES.no_process_started.
#[test]
fn a_child_s_output_is_given_as_a_value_on_the_thread_that_gives_it() {
    use std::os::unix::process::ExitStatusExt as _;
    let echo = || {
        let mut c = std::process::Command::new("echo");
        c.arg("started");
        c
    };
    let given = |c: &std::process::Command, input: &str| {
        (c.get_program() == "git").then(|| std::process::Output {
            status: std::process::ExitStatus::from_raw(1 << 8),
            stdout: format!("given {input}").into_bytes(),
            stderr: Vec::new(),
        })
    };
    assert!(answering(Some(std::rc::Rc::new(given))).is_none());
    let mut git = std::process::Command::new("git");
    let o = output(&mut git).unwrap();
    assert_eq!((o.status.code(), &*o.stdout), (Some(1), &b"given "[..]));
    let o = fed(&mut git, "asks".to_owned()).unwrap();
    assert_eq!(&*o.stdout, b"given asks");
    assert_eq!(output(&mut echo()).unwrap().stdout, b"started\n");
    // another thread was given nothing
    let other = std::thread::spawn(|| answering(None).is_none());
    assert!(other.join().unwrap());
    assert!(answering(None).is_some());
    git.arg("--version");
    let o = output(&mut git).unwrap();
    assert!(o.stdout.starts_with(b"git version"));
}
