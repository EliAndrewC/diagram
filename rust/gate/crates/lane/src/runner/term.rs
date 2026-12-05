//! A TERM ENDS THE RUNNER WHOLE (464 T89): a plain `kill <pid>` of the lane's runner (the session at 01:27Z on 2026-11-30, `kill
//! 1387051`) ended the runner alone and left its `make land` gate running in the lane's tree, which the next runner reset under.
//! `make lane-stop NOW=1` signals the runner's whole process group; a TERM to the runner's pid alone now does the same: the runner,
//! which `setsid` made its group's leader, ignores TERM from there and sends it to its own group - its `make land` (whose landing
//! stops its own gates and cohort on TERM, `l7r_gate_land`'s `stop.rs`) and every other child - then exits as the TERM would (143).
//! A runner that leads no group (one run by hand from a shell) signals nothing more: its group is the shell's.
//!
//! The catch is the guard's one INT and TERM handler (`l7r_shared::tempdir::before_exit`), as the landing's is, so a `TempDir` the
//! runner makes later does not replace it. A KILL is caught by nothing: a `kill -9` of the runner still leaves its gate, which is
//! why `kill` of a runner is refused by the Bash guard naming `make lane-stop NOW=1`.
//!
//! The group is sent TERM by its id through `l7r_shared::signal` (468 T190), never kill(0): a runner that is pid 1 or leads group 1
//! sends nothing.
//!
//! The module's one use of `unsafe`: `signal(2)` and `getpgrp(2)` from the C library std already links, there being no
//! safe form of them in std.

const SIGTERM: i32 = 15;
/// `SIG_IGN`.
const IGNORE: usize = 1;

extern "C" {
    fn signal(signum: i32, handler: usize) -> usize;
    fn getpgrp() -> i32;
}

/// TERM caught for the rest of the runner's process: on it, the runner's whole group ended ([`stopped`]).
pub(super) fn catch() {
    l7r_shared::tempdir::before_exit(stopped);
}

/// Is a `signum` to the process `pid` of the group `pgrp` passed on to the whole group? Only a TERM, and only where the process
/// leads its group (the runner `setsid` started): another's group - a shell's, a test harness's - is never signalled.
fn whole(signum: i32, pgrp: i32, pid: u32) -> bool {
    signum == SIGTERM && i32::try_from(pid).is_ok_and(|p| p == pgrp)
}

/// On TERM, where the runner leads its group: TERM ignored from here, then sent to the group (by its id, the caller's own); the
/// guard's handler then exits 143.
fn stopped(signum: i32) {
    // SAFETY: getpgrp(2) only reads the caller's process group id
    let pgrp = unsafe { getpgrp() };
    if !whole(signum, pgrp, std::process::id()) {
        return;
    }
    // SAFETY: ignoring a signal installs no handler
    unsafe {
        signal(SIGTERM, IGNORE);
    }
    l7r_shared::signal::send(
        l7r_shared::signal::Target::Group(std::process::id()),
        SIGTERM,
    );
}

#[cfg(test)]
mod tests;
