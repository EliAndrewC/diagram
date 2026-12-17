// THE WIND-DOWN'S PARK, end to end (feature 477 T751; `runner/run/park.rs`): under a hold that winds the lane down, the batch in
// flight parks before its gate - one `park` line, no `run` line, the batch left open - and once the hold is lifted its resume lands
// it from where it stood. A plain hold with no pause parks nothing (the batch finishes, as before). WHY: on 2026-12-17 a held
// lane's runner went on to dispatch fix-up r605 about 10 minutes after the hold, and ran further gates, during the GM's cutover.

use l7r_shared::lane_hold::{self, Hold};

use super::super::park::{parked, PARKED};
use super::*;

fn wound(w: &World, wind_down: bool) {
    let h = Hold {
        utc: "2026-12-17T16:14:00Z".to_owned(),
        reason: "the GM's filesystem cutover".to_owned(),
        who: "the coordinator".to_owned(),
        wind_down,
    };
    lane_hold::write(&w.common, &h).unwrap();
}

#[test]
fn a_wind_down_parks_the_batch_before_its_gate_and_its_resume_lands_it_after_the_release() {
    let w = world("lane-park-wind-down");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    wound(&w, true);
    let l = lane_of(&w);
    let err = step(&l).unwrap_err();
    assert!(parked(&err), "{err}");
    assert_eq!(err, format!("{PARKED}: batch lane-1 parked before a gate attempt (the lane is wound down by make lane-hold WIND_DOWN=1 (by the coordinator: the GM's filesystem cutover)) - make lane-release starts the runner on it again"));
    let events = w.lane();
    let of = |e: &str| events.iter().filter(|x| x["event"] == e).count();
    assert_eq!((of("run"), of("park"), of("landed")), (0, 1, 0));
    let park = events.iter().find(|x| x["event"] == "park").unwrap();
    assert_eq!(
        (&park["batch"], &park["before"]),
        (&json!("lane-1"), &json!("a gate attempt"))
    );
    let b = open(&w);
    assert_eq!(b.changes, [one]);
    // the release: the resume runs the batch on as it stood, and it lands
    lane_hold::remove(&w.common).unwrap();
    resume(&l, &b, &b.changes).unwrap();
    assert!(log::batches(&w.lane()).pop().is_some_and(|b| !b.open()));
    assert_eq!(w.lane().iter().filter(|x| x["event"] == "run").count(), 1);
}

#[test]
fn a_plain_hold_parks_nothing_but_one_under_the_pool_s_pause_does_and_no_open_batch_is_named_as_none(
) {
    let w = world("lane-park-pause");
    w.hand_in("461", "T01", "a.txt", "a\n");
    let l = lane_of(&w);
    // no batch open: the park names none, and its line carries no batch
    wound(&w, true);
    let err = super::super::park::before(&l, "a gate attempt").unwrap_err();
    assert!(
        err.starts_with(&format!("{PARKED}: no batch parked before a gate attempt")),
        "{err}"
    );
    assert!(w.lane().last().unwrap().get("batch").is_none());
    // a plain hold under the pool's pause winds the lane down too
    wound(&w, false);
    assert_eq!(super::super::park::before(&l, "a gate attempt"), Ok(()));
    l7r_shared::pool_hold::pause(&w.common, "the GM's run stopped", "2026-12-17T16:00:00Z")
        .unwrap();
    let err = super::super::park::before(&l, "a gate attempt").unwrap_err();
    assert!(
        err.contains("under the pool's pause (the GM's run stopped)"),
        "{err}"
    );
    l7r_shared::pool_hold::resume(&w.common).unwrap();
    // a plain hold alone: the batch runs and lands, as it did before
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.lane().iter().filter(|x| x["event"] == "run").count(), 1);
}
