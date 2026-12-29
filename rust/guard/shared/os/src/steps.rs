// THE STEPS A PROCESS STANDS IN. A step's line in the event log is written at its end, so a run that is stopped would leave no word of
// the step it stood in. Each step told here is written when INT or TERM ends the process, by the same writer its end would have used, as a
// `cut` one. A KILL cannot be caught and leaves nothing.
//
// Two ways to tell a step:
// - [`open`]: a step whose own code writes its line at its end; here it is held for a cut alone, until the guard is dropped.
// - [`walk`] and [`at`]: the steps of a sequence, each written where the next begins, so that no second of the walk is without a name. A
//   thread walks one at a time, and `at` on a thread that walks none does nothing: code that is walked by one command is called by
//   others and by tests.
//
// This crate knows no log: the caller hands the writer.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Once, PoisonError};
use std::thread::ThreadId;
use std::time::SystemTime;

// A step as its writer is told it: `code` 0, or as the signal's exit where it was `cut`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ended {
    pub step: String,
    pub span: (SystemTime, SystemTime),
    pub code: i32,
    pub cut: bool,
}

pub type Write = Arc<dyn Fn(&Ended) + Send + Sync>;

#[derive(Clone)]
struct Open {
    id: u64,
    // The thread that walks it; none for a step held by its guard.
    walked: Option<ThreadId>,
    step: String,
    began: SystemTime,
    write: Write,
}

impl Open {
    fn end(&self, code: i32, cut: bool) {
        (self.write)(&Ended {
            step: self.step.clone(),
            span: (self.began, SystemTime::now()),
            code,
            cut,
        });
    }
}

static STEPS: Mutex<Vec<Open>> = Mutex::new(Vec::new());
// The next step's number, by which its guard finds it.
// PROCESS: NONE - a count from nothing
static IDS: AtomicU64 = AtomicU64::new(0);
static CUT: AtomicBool = AtomicBool::new(false);

thread_local! {
    static CUTTING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// Whether a signal is ending this process and this thread is not the one that writes for it. What the others would write now is the
// signal's doing: a compiler that the same signal ended would be told as a crate that does not build.
#[must_use]
pub fn silenced() -> bool {
    CUT.load(Ordering::Relaxed) && !CUTTING.with(std::cell::Cell::get)
}

fn held() -> std::sync::MutexGuard<'static, Vec<Open>> {
    STEPS.lock().unwrap_or_else(PoisonError::into_inner)
}

// Every step the process stands in, written as cut by `signum`.
fn cut(signum: i32) {
    CUTTING.with(|c| c.set(true));
    CUT.store(true, Ordering::Relaxed);
    let all = std::mem::take(&mut *held());
    all.iter().for_each(|s| s.end(128 + signum, true));
}

fn begun(walked: Option<ThreadId>, step: &str, began: SystemTime, write: Write) -> u64 {
    static CAUGHT: Once = Once::new();
    CAUGHT.call_once(|| crate::tempdir::before_exit(cut));
    let id = IDS.fetch_add(1, Ordering::Relaxed);
    held().push(Open {
        id,
        walked,
        step: step.to_owned(),
        began,
        write,
    });
    id
}

// A step held for a cut until this is dropped.
#[must_use]
pub struct Held(u64);

impl Drop for Held {
    fn drop(&mut self) {
        held().retain(|s| s.id != self.0);
    }
}

// `step`, begun at `began`, its line its caller's to write at its end.
pub fn open(step: &str, began: SystemTime, write: Write) -> Held {
    Held(begun(None, step, began, write))
}

// `go` as a walk of this thread's, its first step `step` from `began`; its last is written with the code `code` reads from what it gave.
pub fn walk<T>(
    (step, began): (&str, SystemTime),
    write: Write,
    go: impl FnOnce() -> T,
    code: impl FnOnce(&T) -> i32,
) -> T {
    let walk = Held(begun(Some(std::thread::current().id()), step, began, write));
    let got = go();
    let last = held().iter().find(|s| s.id == walk.0).cloned();
    if let Some(last) = last {
        last.end(code(&got), false);
    }
    got
}

// The walk's step ends here and `step` begins.
pub fn at(step: &str) {
    let me = std::thread::current().id();
    let ended = {
        let mut all = held();
        // a walk within a walk is the later one
        let Some(now) = all.iter_mut().rev().find(|s| s.walked == Some(me)) else {
            return;
        };
        let ended = now.clone();
        step.clone_into(&mut now.step);
        now.began = crate::cpu::began();
        ended
    };
    ended.end(0, false);
}

#[cfg(test)]
mod tests;
