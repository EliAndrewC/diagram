//! A REAL `exec` RUNS ONLY IN A CHILD RUN OF THE TEST BINARY (486 T18). `Command::exec` with its environment changed, as
//! [`super::exec_words`] changes it, points the whole process's `environ` at the command's own copy for the `execvp(3)` and, where
//! that fails, points it back and frees the copy - under the environment's read lock alone, which every other thread's spawn also
//! takes. A test of a failing exec in the many-threaded test process so let another test's spawn read a freed environment: a `git`
//! of `review::own::tests::what_the_filing_s_archive_step_moved_is_committed_with_it` refused "nul byte found in provided data" (1
//! of 3 whole-crate lane runs, 2026-12-13), `runner::start_tests::an_open_batch_s_finished_carry_off_origin_main_...`'s build the
//! same (lane-115), and 462 T638's EFAULT starts likely the same race. Measured 2026-12-13: 8 threads of 1,500 spawns beside a
//! thread of failing execs, 701 refused for a nul and 716 failed otherwise, one run of three a segfault; none with no execs. So a
//! test asks its exec through [`in_a_child`], and an exec in the test process itself panics ([`super::EXEC_CHILD`]).

use std::process::{Command, Stdio};

use super::EXEC_CHILD;

/// `exec`'s error kind, the exec run in a child run of this test binary (`--exact <test>`, one thread): in the parent, Some(the
/// kind the child wrote); in the child, where [`EXEC_CHILD`] names its note, the exec run and its kind written there, None - the
/// test returns at once.
pub(crate) fn in_a_child(test: &str, exec: impl FnOnce() -> std::io::Error) -> Option<String> {
    if let Some(note) = std::env::var_os(EXEC_CHILD) {
        std::fs::write(note, format!("{:?}", exec().kind())).unwrap();
        return None;
    }
    let dir = l7r_shared::tempdir::TempDir::new("lane-exec-child");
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

/// 486 T18, RED FIRST: an exec asked in the test process itself panics before the environment is touched; the old code ran it.
#[test]
fn an_exec_in_the_test_process_itself_is_refused() {
    let asked =
        std::panic::catch_unwind(|| super::exec_words(&["/nowhere/l7r-gate.sh".to_owned()], 9));
    let why = asked.map(|e| e.to_string()).unwrap_err();
    let why = why.downcast_ref::<&str>().copied().unwrap_or_default();
    assert!(why.contains("486 T18"), "{why}");
}

/// The runner's real exec of a launcher that is gone returns its error, run in a child.
#[test]
fn the_runner_s_real_exec_of_a_launcher_that_is_gone_returns_its_error() {
    let common = std::path::Path::new("/nowhere/.git");
    let test =
        "runner::exec_tests::the_runner_s_real_exec_of_a_launcher_that_is_gone_returns_its_error";
    let kind = in_a_child(test, || {
        super::exec_live(std::path::Path::new("/nowhere/l7r-gate.sh"), common, 9)
    });
    assert!(kind.as_deref().is_none_or(|k| k == "NotFound"), "{kind:?}");
}
