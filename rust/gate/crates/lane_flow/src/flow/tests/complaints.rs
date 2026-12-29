// A complaint of the GM's that stands open goes to the runner's agent for its state, and its hour's tick is made, with nobody woken.

use karo_gate_core::record::repo::utc_now;
use karo_lane::tiers::{set, By, RUN_DISPATCH};

use super::World;
use crate::dispatch::builder::SHELL;
use crate::dispatch::run::complaints::{ASKED, TICKED};
use crate::dispatch::run::ends;
use crate::dispatch::PROGRAM;
use crate::log;

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_complaint_is_carried_by_the_runner_and_wakes_nobody() {
    let w = World::new("flow-complaints");
    let now = utc_now();
    let by = By {
        why: "the flow of S1842",
        who: "test",
        utc: &now,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let row = format!("{{\"since\":\"{now}\",\"state\":\"open\"}}\n");
    std::fs::write(w.common.join("karo-complaints.jsonl"), row).unwrap();
    let (stub, shell, ran) = (
        w.root.join("stub"),
        w.root.join("shell"),
        w.root.join("ran"),
    );
    karo_gate_core::write_executable(&stub, "#!/bin/sh\necho 'Number chosen.'\n");
    let script = format!("#!/bin/sh\necho \"$2\" >> '{}'\n", ran.display());
    karo_gate_core::write_executable(&shell, &script);
    let env = |k: &str| match k {
        PROGRAM => Some(stub.to_string_lossy().into_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    // twice: the second sweep starts nothing over
    for _ in 0..2 {
        let _ = ends(&w.common, &env, &now, std::path::Path::new("/proc"));
    }
    let lines = log::read(&w.common).to_vec();
    let count = |m: &str| lines.iter().filter(|l| l["move"] == m).count();
    assert_eq!((count(TICKED), count(ASKED)), (1, 1));
    let asked = std::fs::read_to_string(&ran).unwrap();
    assert_eq!(asked.matches("make complaint-tick\n").count(), 1);
    assert!(karo_lane::lane_wake::take_unread_split(&w.common).is_empty());
}
