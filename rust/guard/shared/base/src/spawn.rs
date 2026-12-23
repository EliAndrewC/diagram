// A CHILD STARTED AGAIN WHERE ITS START FAILED FOR A PASSING REASON (feature 462 T638). Under load - four copies of the lane crate's
// tests at once on a host at a load average past 150 - a `git` the fixture started failed to start once in 16 whole-crate runs, its
// `Command::output()` an `Err` of Os code 14 ("Bad address", EFAULT), and the test that asked for it went red. A start that failed
// leaves no child behind, so starting it again repeats nothing; an error after the start (reading its output, waiting for it) is never
// retried here, since the child ran, and a `git commit` asked twice is not the same as once.
//
// The passing reasons are the errors a start returns from the system's state rather than from the command: EFAULT (the measured one),
// EAGAIN (no process slot or thread to spare), ENOMEM, and EINTR. A missing program (ENOENT), a refused one (EACCES) and the rest are
// the command's own and are returned at once. [`SPAWN_TRIES`] bounds the starts, [`SPAWN_PAUSE_MS`] the pause between them; both are
// GUESSes (`docs/process/audits/spawn-tries.md`).

use std::io::{self, Write as _};
use std::process::{Child, Command, Output, Stdio};
use std::time::Duration;

// Starts of one child, the first among them, before a passing failure is returned: a GUESS (`docs/process/audits/spawn-tries.md`).
pub const SPAWN_TRIES: usize = 3;
// The pause between two starts, in milliseconds: a GUESS (`docs/process/audits/spawn-tries.md`).
pub const SPAWN_PAUSE_MS: u64 = 50;

// GUARD_EDIT_OK: feature 477 T249 - a test-only count of the children started, the Stop's git spawns counted by it
#[cfg(any(test, feature = "test-env"))]
std::thread_local! {
    // GUARD_EDIT_OK: feature 477 T249 - the counter's process citation, check-process-idents red
    // The children [`spawn`] was asked to start on this thread (477 T249): a test counts a reader's processes by it, each test its
    // own thread, so tests running beside it never move its count.
    // PROCESS: NONE - a test-only counter, no process decision lies behind it.
    pub static SPAWNED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// Os codes a start returns from the system's state: EINTR, EAGAIN, ENOMEM, EFAULT (Linux's numbers).
const PASSING: [i32; 4] = [4, 11, 12, 14];

// Did a start fail for a passing reason ([`PASSING`])?
#[must_use]
pub fn passing(e: &io::Error) -> bool {
    e.raw_os_error().is_some_and(|c| PASSING.contains(&c))
}

// `start` asked up to `tries` times (at least once) while it fails for a passing reason, `pause` between: its first success, or its
// last error - which names the starts it took, where there was more than one.
//
// # Errors
//
// `start`'s error where it is not a passing one, or where `tries` passing failures came in a row.
pub fn retried<T>(
    tries: usize,
    pause: Duration,
    mut start: impl FnMut() -> io::Result<T>,
) -> io::Result<T> {
    let mut n = 1;
    loop {
        match start() {
            Err(e) if passing(&e) && n < tries => {
                std::thread::sleep(pause);
                n += 1;
            }
            Err(e) if n > 1 => {
                return Err(io::Error::new(e.kind(), format!("{e} (started {n} times)")))
            }
            done => return done,
        }
    }
}

// `cmd` started, a start that failed for a passing reason made again ([`SPAWN_TRIES`], [`SPAWN_PAUSE_MS`]).
//
// # Errors
//
// [`retried`]'s.
pub fn spawn(cmd: &mut Command) -> io::Result<Child> {
    // GUARD_EDIT_OK: feature 477 T249 - the test-only count of children started
    #[cfg(any(test, feature = "test-env"))]
    SPAWNED.with(|n| n.set(n.get() + 1));
    // GUARD_EDIT_OK: feature 502 T26 - adding an operation, the waiting tools' freed memory given back
    // its caller waits on it next, some for minutes: what this process freed is given back first
    crate::arena::settle_often();
    retried(SPAWN_TRIES, Duration::from_millis(SPAWN_PAUSE_MS), || {
        cmd.spawn()
    })
}

// `cmd`'s `output()` with its start retried ([`spawn`]): stdin `/dev/null`, stdout and stderr captured, as `output()` sets them.
//
// # Errors
//
// The start's ([`retried`]), or the wait's, which is never retried: the child ran.
pub fn output(cmd: &mut Command) -> io::Result<Output> {
    if let Some(given) = answered(cmd, "") {
        return Ok(given);
    }
    // a test's repository in memory answers here as it does through `tool` (498 T05): the lookup of a feature asks its listing so
    #[cfg(any(test, feature = "test-env"))]
    if let Some(given) = crate::testkit::git::output(cmd) {
        return Ok(given);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    spawn(cmd)?.wait_with_output()
}

// GUARD_EDIT_OK: feature 491 T36 - the step two readers each held a copy of, made one
// `cmd`'s output with `input` on its stdin, its start retried ([`spawn`]): stdout captured, stderr dropped. The input is written
// from its own thread: a reply larger than the pipe would otherwise stop the child while the input is still being written.
//
// # Errors
//
// [`output`]'s.
pub fn fed(cmd: &mut Command, input: String) -> io::Result<Output> {
    if let Some(given) = answered(cmd, &input) {
        return Ok(given);
    }
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = spawn(cmd)?;
    let writer = child.stdin.take().map(|mut stdin| {
        std::thread::spawn(move || {
            let _ = stdin.write_all(input.as_bytes());
        })
    });
    let done = child.wait_with_output();
    let _ = writer.map(std::thread::JoinHandle::join);
    done
}

// A CHILD'S OUTPUT GIVEN AS A VALUE (feature 491 T36): what answers a command, unstarted, and the text on its stdin - what it would
// have printed, or none where it is to be started all the same.
pub type Answers = dyn Fn(&Command, &str) -> Option<Output>;

std::thread_local! {
    // The answers given on this thread; none in every run but a test's ([`answering`]).
    // PROCESS: NONE - a test's seam, no process decision lies behind it.
    static ANSWERS: std::cell::RefCell<Option<std::rc::Rc<Answers>>> = const { std::cell::RefCell::new(None) };
}

// `answers` given on this thread from here on (none: every child is started); what was given before, for its giver to put back.
// WHY HERE: one verb over the builders' pool reads `git` in several crates, each through [`output`] or [`fed`], and asks its locks through
// `crate::tool::flock`, so a test that describes the repository gives them all their values at this one place.
pub fn answering(answers: Option<std::rc::Rc<Answers>>) -> Option<std::rc::Rc<Answers>> {
    ANSWERS.with(|a| a.replace(answers))
}

// What this thread was given for `cmd` with `input` on its stdin, if anything.
pub(crate) fn answered(cmd: &Command, input: &str) -> Option<Output> {
    let given = ANSWERS.with(|a| a.borrow().clone())?;
    given(cmd, input)
}

#[cfg(test)]
mod tests;
