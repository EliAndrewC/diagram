// How long the machine was suspended during a step. The wall clock runs on through a suspend and the monotonic one (`Instant`) stands
// still, so the difference of the two over a step is the time in which nothing at all ran. WHY: on 2026-12-27 a test build's line said
// 2,797 s from 19:40:30Z to 20:27:07Z where the laptop had slept, and it was read as a build that hung (S2204).

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

// A difference under this is the wall clock being set right, not a suspend.
// PROCESS: GUESS - well over a clock's correction; the suspends that matter to a step's time are minutes long
const LEAST: Duration = Duration::from_secs(10);

// Both clocks at the start of each step that asked for them, by the wall clock's.
static STARTS: Mutex<Vec<(SystemTime, Instant)>> = Mutex::new(Vec::new());

// A step's start, for `phase_row`'s span: `SystemTime::now()`, with the monotonic clock and the processor time (`karo_os::cpu`) read
// beside it.
#[must_use]
pub fn began() -> SystemTime {
    let (wall, awake) = (karo_os::cpu::began(), Instant::now());
    let mut starts = STARTS.lock().unwrap_or_else(PoisonError::into_inner);
    starts.push((wall, awake));
    wall
}

// The whole seconds slept between a start [`began`] gave and `to`; none where the machine was awake, or the start is not one of its own.
pub(super) fn during((from, to): (SystemTime, SystemTime)) -> Option<u64> {
    let starts = STARTS.lock().unwrap_or_else(PoisonError::into_inner);
    let (_, awake) = starts.iter().rev().find(|(wall, _)| *wall == from)?;
    slept(to.duration_since(from).ok()?, awake.elapsed())
}

// What a step of `wall` by the wall clock slept, `awake` by the monotonic one.
fn slept(wall: Duration, awake: Duration) -> Option<u64> {
    let gone = wall.saturating_sub(awake);
    (gone >= LEAST).then_some(gone.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches a suspend read as work, and a clock set right by a few seconds, or a step awake throughout, read as a suspend.
    #[test]
    fn the_time_the_monotonic_clock_did_not_count_was_slept() {
        let s = Duration::from_secs;
        // the build of 2026-12-27, which worked for some 7 s
        assert_eq!(slept(s(2797), s(7)), Some(2790));
        assert_eq!(slept(s(2797), s(2797)), None);
        assert_eq!(slept(s(20), s(11)), None);
        assert_eq!(slept(s(20), s(10)), Some(10));
        assert_eq!(slept(s(5), s(6)), None);
    }

    // Catches a start matched to another step's clock, and one that no clock was read for given a figure.
    #[test]
    fn a_step_is_measured_from_its_own_start() {
        let from = began();
        let hour = Duration::from_secs(3600);
        let told = during((from, from + hour)).unwrap();
        assert!((3500..=3600).contains(&told), "{told}");
        assert_eq!(during((from, SystemTime::now())), None);
        assert_eq!(during((from - hour, from + hour)), None);
        assert_eq!(during((from, from - hour)), None);
    }
}
