// THE GIT STARTS OF THE MENDED CRATES (`make test-starts`): what the tests of `lane`, `pace` and `land_hand_in` took in promotion's runs of the last days, and
// the most real `git` they started in one run, from the `test` lines that say so (`git_starts`, which the test run writes; `rustc`'s
// `git_starts.rs`). A line from before the count has no such field and is passed over, so what is read is since the count began.
// PROCESS: TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few

use std::fmt::Write as _;
use std::path::Path;

use super::lines;
use karo_gate_core::scatter;

// The days read.
// PROCESS: GUESS
const DAYS: f64 = 3.0;
// The crates mended when the count began (S2301).
// PROCESS: NONE - the crates of one task's looks
const MENDED: [&str; 2] = ["rust/gate/crates/lane", "rust/gate/crates/pace"];
// One mended since (S2313), with a line of its own and no part of the two figures, whose limits were set for the two above.
// PROCESS: NONE - the crate of one task's looks
const SINCE: &str = "rust/gate/crates/land_hand_in";

// The mean of `took`, none of nothing.
fn mean(took: &[f64]) -> Option<f64> {
    let runs = u32::try_from(took.len()).ok().filter(|n| *n > 0)?;
    Some(took.iter().sum::<f64>() / f64::from(runs))
}

fn said(n: Option<impl ToString>) -> String {
    n.map_or("none".to_owned(), |n| n.to_string())
}

// A line a crate, then the two figures of [`MENDED`] that the looks read: the crates' mean seconds in promotion, added, `none` until each has a run there,
// and the most starts of one run, `none` where no run was counted.
#[must_use]
pub fn report(common: &Path, now: f64) -> String {
    let all = lines::read(common, (now - DAYS * 86_400.0, now));
    let mut out = String::new();
    let (mut sum, mut most) = (Some(0.0), None);
    // the squares of the two errors, added
    let mut errors = Some(0.0);
    for krate in MENDED.into_iter().chain([SINCE]) {
        let own = all.iter().filter(|l| l.is("test") && l.of_one(krate));
        let counted: Vec<_> = own.filter_map(|l| Some((l, l.git_starts?))).collect();
        let took = counted.iter().filter(|(l, _)| l.in_promotion());
        let took: Vec<f64> = took.map(|(l, _)| l.took()).collect();
        let mean = mean(&took);
        let error = scatter::mean(&took);
        let starts = counted.iter().map(|(_, n)| *n).max();
        if krate != SINCE {
            sum = sum.zip(mean).map(|(a, b)| a + b);
            errors = errors.zip(error).map(|(a, b)| a + b * b);
            most = most.max(starts);
        }
        let _ = writeln!(
            out,
            "{krate}: runs counted {}, at most {} git starts; {}{} s in the mean of {} at promotion",
            counted.len(),
            said(starts),
            said(mean.map(|s| format!("{s:.1}"))),
            scatter::behind(error),
            took.len()
        );
    }
    let sum = said(sum.map(|s| format!("{s:.1}")));
    let _ = writeln!(
        out,
        "MENDED SECONDS {sum}{}\nMOST STARTS {}",
        scatter::behind(errors.map(f64::sqrt)),
        said(most)
    );
    out
}
