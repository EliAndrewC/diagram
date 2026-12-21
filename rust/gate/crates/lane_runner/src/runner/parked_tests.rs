// A FAILED STEP PARKS ITS BATCH, THE RUNNER DISPATCHING ON (499 T39, `parked.rs`): at `run-dispatch` `runner` a step or resume
// that fails ends no runner - lane-628's refusals (attempts 4-17, 2026-12-20) ended it each time, and with it every run-list
// sweep, so no builder was started for hours. These would catch a loop that ends on the error again, one that steps a parked
// batch, one that is never taken up, and a session told twice or not at all.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{json, Value};

use super::parked::{
    ask, park, parked_in, resume_path, unpark, ASKED, MOVED, PARKED, UNPARKED, WHY,
};
use super::{log, stop_path, work, Run};

// The clone's `run-dispatch` knob set to `to`.
fn dispatch(clone: &Path, to: &str) {
    std::fs::create_dir_all(clone.join("docs/settings")).unwrap();
    let record = json!({"run-dispatch": {"state": to, "why": "the GM: dispatch apart", "who": "t", "utc": "2026-12-21T00:00:00Z"}});
    std::fs::write(clone.join(l7r_lane::switches::FILE), record.to_string()).unwrap();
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

// The loop at `run-dispatch` `runner`: the second step opens lane-9 and fails; the runner lives on, stepping nothing while it is
// parked, until the fifth sleep asks it up (`make lane-start`'s request) and the seventh asks it to stop.
#[test]
fn a_failing_step_parks_its_batch_and_the_runner_lives_on_until_it_is_taken_up() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-parked");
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
        // an idle bound past which an unparked runner would have ended: parked, the clock is held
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
    // stepped at 1000 and 1001 (failed), none from 1002 to 1004 parked, the request read at 1005, stepped again till the stop at 1007
    assert_eq!(*steps.borrow(), [1000.0, 1001.0, 1005.0, 1006.0]);
    assert_eq!(*resumed.borrow(), [("lane-9".to_owned(), 1005.0)]);
    let p = moves(&common, PARKED);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0]["why"], "error: the gate's first pass refused");
    assert_eq!(moves(&common, UNPARKED)[0]["why"], ASKED);
    assert!(!resume_path(&common).exists());
    // an error no owed line said is said once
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
    // no `stop` line on the error: the supervisor reads none to restart, and the runner never ended
    let stops: Vec<Value> = log::read(&common)
        .iter()
        .filter(|l| l["event"] == "stop")
        .cloned()
        .collect();
    assert_eq!(stops.len(), 1);
    assert_eq!(stops[0]["why"], "make lane-stop");
}

// A resume at the start that fails is parked too, and the runner idles out on nothing, the clock held.
#[test]
fn a_failing_resume_at_the_start_parks_its_batch_and_holds_the_idle_clock() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-parked-start");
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
    // the step said its own owed line, its text the error (`attempt.rs`'s `stopped`): not said again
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
    assert_eq!(owed(&common).len(), 1);
    assert_eq!(moves(&common, PARKED)[0]["why"], format!("error: {line}"));
}

// At the knob's default the error still ends the runner, its `stop` line naming it, for the supervisor to restart.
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

// Taken up by a request naming the runner (another's is left), or by heads that moved since the park; none otherwise.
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
    // a log that cannot be written is the error
    let bad = dir.path().join("no-dir");
    std::fs::write(&bad, "").unwrap();
    assert!(unpark(&bad, 7, "a", "b").is_err());
    assert!(park(&bad, 7, "e", String::new()).is_err());
}

// Parked is the runner's newest park, move or start: a later start, or an unpark, ends it; another pid's lines are not its.
#[test]
fn parked_reads_the_runner_s_newest_park_unpark_or_start() {
    let park_l = json!({"event": "move", "move": PARKED, "pid": 7});
    let unpark_l = json!({"event": "move", "move": UNPARKED, "pid": 7});
    let start = json!({"event": "start", "pid": 7});
    let other = json!({"event": "start", "pid": 8});
    assert!(parked_in(
        &[start.clone(), park_l.clone(), other.clone()],
        7
    ));
    assert!(!parked_in(&[park_l.clone(), unpark_l], 7));
    assert!(!parked_in(&[park_l.clone(), start], 7));
    assert!(!parked_in(&[park_l], 8));
    assert!(!parked_in(&[other], 7));
}

// `make lane-start` over a live runner asks its parked batch up, and only a parked one.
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
    // a request that cannot be written is said
    std::fs::remove_file(resume_path(common)).unwrap();
    std::fs::create_dir_all(resume_path(common).join("x")).unwrap();
    assert!(ask(common, 7).unwrap().contains("could not be asked up"));
}
