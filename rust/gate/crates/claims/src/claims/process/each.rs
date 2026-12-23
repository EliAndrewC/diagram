// Many files read side by side, their answers in the files' order. A check that reads the whole tree spends its time in the regexes it
// runs over each file, one file's answer never needing another's; one after another they took a builder ten seconds and more on a
// busy machine.

use std::sync::atomic::{AtomicUsize, Ordering};

// The threads at most: past a few the reads wait on the machine's other builders, not on each other.
// PROCESS: GUESS
const THREADS: usize = 8;

// `f` of each of `items`, in their order. `f` runs on another thread, so it must not lean on a thread's own state (what
// `l7r_base::untracked::held` keeps).
//
// # Panics
// Where `f` does.
pub fn each<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let next = AtomicUsize::new(0);
    // each thread takes the next item as it is free, since a few files hold most of the text
    let take = || {
        let mut done = Vec::new();
        while let Some((at, item)) = Some(next.fetch_add(1, Ordering::Relaxed))
            .and_then(|at| items.get(at).map(|item| (at, item)))
        {
            done.push((at, f(item)));
        }
        done
    };
    let mut all: Vec<(usize, R)> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..cores.min(THREADS).min(items.len()))
            .map(|_| s.spawn(take))
            .collect();
        threads
            .into_iter()
            .flat_map(|t| t.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    all.sort_by_key(|(at, _)| *at);
    all.into_iter().map(|(_, r)| r).collect()
}

#[cfg(test)]
mod tests {
    use super::each;

    #[test]
    fn every_item_is_answered_in_its_own_place() {
        let items: Vec<usize> = (0..500).collect();
        let want: Vec<usize> = items.iter().map(|n| n * 2).collect();
        assert_eq!(each(&items, |n| n * 2), want);
        assert!(each(&items[..0], |n| *n).is_empty());
    }

    #[test]
    #[should_panic(expected = "file 7")]
    fn a_panic_over_one_file_is_the_caller_s() {
        each(&(0..20).collect::<Vec<usize>>(), |n| {
            assert_ne!(*n, 7, "file 7");
        });
    }
}
