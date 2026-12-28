// The filings made beside a batch's run (`snapshot/beside.rs`), on real `git`.

use std::cell::Cell;
use std::time::{Duration, Instant};

use l7r_lane_facts::busy_day;

use super::*;
use crate::snapshot::{polled, Rest};

// One poll of the runner at 100 s over a hand-in of `a.txt` with a busy day waiting, `during` asked while its first check runs.
fn poll(w: &World, during: &dyn Fn()) -> Result<bool, String> {
    std::fs::create_dir_all(w.common.join("l7r-lane")).unwrap();
    busy_day::keep(&w.common, "2026-12-24", "was woken", "a table\n").unwrap();
    w.hand_in("a.txt");
    let checks = checks();
    let tree = |c: &str| brought(&w.common, c);
    let asked = Cell::new(false);
    let make = |_: &Path, _: &str, _: &Path| {
        if !asked.replace(true) {
            during();
        }
        0
    };
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &tree,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    polled(&tier, &mut None, &mut Rest::default())
}

// The filing program is the test's own harness, which refuses the words, so the filing's end is its `owed` line. Would catch the runner's
// filings made before the run or after it, where every change behind waits for them.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn a_filing_is_made_while_the_checks_run() {
    let w = World::real("beside-at-once");
    let (before, after) = (Cell::new(9), Cell::new(9));
    let during = || {
        let start = Instant::now();
        before.set(of(&w, "run").len());
        while of(&w, "owed").is_empty() && start.elapsed() < Duration::from_secs(60) {
            std::thread::sleep(Duration::from_millis(20));
        }
        after.set(of(&w, "owed").len());
    };
    assert_eq!(poll(&w, &during), Ok(true));
    assert_eq!((before.get(), after.get()), (0, 1));
    assert!(of(&w, "owed")[0]["line"]
        .to_string()
        .contains("could not be filed"));
    assert!(holds(&w, DEVELOP, "a.txt"));
}

// Would catch a batch left half done for a filing whose text could not be written, and that error unsaid.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn a_filing_that_errs_is_said_once_the_batch_is_dealt_with() {
    let w = World::real("beside-errs");
    std::fs::create_dir_all(w.common.join("l7r-lane/busy-day.md")).unwrap();
    let said = poll(&w, &|| ()).unwrap_err();
    assert!(said.contains("busy-day.md"), "{said}");
    assert!(holds(&w, DEVELOP, "a.txt"));
}
