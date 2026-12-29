// The wait for the index's lock, the command a stand-in that says what git says.

// What git says where another process holds the index lock.
const LOCKED: &str = "fatal: Unable to create '/x/.git/index.lock': File exists.\n\nAnother git process seems to be running";

// The exit code of a command refused `refusals` times with `why` before it succeeds, as [`super::past_lock`] gives it, and the times it
// ran.
fn runs(refusals: usize, why: &str) -> (i32, usize) {
    let ran = std::cell::Cell::new(0);
    let run = || {
        ran.set(ran.get() + 1);
        let refused = i32::from(ran.get() <= refusals);
        Ok(std::process::Output {
            status: std::os::unix::process::ExitStatusExt::from_raw(refused << 8),
            stdout: Vec::new(),
            stderr: why.into(),
        })
    };
    (super::past_lock(run).unwrap().0, ran.get())
}

#[test]
fn a_git_command_that_meets_the_index_lock_is_run_again_until_it_is_let_go() {
    assert_eq!(runs(2, LOCKED), (0, 3));
    // held for good, it is given up
    assert_eq!(runs(usize::MAX, LOCKED), (1, 3));
    // a program of the gate waits longer than a test does
    let program = karo_gate_core::program::as_program(|| runs(4, LOCKED));
    assert_eq!(program, (0, 5));
    // any other refusal is said at once
    assert_eq!(runs(1, "fatal: bad revision"), (1, 1));
}
