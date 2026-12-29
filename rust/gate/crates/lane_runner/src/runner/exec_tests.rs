// A real `exec` runs only in a child run of the test binary. `Command::exec` with a changed environment, as [`super::exec_words`]
// changes it, points the whole process's `environ` at the command's own copy, and where the `exec` fails points it back and frees
// the copy. It holds only the environment's read lock meanwhile, which every other thread's spawn may hold too. So in a test
// process with many threads, a failing `exec` lets another test's spawn read a freed environment: that spawn is refused for a nul
// byte in its data, or crashes the process. A test therefore asks for its `exec` through [`in_a_child`], and an `exec` in the test
// process itself panics.

use std::process::{Command, Stdio};

use super::EXEC_CHILD;

// Runs `exec` in a child run of this test binary that runs `test` alone. In the parent it returns the kind of the error, which the
// child wrote. In the child, where [`EXEC_CHILD`] names the file to write to, it runs the `exec`, writes the kind and returns
// `None`, and the test returns at once.
pub(crate) fn in_a_child(test: &str, exec: impl FnOnce() -> std::io::Error) -> Option<String> {
    if let Some(note) = std::env::var_os(EXEC_CHILD) {
        std::fs::write(note, format!("{:?}", exec().kind())).unwrap();
        return None;
    }
    let dir = karo_os::tempdir::TempDir::new("lane-exec-child");
    let note = dir.join("kind");
    let ran = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--test-threads=1"])
        .env(EXEC_CHILD, &note)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(ran.success(), "{ran}");
    Some(std::fs::read_to_string(&note).unwrap())
}

// An `exec` asked for in the test process itself panics before the environment is touched.
#[test]
fn an_exec_in_the_test_process_itself_is_refused() {
    let asked =
        std::panic::catch_unwind(|| super::exec_words(&["/nowhere/karo-gate.sh".to_owned()], 9));
    let why = asked.unwrap_err();
    let why = why.downcast_ref::<&str>().copied().unwrap_or_default();
    assert!(why.contains("486 T18"), "{why}");
}

// The runner's real `exec` of a launcher that is gone returns its error.
#[test]
fn the_runner_s_real_exec_of_a_launcher_that_is_gone_returns_its_error() {
    let common = std::path::Path::new("/nowhere/.git");
    let test =
        "runner::exec_tests::the_runner_s_real_exec_of_a_launcher_that_is_gone_returns_its_error";
    let kind = in_a_child(test, || {
        super::exec_live(std::path::Path::new("/nowhere/karo-gate.sh"), common, 9)
    });
    assert!(kind.as_deref().is_none_or(|k| k == "NotFound"), "{kind:?}");
}
