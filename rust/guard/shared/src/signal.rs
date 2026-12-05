//! ONE GUARD EVERY SIGNAL SENDS THROUGH (468 T190): a target is a process above 1 or the process group of one, sent by kill(2)
//! itself, never a started `kill` program; anything else is sent nothing and said once on standard error. WHY: on 2026-12-05 at
//! 14:04:14Z and 14:08:04Z a test of 468 T189 handed the pre-warm's group kill 4294967295, which procps-ng 4.0.4's `/bin/kill` read
//! as -1, and kill(-1, SIGKILL) ended every process in the container, twice (host journal: the container died, no OOM). Before it
//! 468 T188's lane stop sent kill(-first) for the first pid of a list: a 1 there is kill(-1), a 0 the sender's own group. The pid
//! arrives as a `u32` (what std's `Child::id` and `/proc` give), so no wrap through `i32` reaches kill(2): 0, 1 and any pid past
//! `i32::MAX` are refused (0 is the sender's own group, 1 is init and group 1 init's, -1 every process). A `kill` program is also
//! never started, as 468 T188 found: it cannot start at the container's `pids.max` (2,048) and then fails without a word.
//!
//! The module's one use of `unsafe`: `kill(2)` from the C library std already links, there being no safe form of it in std.
// GUARD_EDIT_OK: feature 468 T190 - adding an operation, the one signal guard every kill(2) site shares

use std::sync::Mutex;

/// `SIGTERM` (Linux's number).
pub const SIGTERM: i32 = 15;
/// `SIGKILL` (Linux's number).
pub const SIGKILL: i32 = 9;

/// Where a signal goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// One process, by its pid.
    Process(u32),
    /// The process group a process leads, by its pid.
    Group(u32),
}

/// The refusals already said, so each is said once a process.
static SAID: Mutex<Vec<(Target, i32)>> = Mutex::new(Vec::new());

extern "C" {
    fn kill(pid: i32, sig: i32) -> i32;
}

/// kill(2)'s pid argument for `target`: the pid, or its negative for a group; none where it is 0, 1 or past `i32::MAX`.
#[must_use]
pub fn arg(target: Target) -> Option<i32> {
    match target {
        Target::Process(p) => i32::try_from(p).ok().filter(|p| *p > 1),
        Target::Group(g) => i32::try_from(g).ok().filter(|g| *g > 1).map(|g| -g),
    }
}

/// `sig` sent to `target` by kill(2): true where it was sent. A refused target ([`arg`]) is sent nothing and said once; a target
/// gone (ESRCH) is false, nothing said.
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

/// [`send`] to each of `targets`, every one tried.
pub fn send_all(targets: &[Target], sig: i32) {
    for t in targets {
        send(*t, sig);
    }
}

/// The refusal's line for `target` and `sig`, the first time this process refuses that pair; none after.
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
