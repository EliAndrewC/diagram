// The memory limit's change that comes each day, which is no news to the GM.

// The change made each night and undone each morning, by the GM's clock: the hour, and the GiB it goes from and to. Seen on 2026-12-24, 12-25
// and 12-26 (the lane's log, `why` of [`super::WHY`]), 28 to 43 seconds past the hour but once, 46 minutes past.
// PROCESS: `COORDINATOR_KEPT_AWAKE.woken_only_to_act`
const DAILY: [(i64, u64, u64); 2] = [(1, 10, 12), (6, 12, 10)];

// Whether the change from `was` to `now` at `at` is the day's own ([`DAILY`]). The clock read here is the GM's standard time all year, so
// under daylight time the hour before is the one.
pub(super) fn is(at: u64, was: u64, now: u64) -> bool {
    let local = i64::try_from(at).unwrap_or(0) + karo_os::iso::gm_utc_offset_hours() * 3600;
    let hour = local.div_euclid(3600).rem_euclid(24);
    DAILY
        .iter()
        .any(|&(h, from, to)| (h - 1..=h).contains(&hour) && (was, now) == (from << 30, to << 30))
}

#[cfg(test)]
mod tests;
