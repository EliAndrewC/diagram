// THE VALIDATION SWITCH AT THE BATCH STEP (489 T08; the GM 2026-12-17: "builders can be started from the run list while promotion
// is turned on, even if validation is turned off"): with `validation` `off` the step forms no batch and writes no line, a batch
// already open is parked as it stands - no fix-up's commit or attempt taken - and once the switch is `on` again the step forms and
// lands as before.

use l7r_shared::tiers;

use super::*;

fn switch(w: &World, to: &str) {
    let by = tiers::By {
        why: "the GM: main can wait",
        who: "t",
        utc: "2026-12-17T19:00:00Z",
    };
    tiers::set(&w.clone, tiers::VALIDATION, to, by).unwrap();
}

// RED FIRST (489 T08): the old step formed and landed the batch with validation off.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn validation_off_forms_no_batch_and_writes_no_line_and_on_again_lands_as_before() {
    let w = world("lane-run-validation");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    switch(&w, "off");
    let l = lane_of(&w);
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before, "{:?}", w.lane());
    // a batch left open is parked: its lines untouched however often the step runs
    let batch = json!({"batch": "lane-9", "changes": [one]});
    log::append(&w.common, "2026-12-17T18:00:00Z", "batch", &batch).unwrap();
    let parked = w.lane();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane(), parked);
    // on again: the open batch is the step's once more (here ended by hand, as `make lane-end` would), and the hand-in lands
    let stop = json!({"batch": "lane-9", "why": "the test ends it"});
    log::append(&w.common, "2026-12-17T18:00:01Z", "stop", &stop).unwrap();
    switch(&w, "on");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.origin_holds("a.txt"), "a");
    // the landing the switch let through ticks nothing: the box stands as the hand-in left it
    let tasks = w.origin_holds("specs/461-x/tasks.md");
    assert!(tasks.starts_with("- [ ] T01 one\n"), "{tasks}");
}
