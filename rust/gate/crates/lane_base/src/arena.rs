// THE RUNNER'S MALLOC ARENAS BOUNDED (477 T732; T730's record, docs/records/measurements/2026-12-17/477-t730-runner-memory/):
// the lane runner held 847 MB resident, 721 MB of it eleven glibc per-thread arena heaps of 64 MB each - every poll the step and
// the run list's sweep (`lane_dispatch/src/dispatch/run.rs`'s `beside`) each parse whole logs, each thread in an arena of its own, and an arena's
// freed memory stays resident at its high-water mark. The same reads on one thread (`make lane`) peak at 218 MB. So the runner
// caps its arenas at [`ARENA_MAX`] before its sweep's thread ([`cap`], `lane_dispatch/src/dispatch/run.rs`'s `with_beside`), and gives freed
// memory back to the system after each step (`lane_batch/src/run.rs`'s `step`) and each sweep ([`trim`]).

// The arenas the runner's threads share: the main arena and one more, so the step and the sweep each keep a lock of their own
// (GUESS knob: T730 measured 1 and 2 alike on one thread, 215 and 218 MB; 2 kept for the two busy threads).
// PROCESS: NONE
pub const ARENA_MAX: i32 = 2;

// glibc's `mallopt` parameter for the arenas' cap (`malloc.h`).
// PROCESS: NONE
const M_ARENA_MAX: i32 = -8;

extern "C" {
    fn mallopt(param: i32, value: i32) -> i32;
    fn malloc_trim(pad: usize) -> i32;
}

// The process's malloc arenas capped at [`ARENA_MAX`] for every arena made from now on: true where glibc took it.
#[expect(
    clippy::must_use_candidate,
    reason = "called for its effect, what glibc answered of no use to its caller"
)]
pub fn cap() -> bool {
    // SAFETY: M_ARENA_MAX sets one of malloc's tunables, read only when a thread next asks for an arena
    unsafe { mallopt(M_ARENA_MAX, ARENA_MAX) == 1 }
}

// Every arena's free memory past its in-use top given back to the system: true where some was.
#[expect(
    clippy::must_use_candidate,
    reason = "called for its effect, what glibc answered of no use to its caller"
)]
pub fn trim() -> bool {
    // SAFETY: malloc_trim only releases free pages, under each arena's own lock
    unsafe { malloc_trim(0) == 1 }
}

#[cfg(test)]
mod tests;
