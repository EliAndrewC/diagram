// THE BUILD SLOT WAITS, RECONCILED (feature 472 T35): `make task-time` booked 805.0 of the 1,923.2 minutes of `slot-wait` lines over
// 2026-12-02T06:00Z-12-03T06:00Z (472 T15's record), and nothing said where the rest went. The footnote now names every line's
// fate: booked as `waiting on a build slot` (a session's run, the correctness tier, the lane, or - a wait no one run holds - its
// tree's task at its time, 494 T89), tied to no run and no task, or the rest - waits
// that ran side by side in one call or runner, whose spans are unioned so a second is counted once, and a measurement's scratch
// holds (booked to no category, 451 T426).

use super::super::events::fixed;
use super::super::where_time::columns::{Runs, SLOT_WAIT};

// The summed seconds of `spans` inside `(lo, hi)`, and how many reach into it.
fn inside(spans: &[(f64, f64)], (lo, hi): (f64, f64)) -> (usize, f64) {
    spans
        .iter()
        .map(|(a, b)| (a.max(lo), b.min(hi)))
        .filter(|(a, b)| b > a)
        .fold((0, 0.0), |(n, s), (a, b)| (n + 1, s + (b - a)))
}

// The footnote's sentence on the window's slot waits, `booked` the seconds the ledger holds as [`SLOT_WAIT`]; nothing where the
// window holds no wait.
#[must_use]
pub fn note(runs: &Runs, booked: f64, window: (f64, f64)) -> String {
    let (n, all) = inside(&runs.waits, window);
    if n == 0 {
        return String::new();
    }
    let (k, loose) = inside(&runs.loose_waits, window);
    let min = |s: f64| fixed(s / 60.0, 1);
    format!(
        "Build slot waits (472 T35): {n} `slot-wait` lines, {} min summed - {} min booked as `{SLOT_WAIT}` (both sides: a session's \
         runs, the correctness tier's and the lane's, and what no run held of a wait, under its tree's task), {} min of {k} line{} tied \
         to no run and no task (among the phases above), the other {} min \
         waits side by side in one call or runner, their spans unioned so a second counts once, and a measurement's scratch holds.\n",
        min(all),
        min(booked),
        min(loose),
        if k == 1 { "" } else { "s" },
        min((all - booked - loose).max(0.0))
    )
}
