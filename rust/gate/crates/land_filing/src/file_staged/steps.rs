// A filing past a minute says what it is doing, a line each minute, so that a slow one is not taken for a hung one and stopped: on 2026-12-25
// a filing of four closed features was stopped twice at work, having printed nothing for 12 minutes and for 6.
//
// The step is named by the code that does it ([`step`]), on the thread the filing runs on; a second thread waits and says it.

use std::cell::RefCell;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

// How long a filing is silent, at its start and between two lines.
// PROCESS: GUESS
const EVERY: Duration = Duration::from_secs(60);

struct At {
    step: String,
    since: Instant,
    done: bool,
}

type Shared = Arc<(Mutex<At>, Condvar)>;

thread_local! {
    static WATCHED: RefCell<Option<Shared>> = const { RefCell::new(None) };
}

// A filing watched: its lines stop when this is dropped.
pub(super) struct Watch {
    shared: Shared,
    says: Option<std::thread::JoinHandle<()>>,
}

// This thread's filing watched from now on, its lines on stderr.
pub(super) fn watch() -> Watch {
    watch_by(EVERY, |line| eprintln!("{line}"))
}

fn watch_by(every: Duration, say: impl Fn(&str) + Send + 'static) -> Watch {
    let start = Instant::now();
    let shared: Shared = Arc::new((
        Mutex::new(At {
            step: "reading what there is to file".to_owned(),
            since: start,
            done: false,
        }),
        Condvar::new(),
    ));
    WATCHED.set(Some(Arc::clone(&shared)));
    let seen = Arc::clone(&shared);
    let says = std::thread::spawn(move || {
        let (at, ended) = &*seen;
        let mut at = at.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            let waited = ended.wait_timeout_while(at, every, |at| !at.done);
            at = waited.unwrap_or_else(PoisonError::into_inner).0;
            if at.done {
                return;
            }
            say(&line(&at.step, start.elapsed(), at.since.elapsed()));
        }
    });
    Watch {
        shared,
        says: Some(says),
    }
}

fn line(step: &str, all: Duration, own: Duration) -> String {
    format!(
        "file-staged: still at work after {} s - {step}, for {} s of them; leave it to end",
        all.as_secs(),
        own.as_secs()
    )
}

impl Drop for Watch {
    fn drop(&mut self) {
        WATCHED.set(None);
        self.shared
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .done = true;
        self.shared.1.notify_all();
        self.says.take().map(std::thread::JoinHandle::join);
    }
}

// This thread's filing is now at `step`; nothing where none is watched.
pub(super) fn step(step: &str) {
    WATCHED.with_borrow(|w| {
        if let Some(shared) = w {
            let mut at = shared.0.lock().unwrap_or_else(PoisonError::into_inner);
            step.clone_into(&mut at.step);
            at.since = Instant::now();
        }
    });
}

#[cfg(test)]
mod tests;
