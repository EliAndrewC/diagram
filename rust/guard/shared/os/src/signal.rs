// The one guard that a signal is sent through: a target is a process above 1 or the process group of one; anything else is sent
// nothing and said once on standard error. To kill(2), 0 is the sender's own group, 1 is init and -1 every process, and a group is
// given as its negative, so a group of 1 would be every process: one bad pid can end the whole container. The pid arrives as a
// `u32` (what std's `Child::id` and `/proc` give), and one past `i32::MAX` is refused, so none wraps to a negative number.
//
// The signal is sent by kill(2) itself, never by a started `kill` program: that parses the number once more (procps-ng's
// `/bin/kill` reads 4294967295 as -1), and at the container's `pids.max` it cannot start, and then fails without a word.
//
// The module's uses of `unsafe`: `kill(2)` and `signal(2)` from the C library std already links, there being no safe form of
// either in std.

use std::os::unix::process::CommandExt as _;
use std::process::Command;
use std::sync::Mutex;

// `SIGTERM` (Linux's number).
pub const SIGTERM: i32 = 15;
// `SIGKILL` (Linux's number).
pub const SIGKILL: i32 = 9;

// Where a signal goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    // One process, by its pid.
    Process(u32),
    // The process group a process leads, by its pid.
    Group(u32),
}

// The refusals already said, so each is said once a process.
static SAID: Mutex<Vec<(Target, i32)>> = Mutex::new(Vec::new());

extern "C" {
    fn kill(pid: i32, sig: i32) -> i32;
    fn signal(signum: i32, handler: usize) -> usize;
}

// `SIGPIPE` (Linux's number), and `SIG_IGN`, the disposition that ignores a signal.
// PROCESS: NONE - Linux's number.
const SIGPIPE: i32 = 13;
// PROCESS: NONE - `SIG_IGN`, as signal(2) takes it.
const IGNORE: usize = 1;

// This process replaced by `c`'s program, `exec(3)`: it returns only where that failed. The one way the tools `exec`: std sets
// SIGPIPE to its default for the new program and leaves it so where the `exec` fails, and this process's next write to a closed
// pipe would end it with no word. It is put back as it was.
pub fn exec(c: &mut Command) -> std::io::Error {
    // SAFETY: signal(2) on SIGPIPE with `SIG_IGN` and then with the disposition it gave back, neither a handler of ours
    let before = unsafe {
        let before = signal(SIGPIPE, IGNORE);
        signal(SIGPIPE, before);
        before
    };
    let failed = c.exec();
    // SAFETY: as above
    unsafe { signal(SIGPIPE, before) };
    failed
}

// kill(2)'s pid argument for `target`: the pid, or its negative for a group; none where it is 0, 1 or past `i32::MAX`.
#[must_use]
pub fn arg(target: Target) -> Option<i32> {
    match target {
        Target::Process(p) => i32::try_from(p).ok().filter(|p| *p > 1),
        Target::Group(g) => i32::try_from(g).ok().filter(|g| *g > 1).map(|g| -g),
    }
}

// `sig` sent to `target` by kill(2): true where it was sent. A refused target ([`arg`]) is sent nothing and said once; a target
// gone (ESRCH) is false, nothing said.
#[expect(
    clippy::must_use_candidate,
    reason = "senders mostly send for the effect alone"
)]
pub fn send(target: Target, sig: i32) -> bool {
    let Some(pid) = arg(target) else {
        if let Some(line) = first_refusal(target, sig) {
            eprintln!("{line}");
        }
        return false;
    };
    // SAFETY: kill(2) only sends a signal, here to a pid above 1 or a group below -1, which `arg` holds it to
    unsafe { kill(pid, sig) == 0 }
}

// [`send`] to each of `targets`, every one tried.
pub fn send_all(targets: &[Target], sig: i32) {
    for t in targets {
        send(*t, sig);
    }
}

// The refusal's line for `target` and `sig`, the first time this process refuses that pair; none after.
fn first_refusal(target: Target, sig: i32) -> Option<String> {
    let mut said = SAID
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if said.contains(&(target, sig)) {
        return None;
    }
    said.push((target, sig));
    let (kind, pid) = match target {
        Target::Process(p) => ("process", p),
        Target::Group(g) => ("process group", g),
    };
    Some(format!(
        "signal: {sig} to {kind} {pid} not sent - a target must be a pid from 2 to {} (0 is the sender's own group, 1 init, -1 every \
         process; 468 T190)",
        i32::MAX
    ))
}

#[cfg(test)]
mod tests;
