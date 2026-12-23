// THE RUNNER'S MALLOC ARENAS BOUNDED (477 T732; T730's record, docs/records/measurements/2026-12-17/477-t730-runner-memory/):
// the lane runner held 847 MB resident, 721 MB of it eleven glibc per-thread arena heaps of 64 MB each - every poll the step and
// the run list's sweep (`lane_dispatch/src/dispatch/run.rs`'s `beside`) each parse whole logs, each thread in an arena of its own, and an arena's
// freed memory stays resident at its high-water mark. The same reads on one thread (`make lane`) peak at 218 MB. So the runner
// caps its arenas at [`ARENA_MAX`] before its sweep's thread ([`cap`], `lane_dispatch/src/dispatch/run.rs`'s `with_beside`), and gives freed
// memory back to the system after each step (`lane_batch/src/run.rs`'s `step`) and each sweep ([`trim`]).
//
// A WAITING TOOL GIVES ITS MEMORY BACK (502 T26; moved here from `lane_base` for it). On 2026-12-22 `l7r-rust test --dependents`
// held 318 MB while it waited on cargo, 13 of them live, and `l7r-gate-land land` 296 MB, next to nothing live: with 8 builders the
// container stood at its cap and single link steps waited minutes on the disk. So [`settle`] is called before a long wait: a program
// the checks or the landing run (`rustc/src/rustc/run.rs`'s `run_seen`, `land_run/src/lib.rs`'s `command`), each look of the waits for
// a lock, a slot, a compiler token or a claims round, and the embedder's answer. Every other child's start ([`crate::spawn::spawn`])
// calls [`settle_often`]. Either trims only where a trim has something to give back.
// GUARD_EDIT_OK: feature 502 T26 - adding an operation, the waiting tools' freed memory given back

use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

// The arenas the runner's threads share: the main arena and one more, so the step and the sweep each keep a lock of their own
// (GUESS knob: T730 measured 1 and 2 alike on one thread, 215 and 218 MB; 2 kept for the two busy threads).
// PROCESS: NONE
pub const ARENA_MAX: i32 = 2;

// glibc's `mallopt` parameter for the arenas' cap (`malloc.h`).
// PROCESS: NONE
const M_ARENA_MAX: i32 = -8;

// Resident memory below which a wait is let be, unasked what of it is freed (GUESS knob: the tools that wait at under this are many
// and short, a guard's hook among them; the ones 502 T26 measured held 70 to 330 MB).
// PROCESS: NONE
const FLOOR: usize = 32 << 20;

// Freed memory still resident, past what the last trim could not give back, that a trim is worth (GUESS knob: well above the
// kernel's own error in a process's resident count, a few MB on 22 cores).
// PROCESS: NONE
const SLACK: usize = 16 << 20;

// What the last trim left resident beyond the live allocations: a heap's fragments and the program's own data, which no trim takes.
// PROCESS: NONE
static LEFT: AtomicUsize = AtomicUsize::new(0);

// glibc's `struct mallinfo2` (`malloc.h`), every arena counted.
#[repr(C)]
struct Info {
    arena: usize,
    ordblks: usize,
    smblks: usize,
    hblks: usize,
    // the bytes of allocations mapped on their own
    hblkhd: usize,
    usmblks: usize,
    fsmblks: usize,
    // the bytes in use in the arenas
    uordblks: usize,
    fordblks: usize,
    keepcost: usize,
}

extern "C" {
    fn mallopt(param: i32, value: i32) -> i32;
    fn malloc_trim(pad: usize) -> i32;
    fn mallinfo2() -> Info;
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

// Called before a wait: this process's freed memory given back where [`SLACK`] or more of it is still resident; true where it was.
#[expect(
    clippy::must_use_candidate,
    reason = "called for its effect, whether it trimmed of no use to its caller"
)]
pub fn settle() -> bool {
    let resident = anonymous(&std::fs::read_to_string("/proc/self/statm").unwrap_or_default());
    if resident < FLOOR {
        return false;
    }
    let freed = resident.saturating_sub(live());
    if !worth(freed, LEFT.load(Relaxed)) {
        // a heap that shrank by itself lowers what the next is held to
        LEFT.fetch_min(freed, Relaxed);
        return false;
    }
    trim();
    let after = anonymous(&std::fs::read_to_string("/proc/self/statm").unwrap_or_default());
    LEFT.store(after.saturating_sub(live()), Relaxed);
    true
}

std::thread_local! {
    // When this thread may next look ([`settle_often`]).
    // PROCESS: NONE - a cost's bound, no process decision lies behind it.
    static NEXT: Cell<Option<Instant>> = const { Cell::new(None) };
}

// [`settle`] at a start that may be one of hundreds in a loop: a look that found nothing to trim is not made again on this thread for
// ten times as long as it took. WHY: a look walks malloc's free lists, 17 ms where 60,000 live blocks stood scattered through 400 MB
// freed (measured 2026-12-22), so a loop of git calls spends at most a tenth of its time on it.
pub fn settle_often() {
    let began = Instant::now();
    if NEXT.get().is_some_and(|next| began < next) {
        return;
    }
    let trimmed = settle();
    NEXT.set((!trimmed).then(|| Instant::now() + began.elapsed() * 10));
}

// Whether `freed` bytes still resident are worth a trim, the last one having left `left`.
const fn worth(freed: usize, left: usize) -> bool {
    freed >= left.saturating_add(SLACK)
}

// The bytes this process has allocated and not freed.
fn live() -> usize {
    // SAFETY: mallinfo2 only counts, under each arena's own lock
    let info = unsafe { mallinfo2() };
    info.uordblks.saturating_add(info.hblkhd)
}

// The anonymous resident bytes a `/proc/<pid>/statm` line states: its resident pages less its file and shared ones; 0 where it states
// none.
fn anonymous(statm: &str) -> usize {
    // a page of this project's one architecture, x86-64
    // PROCESS: NONE
    const PAGE: usize = 4096;
    let pages: Vec<usize> = statm
        .split_whitespace()
        .map_while(|w| w.parse().ok())
        .collect();
    match pages.as_slice() {
        [_, resident, shared, ..] => resident.saturating_sub(*shared) * PAGE,
        _ => 0,
    }
}

#[cfg(test)]
mod tests;
