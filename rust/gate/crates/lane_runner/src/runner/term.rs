// A TERM to the runner's pid alone ends the runner whole. A plain `kill <pid>` would otherwise end the runner and leave its `make
// land` running in the lane's tree, which the next runner resets under it. So the runner, which `setsid` made the leader of its
// process group, passes a TERM on to that group, ignoring its own copy, and then exits as the TERM would have ended it (143). `make
// land` stops its own gates on TERM in turn. A runner that leads no group, such as one run by hand from a shell, passes nothing on,
// because its group is the shell's.
//
// The TERM is caught through the one handler there is for INT and TERM (`l7r_base::tempdir::before_exit`): a handler of its own
// would be replaced as soon as the runner made a `TempDir`. Nothing catches a KILL, so `kill -9` of the runner still leaves its
// gate running; `make lane-stop NOW=1` ends both.
//
// `unsafe` is used here for `signal(2)` and `getpgrp(2)`, from the C library std already links, since std has no safe form of them.

const SIGTERM: i32 = 15;
// The value of `SIG_IGN`.
const IGNORE: usize = 1;

extern "C" {
    fn signal(signum: i32, handler: usize) -> usize;
    fn getpgrp() -> i32;
}

// From here on a TERM ends the runner's whole group ([`stopped`]).
pub(super) fn catch() {
    l7r_base::tempdir::before_exit(stopped);
}

// Whether a `signum` to the process `pid` of the group `pgrp` is passed on to the group: only a TERM, and only where the process
// leads the group. Another's group, a shell's or a test harness's, is never signaled.
fn whole(signum: i32, pgrp: i32, pid: u32) -> bool {
    signum == SIGTERM && i32::try_from(pid).is_ok_and(|p| p == pgrp)
}

// PROCESS: LANE_STOPPED_BY_COMMAND.term_ends_group
// Passes a TERM on to the group this process leads, ignored here from then on. The handler that calls this then exits 143.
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
    l7r_base::signal::send(l7r_base::signal::Target::Group(std::process::id()), SIGTERM);
}

#[cfg(test)]
mod tests;
