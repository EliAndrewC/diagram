// PROCESS: `COORDINATOR_KEPT_AWAKE`
//
// A WATCHDOG THE STOP IS STARTING COUNTS AS ONE RUNNING (477 T560). The `Stop` runs its entries side by side: the pool-idle check
// (`l7r-hook Stop`) and the watchdog's restart (`l7r-hook Watchdog`, `autostart.rs`, 477 T515), which takes the watchdog's lock
// only after its launcher, the pool registry's read and `l7r-gate.sh`'s start. So the check could read the lock before the restart
// took it and hold the stop with "no watchdog of this clone runs", though this same turn end was starting one. Where the lock is
// free but a starter of the clone's watchdog lives - the restart's `--watchdog-start`, `l7r-gate lane watchdog` (or its
// `l7r-gate.sh` launcher) or `make watchdog`, its working directory in the clone - the check waits for the lock, up to
// [`START_WAIT_S`] (none since 477 T648: a live starter counts at once), and ends the wait at once when no starter is left. A starter that ends without the lock (refused, killed, a
// gate that could not be run) leaves the hold as before. A STARTER ALIVE AT THE BOUND COUNTS (477 T614): its pid alive and of the
// clone, it is the watchdog being started, so `make watchdog` by hand would be refused once it takes the lock - the hold asks for
// a watchdog only where none runs or is starting. WHY of T614: the Stop's restart, slowed by the build-slot wait, took the lock at
// 10:30:29Z and 10:52:02Z on 2026-12-16, after the check's 10 s had held the stop three times (10:28:30Z, 10:29:01Z, 10:51:28Z),
// and the session's `make watchdog` at 10:52:13Z was refused as a second. WHY: twice on 2026-12-15 (~09:0xZ before lane-491, ~10:0xZ before
// lane-494), the stop after the watchdog's wake was held with "no watchdog of this clone runs" while a batch was open, and the
// session started the watchdog by hand.
// GUARD_EDIT_OK: feature 477 T560 - adding an operation: the pool-idle hold waits for the watchdog the Stop's own entry is starting

use std::path::Path;
use std::time::{Duration, Instant};

use super::process;
use l7r_base::names::is_gate;
use l7r_guard_run_state::guards::stall_watchdog_hooks::pass;
use l7r_lane::lane_wake;

// GUARD_EDIT_OK: 477 T648 - fixing a slow Stop: the turn end reads a live starter at once, no decision changed but a lockless one's
// PROCESS: NONE - The longest the turn end's check waits for a starting watchdog's lock, in seconds: none (477 T648). A starter alive
// at the bound counts (T614), so the wait changed only the answer for a starter that ended without the lock inside it - refused as a
// second (one runs, and the next Stop passes it by its lock), killed, or a gate that could not run, each the restart's own entry's
// to report - and it cost the Stop up to 10 s: 21 coordinator Stops at 10.1-10.2 s in stop-timing.tsv to 2026-12-17T00:01Z, against
// the GM's one second for the Stop's non-LLM work (477 request.md, 2026-12-16). `watched` keeps its bound for a caller that waits.
pub(super) const START_WAIT_S: f64 = 0.0;

// PROCESS: NONE - How often the wait reads the lock and `/proc` again: a polling interval, UNRESEARCHED.
const POLL: Duration = Duration::from_millis(50);

// Is `argv` (its trailing NUL's empty word kept or not) a start of the watchdog: the restart's `l7r-hook Watchdog` (before its exec) or
// `--watchdog-start` (the guard or its `l7r-guard.sh` launcher), `l7r-gate lane watchdog` or its `l7r-gate.sh` launcher, or `make watchdog`?
pub(super) fn starts_watchdog(argv: &[String]) -> bool {
    let gate = |w: &String| {
        let name = w.rsplit('/').next().unwrap_or("");
        is_gate(w) || name == "l7r-gate.sh"
    };
    let hook = |w: &[String]| w[0].rsplit('/').next() == Some("l7r-hook") && w[1] == "Watchdog";
    argv.iter().any(|w| w == "--watchdog-start")
        || argv.windows(2).any(hook)
        || argv
            .windows(3)
            .any(|w| gate(&w[0]) && w[1] == "lane" && w[2] == "watchdog")
        || pass::watchdog_make(argv)
}

// GUARD_EDIT_OK: feature 477 T614 - fixing a guard that fires on correct work: a starter alive at the bound counts as the watchdog
// Whether the clone's watchdog runs (its lock under `common` held), comes to within `wait` seconds while a starter of it lives in
// `clone` (`/proc` at `proc`), or a starter still lives at the bound (477 T614).
pub(super) fn watched(common: &Path, clone: &Path, proc: &Path, wait: f64) -> bool {
    let until = Instant::now() + Duration::from_secs_f64(wait);
    loop {
        // 502 T36: a stand-in of the stall watchdog's wakes no one
        if lane_wake::watchdog::attended(common) {
            return true;
        }
        let starting = process(proc, clone, &starts_watchdog).is_some();
        if Instant::now() >= until || !starting {
            return starting;
        }
        std::thread::sleep(POLL);
    }
}

#[cfg(test)]
mod tests;
