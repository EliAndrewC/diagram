// The host as the wait and the watchdog read it: the clock, a sleep, and the `/proc` the processes are read from. Every reader of this
// crate asks here, so a test of a whole command describes all of it in one place ([`described`]): its thread's sleeps then return at once
// and move the clock on, and its processes are the ones it wrote.

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

// The seconds since the epoch.
pub fn now() -> f64 {
    let real = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64();
    #[cfg(test)]
    let real = real + described::slept();
    real
}

// A sleep of `s` seconds, none below zero. The memory a poll freed is given back first: glibc keeps it otherwise, and the watchdog slept
// on over 400 MB of it.
pub fn sleep(s: f64) {
    l7r_base::arena::settle();
    let s = s.max(0.0);
    #[cfg(test)]
    if described::sleeps(s) {
        return;
    }
    std::thread::sleep(Duration::from_secs_f64(s));
}

// The directory the processes are read from.
pub fn proc() -> PathBuf {
    #[cfg(test)]
    if let Some(described) = described::proc() {
        return described;
    }
    PathBuf::from("/proc")
}

#[cfg(test)]
pub mod described;
