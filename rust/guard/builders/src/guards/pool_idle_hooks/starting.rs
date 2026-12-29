// PROCESS: `COORDINATOR_KEPT_AWAKE`
//
// A WATCHDOG THE STOP IS STARTING COUNTS AS ONE RUNNING. The `Stop` runs its entries side by side: the pool-idle check
// (`karo-hook Stop`) and the watchdog's restart (`karo-hook Watchdog`, `autostart.rs`), which takes the watchdog's lock only after
// its launcher, the read of the pool registry and the start of `karo-gate.sh`. So the check can read the lock before the restart
// takes it. It would then hold the stop with "no watchdog of this clone runs" while this same turn end was starting one, and the
// session's own `make watchdog` would be refused as a second.
//
// So where the lock is free but a starter of the clone's watchdog lives, the starter counts. A starter is the restart's
// `--watchdog-start`, `karo-gate lane watchdog` (or its `karo-gate.sh` launcher) or `make watchdog`, its working directory in the
// clone. One that ends without the lock - refused, killed, or a gate that could not be run - counts no more.

use std::path::Path;
use std::time::{Duration, Instant};

use super::process;
use karo_guard_run_state::guards::stall_watchdog_hooks::pass;
use karo_lane::lane_wake;
use karo_text::names::is_gate;

// PROCESS: NONE - The longest the turn end's check waits for a starting watchdog's lock, in seconds: none. A starter alive at the
// bound counts anyway, so a wait would change the answer only for a starter that ends without the lock inside it, which the
// restart's own entry reports, and it would cost every such Stop its seconds. [`watched`] keeps its bound for a caller that
// waits.
pub(super) const START_WAIT_S: f64 = 0.0;

// PROCESS: NONE - How often the wait reads the lock and `/proc` again: a polling interval, UNRESEARCHED.
const POLL: Duration = Duration::from_millis(50);

// The clock a wait reads and the pause it makes between two looks: the real ones ([`REAL`]), or a test's.
#[derive(Clone, Copy)]
pub(super) struct Clock<'a> {
    pub now: &'a dyn Fn() -> Instant,
    pub pause: &'a dyn Fn(Duration),
}

pub(super) const REAL: Clock<'static> = Clock {
    now: &Instant::now,
    pause: &std::thread::sleep,
};

// Whether `argv` is a start of the watchdog: the restart's `karo-hook Watchdog`, which lives while what it started does, or
// `--watchdog-start` (the guard, or the `karo-kept.sh` or `karo-guard.sh` that starts it), `karo-gate lane watchdog` or its `karo-gate.sh` launcher, or `make watchdog`. An empty last
// word, which the NUL that ends a `cmdline` leaves, changes nothing.
pub(super) fn starts_watchdog(argv: &[String]) -> bool {
    let gate = |w: &String| {
        let name = w.rsplit('/').next().unwrap_or("");
        is_gate(w) || name == "karo-gate.sh"
    };
    let hook = |w: &[String]| w[0].rsplit('/').next() == Some("karo-hook") && w[1] == "Watchdog";
    argv.iter().any(|w| w == "--watchdog-start")
        || argv.windows(2).any(hook)
        || argv
            .windows(3)
            .any(|w| gate(&w[0]) && w[1] == "lane" && w[2] == "watchdog")
        || pass::watchdog_make(argv)
}

// Whether the clone's watchdog runs (its lock under `common` held), comes to within `wait` seconds while a starter of it lives in
// `clone` (`/proc` at `proc`), or has a starter still alive at the bound.
pub(super) fn watched(common: &Path, clone: &Path, proc: &Path, wait: f64, clock: Clock) -> bool {
    let until = (clock.now)() + Duration::from_secs_f64(wait);
    loop {
        // The stall watchdog's stand-in holds the lock too, but wakes no one, so it does not count.
        if lane_wake::watchdog::attended(common) {
            return true;
        }
        let starting = process(proc, clone, &starts_watchdog).is_some();
        if (clock.now)() >= until || !starting {
            return starting;
        }
        (clock.pause)(POLL);
    }
}

#[cfg(test)]
mod tests;
