// How a long-running tool keeps its memory small, by two means.
// - The lane's runner reads whole logs on several threads. glibc gives each thread an arena of its own, and an arena's freed
//   memory stays resident at its high-water mark, so uncapped the runner stood at several times what the same reads take on one
//   thread. It caps its arenas at [`ARENA_MAX`] before its sweeps' threads start ([`cap`], `with_beside_as` in
//   `rust/gate/crates/lane_dispatch/src/dispatch/run.rs`), and gives freed memory back after each batch step and each sweep
//   ([`trim`]).
// - A tool that waits gives its freed memory back first, or a tool idle for minutes holds hundreds of megabytes that the
//   compilers beside it need. [`settle`] is called before a long wait: on a program that the checks, the landing or the
//   correctness tier runs, at each look for a lock or a compiler token, and on the embedder's answer. The start of any other
//   child ([`crate::spawn::spawn`]) calls [`settle_often`]. Both trim only where there is something to give back.

use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

// The arenas the runner's threads share: the main arena and one more, so that the batch step and a sweep need not wait on one
// lock. A GUESS: on one thread, one arena and two were measured to take the same memory.
// PROCESS: NONE
pub const ARENA_MAX: i32 = 2;

// glibc's `mallopt` parameter for the arenas' cap (`malloc.h`).
// PROCESS: NONE
const M_ARENA_MAX: i32 = -8;

// Resident memory below which a wait gives nothing back and does not ask what is free. A GUESS: the tools that wait with less
// than this are many and short, a guard's hook among them, and the ones worth trimming held 70 MB or more.
// PROCESS: MEMORY_BOUGHT_WITH_TIME.waiting_gives_memory_back
const FLOOR: usize = 32 << 20;

// The freed memory, past what the last trim could not give back, that makes a trim worth its cost. A GUESS: well above the
// kernel's own error in a process's resident count, which is a few MB on 22 cores.
// PROCESS: MEMORY_BOUGHT_WITH_TIME.waiting_gives_memory_back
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
// PROCESS: MEMORY_BOUGHT_WITH_TIME.waiting_gives_memory_back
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

// [`settle`] for a start that may be one of hundreds in a loop: after a look that found nothing to trim, this thread looks no
// more for ten times as long as the look took. A look walks malloc's free lists, 17 ms on a heap of 400 MB freed in small pieces,
// so a loop of git calls spends at most about a tenth of its time on it.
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
