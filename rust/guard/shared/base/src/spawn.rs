// A child started again where its start failed for a passing reason: under heavy load the system can refuse a start that it grants
// a moment later. A start that failed leaves no child behind, so starting it again repeats nothing. An error after the start
// (reading its output, waiting for it) is never retried here, since the child ran, and a `git commit` asked twice is not the same
// as once.
//
// The passing reasons are the errors a start returns from the system's state rather than from the command: EFAULT (seen under
// load), EAGAIN (no process slot or thread to spare), ENOMEM, and EINTR. A missing program (ENOENT), a refused one (EACCES) and the
// rest are the command's own and are returned at once. [`SPAWN_TRIES`] bounds the starts, [`SPAWN_PAUSE_MS`] the pause between
// them; both are GUESSes (`docs/process/audits/spawn-tries.md`).

use std::io::{self, Write as _};
use std::process::{Child, Command, Output, Stdio};
use std::time::Duration;

// Starts of one child, the first among them, before a passing failure is returned: a GUESS (`docs/process/audits/spawn-tries.md`).
pub const SPAWN_TRIES: usize = 3;
// The pause between two starts, in milliseconds: a GUESS (`docs/process/audits/spawn-tries.md`).
pub const SPAWN_PAUSE_MS: u64 = 50;

#[cfg(any(test, feature = "test-env"))]
std::thread_local! {
    // The children [`spawn`] was asked to start on this thread: a test counts a reader's processes by it, each test its own thread,
    // so tests running beside it never move its count.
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
    #[cfg(any(test, feature = "test-env"))]
    SPAWNED.with(|n| n.set(n.get() + 1));
    // the caller waits on the child next, some callers for minutes, so what this process has freed is given back first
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
    started(cmd)?.ended()
}

// A command [`started`]: its child running, or the answer given in place of one ([`answering`]).
pub enum Started {
    Running(Child),
    Given(Output),
}

impl Started {
    // What the command printed and its exit, its child waited for.
    //
    // # Errors
    //
    // The wait's.
    pub fn ended(self) -> io::Result<Output> {
        match self {
            Self::Running(child) => child.wait_with_output(),
            Self::Given(output) => Ok(output),
        }
    }
}

// `cmd` started as [`output`] starts it and not waited for, so that a caller runs several side by side.
//
// # Errors
//
// The start's ([`retried`]).
pub fn started(cmd: &mut Command) -> io::Result<Started> {
    if let Some(given) = given(cmd, "") {
        return Ok(Started::Given(given));
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    spawn(cmd).map(Started::Running)
}

// `cmd`'s output with `input` on its stdin, its start retried ([`spawn`]): stdout captured, stderr dropped. The input is written
// from its own thread: a reply larger than the pipe would otherwise stop the child while the input is still being written.
//
// # Errors
//
// [`output`]'s.
pub fn fed(cmd: &mut Command, input: String) -> io::Result<Output> {
    piped(cmd, input.into_bytes(), Stdio::null())
}

// [`fed`] with an input that may be no text, and stderr captured too.
//
// # Errors
//
// [`output`]'s.
pub fn fed_bytes(cmd: &mut Command, input: Vec<u8>) -> io::Result<Output> {
    piped(cmd, input, Stdio::piped())
}

fn piped(cmd: &mut Command, input: Vec<u8>, stderr: Stdio) -> io::Result<Output> {
    if let Some(given) = given(cmd, &String::from_utf8_lossy(&input)) {
        return Ok(given);
    }
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(stderr);
    let mut child = spawn(cmd)?;
    let writer = child.stdin.take().map(|mut stdin| {
        std::thread::spawn(move || {
            let _ = stdin.write_all(&input);
        })
    });
    let done = child.wait_with_output();
    let _ = writer.map(std::thread::JoinHandle::join);
    done
}

// What answers a command in place of a started child: given the command and the text on its stdin, what it would have printed, or
// none where it is to be started all the same.
pub type Answers = dyn Fn(&Command, &str) -> Option<Output>;

std::thread_local! {
    // The answers given on this thread; none in every run but a test's ([`answering`]).
    // PROCESS: NONE - a test's seam, no process decision lies behind it.
    static ANSWERS: std::cell::RefCell<Option<std::rc::Rc<Answers>>> = const { std::cell::RefCell::new(None) };
}

// `answers` given on this thread from here on (none: every child is started); what was given before is returned, for its giver to
// put back. It stands here because one verb over the builders' pool reads `git` in several crates, each through [`output`] or
// [`fed`], and asks its locks through `crate::tool::flock`, so a test that describes the repository gives them all their values at
// this one place.
pub fn answering(answers: Option<std::rc::Rc<Answers>>) -> Option<std::rc::Rc<Answers>> {
    ANSWERS.with(|a| a.replace(answers))
}

// What this thread answers in place of `cmd` started with `input` on its stdin: what it was given ([`answering`]), else a test's
// repository in memory, which answers here as it does through `crate::tool`. None: it is to be started. A caller that starts its own
// child, for a limit of its own, asks this first.
#[must_use]
pub fn given(cmd: &Command, input: &str) -> Option<Output> {
    let told = answered(cmd, input);
    #[cfg(any(test, feature = "testkit"))]
    let told = told.or_else(|| crate::testkit::git::output(cmd, input));
    told
}

// What this thread was given for `cmd` with `input` on its stdin, if anything: also for a caller that starts its child itself.
#[must_use]
pub fn answered(cmd: &Command, input: &str) -> Option<Output> {
    let given = ANSWERS.with(|a| a.borrow().clone())?;
    given(cmd, input)
}

#[cfg(test)]
mod tests;
