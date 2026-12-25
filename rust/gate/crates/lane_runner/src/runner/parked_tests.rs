// A failed step parks its batch and the runner goes on giving out tasks. These tests catch a loop that ends on the error, so that
// no builder is started any more, one that steps a parked batch, one whose batch is never taken up, and a session told twice or not
// at all.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{json, Value};

use super::parked::{ask, park, resume_path, unpark, ASKED, MOVED, PARKED, UNPARKED, WHY};
use super::{log, stop_path, work, Run};

// Sets the clone's `run-dispatch` knob to `to`.
fn dispatch(clone: &Path, to: &str) {
    std::fs::create_dir_all(clone.join("docs/settings")).unwrap();
    let record = json!({"run-dispatch": {"state": to, "why": "the GM: dispatch apart", "who": "t", "utc": "2026-12-21T00:00:00Z"}});
    std::fs::write(
        clone.join(l7r_lane_facts::switches::FILE),
        record.to_string(),
    )
    .unwrap();
}

fn moves(common: &Path, of: &str) -> Vec<Value> {
    log::read(common)
        .iter()
        .filter(|l| l["move"] == of)
        .cloned()
        .collect()
}

fn owed(common: &Path) -> Vec<Value> {
    log::read(common)
        .iter()
        .filter(|l| l["event"] == "owed")
        .cloned()
        .collect()
}

// The second step opens a batch and fails. The runner lives on and steps nothing while the batch is parked, until the fifth sleep
// asks for it to be taken up, as `make lane-start` would. The seventh asks the runner to stop.
// Asserts POOL_TREES_KEPT_BUSY.parked_batch_still_dispatches.
#[test]
fn a_failing_step_parks_its_batch_and_the_runner_lives_on_until_it_is_taken_up() {
    let dir = super::stand_in::repo("lane-parked");
    let common = dir.path().join(".git");
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    dispatch(dir.path(), "runner");
    let clock = Cell::new(1000.0);
    let sleeps = Cell::new(0);
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        if sleeps.get() == 5 {
            std::fs::write(resume_path(&common), "7").unwrap();
        }
        if sleeps.get() == 7 {
            std::fs::write(stop_path(&common), "7").unwrap();
        }
    };
    let now = || clock.get();
    let hand_ins = BTreeSet::new;
    let resumed = RefCell::new(Vec::new());
    let mut resume = |b: &log::Batch, _: &[String]| {
        resumed.borrow_mut().push((b.id.clone(), clock.get()));
        Ok(())
    };
    let steps = RefCell::new(Vec::new());
    let mut step = || {
        steps.borrow_mut().push(clock.get());
        if steps.borrow().len() == 2 {
            log::append(
                &common,
                "t",
                "batch",
                &json!({"batch": "lane-9", "changes": ["aaaaaaa1"]}),
            )
            .unwrap();
            return Err("the gate's first pass refused".to_owned());
        }
        Ok(false)
    };
    let unmoved = || None;
    let mut run = Run {
        common: &common,
        pid: 7,
        // An idle bound that an unparked runner would have run into: while a batch is parked the clock is held.
        idle_s: 2.0,
        poll_s: 1.0,
        now: &now,
        sleep: &sleep,
        hand_ins: &hand_ins,
        resume: &mut resume,
        step: &mut step,
        built: "",
        moved: &unmoved,
    };
    assert_eq!(work(&mut run).unwrap(), "make lane-stop");
    // It stepped at 1000 and at 1001, which failed. It took no step from 1002 to 1004 while parked, read the request at 1005 and
    // stepped again until the stop at 1007.
    assert_eq!(*steps.borrow(), [1000.0, 1001.0, 1005.0, 1006.0]);
    assert_eq!(*resumed.borrow(), [("lane-9".to_owned(), 1005.0)]);
    let p = moves(&common, PARKED);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0]["why"], "error: the gate's first pass refused");
    assert_eq!(moves(&common, UNPARKED)[0]["why"], ASKED);
    assert!(!resume_path(&common).exists());
    // An error that no `owed` line has said is said once.
    let o = owed(&common);
    assert_eq!(o.len(), 1);
    assert_eq!(o[0]["why"], WHY);
    assert!(o[0]["line"]
        .as_str()
        .unwrap()
        .contains("builders are still dispatched"));
    assert!(o[0]["line"]
        .as_str()
        .unwrap()
        .ends_with(": the gate's first pass refused"));
    // No `stop` line is written for the error, since the runner never ended and its supervisor must read no death.
    let stops: Vec<Value> = log::read(&common)
        .iter()
        .filter(|l| l["event"] == "stop")
        .cloned()
        .collect();
    assert_eq!(stops.len(), 1);
    assert_eq!(stops[0]["why"], "make lane-stop");
}

// A resume that fails at the start is parked too, and the parked batch holds the idle clock.
// Asserts POOL_TREES_KEPT_BUSY.parked_batch_still_dispatches.
#[test]
fn a_failing_resume_at_the_start_parks_its_batch_and_holds_the_idle_clock() {
    let dir = super::stand_in::repo("lane-parked-start");
    let common = dir.path().join(".git");
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    dispatch(dir.path(), "runner");
    log::append(
        &common,
        "t",
        "batch",
        &json!({"batch": "lane-3", "changes": ["fffffff6"]}),
    )
    .unwrap();
    let line = "lane: batch lane-3: make land's first pass refused at attempt 4 - the runner stopped, the batch open";
    // The step wrote an `owed` line of its own whose text is the error, so it is not said again.
    log::append(
        &common,
        "t",
        "owed",
        &json!({"batch": "lane-3", "stopped": true, "line": line}),
    )
    .unwrap();
    let clock = Cell::new(1000.0);
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        if clock.get() >= 1010.0 {
            std::fs::write(stop_path(&common), "8").unwrap();
        }
    };
    let now = || clock.get();
    let hand_ins = BTreeSet::new;
    let mut resume = |_: &log::Batch, _: &[String]| Err(line.to_owned());
    let steps = Cell::new(0);
    let mut step = || {
        steps.set(steps.get() + 1);
        Ok(false)
    };
    let unmoved = || None;
    let mut run = Run {
        common: &common,
        pid: 8,
        idle_s: 2.0,
        poll_s: 1.0,
        now: &now,
        sleep: &sleep,
        hand_ins: &hand_ins,
        resume: &mut resume,
        step: &mut step,
        built: "",
        moved: &unmoved,
    };
    assert_eq!(work(&mut run).unwrap(), "make lane-stop");
    assert_eq!(steps.get(), 0);
    // The count above is the step's own: one called by hand is counted.
    assert_eq!((step(), steps.get()), (Ok(false), 1));
    assert_eq!(owed(&common).len(), 1);
    assert_eq!(moves(&common, PARKED)[0]["why"], format!("error: {line}"));
}

// At the knob's default the error still ends the runner with a `stop` line that names it, for the supervisor to act on.
// Asserts POOL_TREES_KEPT_BUSY.parked_batch_still_dispatches.
#[test]
fn at_the_session_s_dispatch_a_failing_step_still_ends_the_runner() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-parked-session");
    let common = dir.path().join(".git");
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    dispatch(dir.path(), "session");
    let clock = Cell::new(1000.0);
    let (now, sleep) = (|| clock.get(), |s: f64| clock.set(clock.get() + s));
    let hand_ins = BTreeSet::new;
    let mut resume = |_: &log::Batch, _: &[String]| Ok(());
    let mut step = || Err("raised".to_owned());
    let unmoved = || None;
    // The runner ends before its first sleep and has no batch to resume, so each of those closures is called once by hand.
    let batch = log::Batch {
        id: "lane-1".to_owned(),
        changes: Vec::new(),
        lines: Vec::new(),
        state: log::BatchState::Landed,
    };
    assert_eq!(resume(&batch, &[]), Ok(()));
    sleep(1.0);
    assert!((clock.get() - 1001.0).abs() < 0.001);
    let mut run = Run {
        common: &common,
        pid: 9,
        idle_s: 2.0,
        poll_s: 1.0,
        now: &now,
        sleep: &sleep,
        hand_ins: &hand_ins,
        resume: &mut resume,
        step: &mut step,
        built: "",
        moved: &unmoved,
    };
    assert_eq!(work(&mut run).unwrap_err(), "raised");
    assert!(moves(&common, PARKED).is_empty());
    assert_eq!(log::read(&common).last().unwrap()["why"], "error: raised");
}

// A parked batch is taken up on a request that names its runner (one that names another is left there) or when the commits it was
// parked at have moved, and not otherwise.
// Asserts POOL_TREES_KEPT_BUSY.parked_batch_still_dispatches.
#[test]
fn a_parked_batch_is_taken_up_by_its_runner_s_request_or_moved_heads() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-unpark");
    let common = dir.path();
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    assert_eq!(unpark(common, 7, "a b", "a b").unwrap(), None);
    std::fs::write(resume_path(common), "6").unwrap();
    assert_eq!(unpark(common, 7, "a b", "a b").unwrap(), None);
    assert!(resume_path(common).exists());
    assert_eq!(unpark(common, 7, "a b", "a c").unwrap(), Some(MOVED));
    std::fs::write(resume_path(common), "7\n").unwrap();
    assert_eq!(unpark(common, 7, "a b", "a b").unwrap(), Some(ASKED));
    assert!(!resume_path(common).exists());
    // A log that cannot be written is the error.
    let bad = dir.path().join("no-dir");
    std::fs::write(&bad, "").unwrap();
    assert!(unpark(&bad, 7, "a", "b").is_err());
    assert!(park(&bad, 7, "e", String::new()).is_err());
}

// `make lane-start` with a live runner asks for its parked batch, and only for a parked one.
// Asserts POOL_TREES_KEPT_BUSY.parked_batch_still_dispatches.
#[test]
fn a_start_over_a_live_runner_asks_its_parked_batch_up() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-ask");
    let common = dir.path();
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    log::append(common, "t", "start", &json!({"pid": 7})).unwrap();
    assert_eq!(ask(common, 7), None);
    park(common, 7, "e", String::new()).unwrap();
    assert_eq!(
        ask(common, 7).unwrap(),
        "lane: its parked batch is taken up at its next poll\n"
    );
    assert_eq!(std::fs::read_to_string(resume_path(common)).unwrap(), "7");
    // A request that cannot be written is said.
    std::fs::remove_file(resume_path(common)).unwrap();
    std::fs::create_dir_all(resume_path(common).join("x")).unwrap();
    assert!(ask(common, 7).unwrap().contains("could not be asked up"));
}
