//! RED FIRST (468 T184): 2026-12-05 10:03Z to 12:33Z the coordinator's one `make lane-wait` woke on nothing. No handout refusal
//! stood - the tasks waited on landings - so 470 T114's idle wake never asked; lane-183 landed 463 T161 and T162 (463 T159's last
//! waits), lane-184 and lane-185 landed after (lines that owe nothing), and `make builder-next` came to offer work with the pool
//! idle. These tests run that sequence on a scratch common directory and the wait's own clock.

use std::cell::{Cell, RefCell};
use std::path::Path;

use l7r_shared::lane_wake::heartbeat::HEARTBEAT_S;
use l7r_shared::owed_due;
use l7r_shared::tempdir::TempDir;
use serde_json::json;

use super::super::super::offer::{Offer, GRACE_S};
use super::super::super::{wait, Wait, FIXUP_STALL_S, SETTLE_S, STALL_S};
use super::super::{line, tick, HOLD_S};

/// A wait on `common` whose clock starts at 1000 s and moves 5 s a sleep, the runner dead, no refusal recorded, the pick offered as
/// `pick` says, `at_sleep` run at each sleep; the lines it returned and the sleeps it took.
fn run(
    common: &Path,
    pick: &dyn Fn() -> Vec<String>,
    at_sleep: &dyn Fn(usize),
) -> (Vec<String>, usize) {
    let clock = Cell::new(1000.0);
    let sleeps = Cell::new(0);
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        tick(sleeps.get());
        at_sleep(sleeps.get());
    };
    let alive = || false;
    let w = Wait {
        common,
        poll_s: 5.0,
        grace_s: 30.0,
        stall_s: STALL_S,
        fixup_stall_s: FIXUP_STALL_S,
        hold_s: HOLD_S,
        heartbeat_s: HEARTBEAT_S,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: None,
        pool_idle: Some(&|| true),
        offer: Some(Offer {
            pick,
            grace_s: GRACE_S,
        }),
        drained: None,
        promotion: None,
        quiet: None,
    };
    (wait(&w).unwrap(), sleeps.get())
}

/// A landed batch's line, owing nothing.
fn landed(common: &Path, b: &str) {
    let said = format!("lane: batch {b} landed - 463 T161 (1 change(s), 1 run(s), 3.0 minutes)");
    line(
        common,
        "owed",
        &json!({"batch": b, "info": true, "line": said}),
    );
}

/// The incident: builders in flight as the wait starts (no pick), lane-183 to lane-185 landing, then the pool idle with 463 T159
/// offered - the wait returns once the pick has stood the grace, the landed lines summed up before its line.
#[test]
fn a_pick_offered_with_no_builder_in_flight_wakes_the_wait_once_it_stands() {
    let t = TempDir::new("lane-wake-offer");
    let c = t.path();
    let offered: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let pick = || offered.borrow().clone();
    let (lines, sleeps) = run(c, &pick, &|n| match n {
        10 => landed(c, "lane-183"),
        20 => landed(c, "lane-184"),
        30 => {
            landed(c, "lane-185");
            *offered.borrow_mut() = vec!["463 T159".to_owned()];
        }
        _ => {}
    });
    // the pick first seen at sleep 30, said once it has stood GRACE_S (120 sleeps of 5 s)
    assert_eq!(sleeps, 150, "{lines:?}");
    assert!(
        lines[0].starts_with("lane: meanwhile, owing nothing: batch lane-183 landed"),
        "{lines:?}"
    );
    assert_eq!(
        lines.last().unwrap(),
        "lane: make builder-next offers 463 T159 with no builder in flight (10 minutes; as this wait started it offered nothing) - make builder-next names it"
    );
}

/// A pick offered as the wait started is the session's already (the pool-idle Stop names it): it wakes nothing, nor does a builder
/// handed it and then handing in; a pick that goes before its grace (a builder handed it) starts the clock again. Ended by an owed
/// item, so the test does not spin.
#[test]
fn the_pick_offered_as_the_wait_started_or_one_that_goes_within_its_grace_wakes_nothing() {
    let t = TempDir::new("lane-wake-offer-same");
    let c = t.path();
    // 1000 s is 00:16:40; the item is due at 00:50, the 400th sleep (3000 s)
    let row = json!({"utc": "1970-01-01T00:00:00Z", "at": 0, "note": "ends it", "when": "1970-01-01T00:50", "state": "open", "reminded": 0});
    std::fs::write(c.join(owed_due::FILE), format!("{row}\n")).unwrap();
    let offered: RefCell<Vec<String>> = RefCell::new(vec!["468 T184".to_owned()]);
    let pick = || offered.borrow().clone();
    let (lines, sleeps) = run(c, &pick, &|n| {
        let now = match n {
            // at 10 a builder takes the first pick and at 250 one takes the new pick within its grace
            10 | 250 => None,
            // at 20 the builder hands in and the same pick is offered again
            20 => Some("468 T184"),
            // a new pick at 200, gone at 250 and back at 300: its clock starts again at 300
            200 | 300 => Some("463 T163"),
            _ => return,
        };
        *offered.borrow_mut() = now.into_iter().map(ToOwned::to_owned).collect();
    });
    assert_eq!(sleeps, 400, "{lines:?}");
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("owed: #1 ends it"), "{lines:?}");
}

/// RED FIRST (468 T185, the tier review of lane-190's f248): a pick X offered from the start stands, and a task Y the policy ranks
/// below it becomes offerable (its waits met, or newly filed) - `make builder-next` would hand Y to a second free tree, so the wait
/// wakes once Y has stood its grace, though the top pick never changed.
#[test]
fn a_task_offered_below_a_standing_pick_wakes_the_wait_once_it_stands() {
    let t = TempDir::new("lane-wake-offer-below");
    let c = t.path();
    let offered: RefCell<Vec<String>> = RefCell::new(vec!["468 T184".to_owned()]);
    let pick = || offered.borrow().clone();
    let (lines, sleeps) = run(c, &pick, &|n| {
        if n == 30 {
            *offered.borrow_mut() = vec!["468 T184".to_owned(), "463 T163".to_owned()];
        }
    });
    // Y first seen at sleep 30, said once it has stood GRACE_S (120 sleeps of 5 s)
    assert_eq!(sleeps, 150, "{lines:?}");
    assert_eq!(
        lines.last().unwrap(),
        "lane: make builder-next offers 463 T163 with no builder in flight (10 minutes; as this wait started it offered 468 T184) - make builder-next names it"
    );
}

/// The work offered as the wait started, pick and next alike, is the session's already: their order changing wakes nothing, nor
/// does a next pick that goes and comes back. Ended by an owed item, so the test does not spin.
#[test]
fn the_pick_and_next_offered_as_the_wait_started_wake_nothing_in_any_order() {
    let t = TempDir::new("lane-wake-offer-order");
    let c = t.path();
    // 1000 s is 00:16:40; the item is due at 00:50, the 400th sleep (3000 s)
    let row = json!({"utc": "1970-01-01T00:00:00Z", "at": 0, "note": "ends it", "when": "1970-01-01T00:50", "state": "open", "reminded": 0});
    std::fs::write(c.join(owed_due::FILE), format!("{row}\n")).unwrap();
    let both = vec!["468 T184".to_owned(), "463 T163".to_owned()];
    let offered: RefCell<Vec<String>> = RefCell::new(both.clone());
    let pick = || offered.borrow().clone();
    let (lines, sleeps) = run(c, &pick, &|n| {
        let now = match n {
            // the order swaps at 50, the next goes at 100 and comes back at 150
            50 => vec!["463 T163".to_owned(), "468 T184".to_owned()],
            100 => vec!["468 T184".to_owned()],
            150 => both.clone(),
            _ => return,
        };
        *offered.borrow_mut() = now;
    });
    assert_eq!(sleeps, 400, "{lines:?}");
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("owed: #1 ends it"), "{lines:?}");
}

/// RED FIRST (468 T187, the tier review of lane-193's f249): a lane repair offered as a next pick as the wait started, which then
/// moves up to the pick, is the same work - the pick names a repair decorated (`461 T13 (repair r3), a FRESH builder`) while the
/// next picks carry its bare name - so the move wakes nothing. The offer is read through the verdicts `make builder-next` gives.
/// Ended by an owed item, so the test does not spin.
#[test]
fn a_repair_moving_from_a_next_pick_to_the_pick_wakes_nothing() {
    use l7r_shared::builder_queue::{Idle, Verdict};

    use super::super::super::offer::named;
    let t = TempDir::new("lane-wake-offer-repair");
    let c = t.path();
    // 1000 s is 00:16:40; the item is due at 00:50, the 400th sleep (3000 s)
    let row = json!({"utc": "1970-01-01T00:00:00Z", "at": 0, "note": "ends it", "when": "1970-01-01T00:50", "state": "open", "reminded": 0});
    std::fs::write(c.join(owed_due::FILE), format!("{row}\n")).unwrap();
    let verdict = |tasks: &str, next: &[&str]| {
        Verdict::Idle(Idle {
            tree: c.join("b1"),
            tasks: tasks.to_owned(),
            command: String::new(),
            flag: String::new(),
            why: String::new(),
            unlisted: Vec::new(),
            next: next.iter().map(|n| (*n).to_owned()).collect(),
            pick: l7r_shared::handout::Pick::default(),
            passed: Vec::new(),
            owed: Vec::new(),
        })
    };
    let moved = Cell::new(false);
    let pick = || {
        named(if moved.get() {
            verdict("461 T13 (repair r3), a FRESH builder", &["468 T184"])
        } else {
            verdict("468 T184", &["461 T13"])
        })
    };
    let (lines, sleeps) = run(c, &pick, &|n| {
        if n == 30 {
            moved.set(true);
        }
    });
    assert_eq!(sleeps, 400, "{lines:?}");
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("owed: #1 ends it"), "{lines:?}");
}
