// THE STATUS LINE'S QUEUED COUNT, KEPT. The tasks queued for a builder ([`super::queued`]) are found by ranking every feature's work with
// no run list standing: 260 of the 420 MB a refresh of the line held, and most of its processor time (2026-12-24). A ranking is made
// again whenever a file it reads moved ([`super::kept`]), and the lane's logs move every few seconds, so nearly every refresh ranked. The
// count itself moves by a task or two in minutes. So whoever ranks (the pool-idle Stop, the lane's runner, the status line) writes it to
// [`FILE`], and the line shows it while it is no older than [`COUNT_KEPT_S`]. Only the line reads it: a handout asks the ranking.

use std::path::Path;

use super::Ranking;
use l7r_lane::lane_wake::Reading;
use l7r_lane::pool_hold;

// The kept count under the git common directory: `<seconds since the epoch> <count> <the run list's time, or ->`.
pub const FILE: &str = "l7r-cache/queued-count";

// How old a kept count the status line still shows, in seconds. A GUESS, a knob: the count feeds one number of the line and the
// watchdog's word of a queue grown by a third in half an hour, and a refresh each ten seconds would else rank six times a minute.
// PROCESS: GUESS
pub const COUNT_KEPT_S: f64 = 300.0;

// The run list's time under `common`, which a kept count is of: another list, or none, is counted afresh.
fn list(common: &Path) -> String {
    pool_hold::run::read(common).map_or_else(|| "-".to_owned(), |r| r.utc)
}

// The count kept under `common`, where it is of the run list standing and no older than [`COUNT_KEPT_S`] at `now`.
pub(super) fn read(common: &Path, now: f64) -> Option<usize> {
    let text = std::fs::read_to_string(common.join(FILE)).ok()?;
    let mut parts = text.trim_end().splitn(3, ' ');
    let at: f64 = parts.next()?.parse().ok()?;
    let count = parts.next()?.parse().ok()?;
    let young = (0.0..=COUNT_KEPT_S).contains(&(now - at));
    (young && parts.next()? == list(common)).then_some(count)
}

// `count` kept under `common` as made at `now`, through a scratch file and a rename; a write that fails keeps nothing. The time is cut to
// its whole second, never rounded up: a count of a second still to come reads as no count.
pub(super) fn write(common: &Path, count: usize, now: f64) {
    let file = common.join(FILE);
    let scratch = file.with_extension(format!("{}.tmp", std::process::id()));
    let _ = std::fs::create_dir_all(common.join(l7r_base::kept_file::CACHE))
        .and_then(|()| {
            std::fs::write(
                &scratch,
                format!("{} {count} {}\n", now.floor(), list(common)),
            )
        })
        .and_then(|()| std::fs::rename(&scratch, &file));
}

// The ranking `r` just made: its count kept under `common` where no run list stands, since one counts by its own rule.
pub fn ranked(common: &Path, r: &Ranking) {
    if pool_hold::run::read(common).is_none() {
        write(common, super::queued::of(r).len(), l7r_base::iso::now());
    }
}

// How many tasks wait for a builder over the clone `clone`, for the status line: the count kept, else made ([`super::queued::queued`])
// over the logs' reading `logs` and kept.
#[must_use]
pub fn queued(clone: &Path, logs: &Reading) -> usize {
    let common = logs.common();
    if let Some(n) = read(common, l7r_base::iso::now()) {
        return n;
    }
    let n = super::queued::queued(clone, logs).len();
    write(common, n, l7r_base::iso::now());
    n
}
