// The guard's memory bound (S1833): every byte the process holds is counted as it is asked for, and a hook's call that would hold more
// than [`MOST`] ends at once with the exit [`OVER`], which its launcher records and asks no second guard after.
//
// WHY: one reading that grew without end took a guard to 5.2 GB on 2026-12-26, then the second copy, given the same input, to 6.4 GB,
// and every container stalled on memory. WHY COUNTED HERE and not by `ulimit -v` in scripts/hooks/karo-guard.sh: a shell's limit passes
// to every process the guard starts - a watchdog, a suite, a build - and counts address space kept, not memory held.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

// The most bytes a hook's call may hold: a knob.
// PROCESS: GUESS
pub const MOST: usize = 500 << 20;
// The exit of a call that passed it: neither an answer (0, 2), a panic's 101, a shell's 126 and up, nor one of karo-kept.sh's.
// PROCESS: HOOK_AND_GUARD_BRANCH.over_bound_passes
pub const OVER: i32 = 97;

// The system's allocator with what is held counted, `ended` called where it would pass the bound.
pub struct Bounded {
    held: AtomicUsize,
    most: AtomicUsize,
    ended: fn(),
}

impl Bounded {
    // Counting, with no bound until [`Bounded::hold_to`] sets one: a command run by hand has none.
    #[must_use]
    pub const fn new(ended: fn()) -> Self {
        Self {
            held: AtomicUsize::new(0),
            most: AtomicUsize::new(usize::MAX),
            ended,
        }
    }

    pub fn hold_to(&self, most: usize) {
        self.most.store(most, Relaxed);
    }

    fn take(&self, bytes: usize) {
        let held = self.held.fetch_add(bytes, Relaxed).saturating_add(bytes);
        if held > self.most.load(Relaxed) {
            // the ending itself may ask for memory
            self.hold_to(usize::MAX);
            (self.ended)();
        }
    }

    fn give(&self, bytes: usize) {
        self.held.fetch_sub(bytes, Relaxed);
    }
}

// SAFETY: every call is handed to the system's allocator as it came; the counting beside it touches no memory of the caller's.
unsafe impl GlobalAlloc for Bounded {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.take(layout.size());
        System.alloc(layout)
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        self.take(layout.size());
        System.alloc_zeroed(layout)
    }

    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // the old and the new stand side by side while it moves
        self.take(size);
        self.give(layout.size());
        System.realloc(at, layout, size)
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        self.give(layout.size());
        System.dealloc(at, layout);
    }
}

// The bound of a call whose first word is `first`: [`MOST`] for a hook's event, or `set` megabytes (`KARO_GUARD_MOST_MB`, the suite's
// seam); None for a command, whose work may be larger.
#[must_use]
pub fn bound(first: Option<&str>, set: Option<&str>) -> Option<usize> {
    let hook = first.is_some_and(|f| f == "--only" || f.starts_with(|c: char| c.is_uppercase()));
    hook.then(|| most(set))
}

// The bound of a hook's call, `set` as [`bound`] has it: a program that is a project's own guards is started by nothing else.
#[must_use]
pub fn most(set: Option<&str>) -> usize {
    let set = set.and_then(|s| s.parse::<usize>().ok());
    set.map_or(MOST, |mb| mb << 20)
}

#[cfg(test)]
mod tests {
    use super::{bound, Bounded, MOST};
    use std::alloc::{GlobalAlloc, Layout};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    static ENDED: AtomicUsize = AtomicUsize::new(0);

    fn ended() {
        ENDED.fetch_add(1, Relaxed);
    }

    // Catches memory given back but still counted, which would end a long call that holds little, and a bound never reached.
    // Asserts HOOK_AND_GUARD_BRANCH.over_bound_passes.
    #[test]
    fn a_call_ends_once_where_what_it_holds_passes_the_bound() {
        let b = Bounded::new(ended);
        let kb = Layout::from_size_align(1024, 8).unwrap();
        let two = Layout::from_size_align(2048, 8).unwrap();
        b.hold_to(4096);
        // SAFETY: each block is given back once, with the layout it stands in
        unsafe {
            for _ in 0..10 {
                let at = b.realloc(b.alloc(kb), kb, 2048);
                b.dealloc(at, two);
                b.dealloc(b.alloc_zeroed(kb), kb);
            }
            assert_eq!((ENDED.load(Relaxed), b.held.load(Relaxed)), (0, 0));
            let four = Layout::from_size_align(4097, 8).unwrap();
            let (at, more) = (b.alloc(four), b.alloc(four));
            assert_eq!(ENDED.load(Relaxed), 1);
            b.dealloc(at, four);
            b.dealloc(more, four);
        }
    }

    // Asserts HOOK_AND_GUARD_BRANCH.over_bound_passes.
    #[test]
    fn a_hooks_call_is_bounded_and_a_command_is_not() {
        for (first, set, most) in [
            (Some("PreToolUse"), None, Some(MOST)),
            (Some("--only"), Some("x"), Some(MOST)),
            (Some("Stop"), Some("2"), Some(2 << 20)),
            (Some("messages"), Some("2"), None),
            (Some("--stall-watchdog"), None, None),
            (None, None, None),
        ] {
            assert_eq!(bound(first, set), most, "{first:?}");
        }
    }
}
