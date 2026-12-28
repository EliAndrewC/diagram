// WHAT WAITS TO BE FILED IS FILED BESIDE A BATCH'S RUN, where nothing waits on it: the batch before's reruns (`again.rs`), the steps of a
// builder that its checks found uncovered (`ruled.rs`), its crates with too many tests on the real git (`git_tests.rs`), the look at new
// tasks' labels (`look.rs`), the session's busy day (`busy_day.rs`) and the watchdog's findings (`watched.rs`). A filing takes 8 to 47 s,
// and one made between two batches held every change behind it as long. The run's checks take minutes, so the filings have ended before it,
// and the runner's restart onto a newer tool, which comes after the run, waits for none.
// PROCESS: COORDINATOR_KEPT_AWAKE.filing_wakes_nobody

use std::path::Path;

use super::{again, busy_day, git_tests, look, ruled, watched, Tier};

// What a filing reads: the clone's git common directory, and the tier's clock as the run began.
pub(super) struct Files<'a> {
    pub(super) common: &'a Path,
    pub(super) now: f64,
}

// How the filings go beside the run.
#[derive(Clone, Copy)]
pub(super) enum Way {
    // On a thread of their own: the runner's.
    AtOnce,
    // Before the run, on its thread: a test's, whose stand-in programs answer their own thread alone.
    InTurn,
}

const LOST: &str = "lane: the filings beside the run ended in a panic";

// The snapshot `check-<nth>`'s `run`, and the filings beside it: what each came to. A filing that errs never ends the run.
pub(super) fn run<R>(
    t: &Tier,
    way: Way,
    nth: usize,
    run: impl FnOnce() -> R,
) -> (Result<(), String>, R) {
    let files = Files {
        common: t.common,
        now: (t.now)(),
    };
    let filed = || filed(&files, nth);
    match way {
        Way::InTurn => (filed(), run()),
        Way::AtOnce => std::thread::scope(|s| {
            let filed = s.spawn(filed);
            let ran = run();
            (filed.join().unwrap_or_else(|_| Err(LOST.to_owned())), ran)
        }),
    }
}

// Files what waits as `check-<nth>` begins; its own attempt is being written, so the reruns read are those of the batches before it.
fn filed(f: &Files, nth: usize) -> Result<(), String> {
    again::report(f, nth.saturating_sub(1))?;
    ruled::steps(f, nth.saturating_sub(1))?;
    look::filed(f)?;
    busy_day::filed(f)?;
    git_tests::kept(f, nth.saturating_sub(1))?;
    watched::filed(f)
}
