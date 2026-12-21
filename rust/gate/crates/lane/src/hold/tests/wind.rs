// THE WIND-DOWN (477 T751): `make lane-hold WIND_DOWN=1` recorded on the hold and its log line, said with the runner it parks, and
// `make lane` naming the park in place of the batch's finish; a plain hold under the pool's pause is a wind-down too.

use std::path::Path;

use l7r_gate_core::ci::fixtures::repo;
use l7r_lane::lane_hold;
use serde_json::json;

use super::super::{hold, now, status_line};
use super::{fake_exe, words};
use crate::log;
use crate::runner;

// Asserts LANE_HOLD_RELEASED.wind_down_parks.
#[test]
fn a_wind_down_hold_is_recorded_and_says_the_runner_parks_its_batch_in_flight() {
    let dir = repo("lane-hold-wind-down");
    let common = dir.path().join(".git");
    let exe = fake_exe(dir.path());
    assert_eq!(runner::start(&common, &exe, "setsid", 5.0).code, 0);
    let pid = crate::locks::holder(&common).unwrap();
    let env = |k: &str| match k {
        "REASON" => Some("the GM's filesystem cutover".to_owned()),
        "WHO" => Some("the coordinator".to_owned()),
        "WIND_DOWN" => Some("1".to_owned()),
        _ => None,
    };
    let said = crate::lane::cli(
        &words(&["hold"]),
        dir.path(),
        Path::new("/no/such/l7r-gate"),
        &env,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("lane: winding down (the lane is wound down by make lane-hold WIND_DOWN=1 (by the coordinator: the GM's filesystem cutover)): the runner parks its batch in flight before its next gate attempt or builder launch - no new gate, fix-up or run-list builder; make lane-release starts it again on the batch where it stopped\n"), "{}", said.stdout);
    assert!(said.stdout.ends_with(&format!(
        "lane: the runner (pid {pid}) parks at its next safe point (make lane shows it; make lane-stop NOW=1 TIER=lane ends it at once)\n"
    )));
    assert!(lane_hold::read(&common).unwrap().wind_down);
    let line = log::read(&common).last().cloned().unwrap();
    assert_eq!(
        (&line["event"], &line["wind_down"]),
        (&json!("hold"), &json!(true))
    );
    assert!(status_line(&common, now()).ends_with(
        "; the runner parks its batch in flight at its next safe point (a wind-down)\n"
    ));
    assert_eq!(runner::stop(&common, true, 5.0).code, 0);
    lane_hold::remove(&common).unwrap();
    // a plain hold, no runner: no wind-down said, and its log line carries no wind_down
    let plain = hold(&common, dir.path(), Some("a landing by hand"), None, 0.0);
    assert!(!plain.stdout.contains("winding down"), "{}", plain.stdout);
    assert!(log::read(&common)
        .last()
        .cloned()
        .unwrap()
        .get("wind_down")
        .is_none());
}

// A step or resume parked for the wind-down (`lane_batch/src/run/park.rs`) ends the runner's loop as the hold itself does: its `stop` line
// `why` `make lane-hold`, never an `error:` the supervisor would restart; any other error is still the step's error.
// Asserts LANE_HOLD_RELEASED.wind_down_parks.
#[test]
fn a_parked_step_or_resume_ends_the_runner_as_the_hold_does() {
    use std::cell::Cell;
    use std::collections::BTreeSet;

    use crate::locks::HELD;
    use crate::run::park::PARKED;
    use crate::runner::Run;

    let dir = l7r_gate_core::ci::fixtures::scratch("lane-hold-parked");
    let common = dir.path();
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    let clock = Cell::new(1000.0);
    let now_at = || clock.get();
    let sleep = |s: f64| clock.set(clock.get() + s);
    let hand_ins = BTreeSet::new;
    let parked = || {
        Err(format!(
            "{PARKED}: batch lane-3 parked before a gate attempt (a test)"
        ))
    };
    let ask = |resume: &mut crate::runner::Resume,
               step: &mut dyn FnMut() -> Result<bool, String>| {
        let mut run = Run {
            common,
            pid: 9,
            idle_s: 1000.0,
            poll_s: 10.0,
            now: &now_at,
            sleep: &sleep,
            hand_ins: &hand_ins,
            resume,
            step,
            built: "",
            moved: &|| None,
        };
        let out = crate::runner::work(&mut run);
        (
            out,
            log::read(common).last().cloned().unwrap()["why"].clone(),
        )
    };
    let mut ok_resume = |_: &log::Batch, _: &[String]| Ok(());
    let (out, why) = ask(&mut ok_resume, &mut || parked().map(|()| true));
    assert_eq!((out, why), (Ok(HELD.to_owned()), json!(HELD)));
    // any other error is the step's, as before
    let (out, why) = ask(&mut ok_resume, &mut || Err("lane: a refusal".to_owned()));
    assert_eq!(
        (out, why),
        (
            Err("lane: a refusal".to_owned()),
            json!("error: lane: a refusal")
        )
    );
    // a resume parked: an open batch, its resume ending the loop the same way
    log::append(
        common,
        "t",
        "batch",
        &json!({"batch": "lane-3", "changes": ["fffffff6"]}),
    )
    .unwrap();
    let mut parked_resume = |_: &log::Batch, _: &[String]| parked();
    let (out, why) = ask(&mut parked_resume, &mut || Ok(false));
    assert_eq!((out, why), (Ok(HELD.to_owned()), json!(HELD)));
    let mut failed_resume = |_: &log::Batch, _: &[String]| Err("lane: no tree".to_owned());
    let (out, _) = ask(&mut failed_resume, &mut || Ok(false));
    assert_eq!(out, Err("lane: no tree".to_owned()));
}
