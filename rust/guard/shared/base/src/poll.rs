// A test's wait for a thing another process or thread does (477 T679). WHY: tests' own poll loops (`while !done && now < deadline
// { sleep }`) left their sleep unreached when the thing was already done at the first look, a coverage red by timing alone - 4
// sites in lanes 481, 513 and 527 (477 T672, `docs/records/measurements/2026-12-16/477-t672-first-attempt-reds/results.md`).
// This one wait's own tests reach every line, so each caller is one line, covered whatever the timing.

use std::time::{Duration, Instant};

// Whether `done` answered true within `bound`: a look first, then a sleep of `every` before each look again; a zero bound looks
// once. RED FIRST (477 T679): its three tests failed 3 of 3 on a stand-in answering false.
pub fn until(bound: Duration, every: Duration, mut done: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + bound;
    loop {
        if done() {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        std::thread::sleep(every);
    }
}

#[cfg(test)]
mod tests;
