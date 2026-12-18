// THE VALIDATION SWITCH IN THE RUNNER'S LOOP (489 T08): with `validation` `off` a start resumes no open batch - parked, its lines
// untouched, the runner running on for the run list's builders - and the switch turned `on` under the running runner resumes it
// at the next poll, as a start would.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::path::Path;

use serde_json::json;

use super::{log, work, Run};

fn switch(clone: &Path, to: &str) {
    std::fs::create_dir_all(clone.join("docs/settings")).unwrap();
    let record = json!({"validation": {"state": to, "why": "the GM: main can wait", "who": "t", "utc": "2026-12-17T19:00:00Z"}});
    std::fs::write(clone.join(l7r_shared::switches::FILE), record.to_string()).unwrap();
}

// RED FIRST (489 T08): the old loop resumed the open batch at its start, the switch unread.
#[test]
fn validation_off_parks_the_open_batch_at_the_start_and_on_again_resumes_it() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-validation");
    let common = dir.path().join(".git");
    log::append(
        &common,
        "2026-12-17T18:00:00Z",
        "batch",
        &json!({"batch": "lane-569", "changes": ["aaaaaaa1"]}),
    )
    .unwrap();
    switch(dir.path(), "off");
    let clock = Cell::new(1000.0);
    let (now, sleep) = (|| clock.get(), |s: f64| clock.set(clock.get() + s));
    let hand_ins = BTreeSet::new;
    let resumed = RefCell::new(Vec::new());
    let mut resume = |b: &log::Batch, _: &[String]| {
        resumed.borrow_mut().push((b.id.clone(), clock.get()));
        Ok(())
    };
    // the second step turns the switch on, as `make tiers SET=validation=on` would while the runner runs
    let steps = Cell::new(0);
    let mut step = || {
        steps.set(steps.get() + 1);
        if steps.get() == 2 {
            switch(dir.path(), "on");
        }
        Ok(false)
    };
    let unmoved = || None;
    let mut run = Run {
        common: &common,
        pid: 7,
        idle_s: 5.0,
        poll_s: 1.0,
        now: &now,
        sleep: &sleep,
        hand_ins: &hand_ins,
        resume: &mut resume,
        step: &mut step,
        built: "",
        moved: &unmoved,
    };
    assert_eq!(work(&mut run).unwrap(), "idle");
    let start = log::read(&common)
        .to_vec()
        .into_iter()
        .find(|l| l["event"] == "start")
        .unwrap();
    assert_eq!(start["why"], "make lane-start");
    // resumed once, at the poll after the switch went on (t = 1002), never at the start
    assert_eq!(*resumed.borrow(), [("lane-569".to_owned(), 1002.0)]);
}
