// A correction of the GM's that stands open goes from its row to the runner's one helper, and from the helper's end to the day's close, with
// nobody woken.

use std::time::{Duration, Instant};

use karo_gate_core::record::repo::utc_now;
use karo_lane::tiers::{set, By, RUN_DISPATCH};

use super::World;
use crate::dispatch::builder::SHELL;
use crate::dispatch::run::ends;
use crate::dispatch::run::misses::{ASKED, CLOSED};
use crate::dispatch::PROGRAM;
use crate::log;

// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_correction_is_answered_by_the_runner_s_helper_and_wakes_nobody() {
    let w = World::new("flow-misses");
    let now = utc_now();
    let by = By {
        why: "the flow of S1791",
        who: "test",
        utc: &now,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let row = format!("{{\"utc\":\"{now}\",\"state\":\"open\"}}\n");
    std::fs::write(w.common.join("karo-question-misses.jsonl"), row).unwrap();
    let (stub, shell, ran) = (
        w.root.join("stub"),
        w.root.join("shell"),
        w.root.join("ran"),
    );
    karo_gate_core::write_executable(&stub, "#!/bin/sh\necho 'All answered.'\n");
    let script = format!("#!/bin/sh\necho \"$2\" >> '{}'\n", ran.display());
    karo_gate_core::write_executable(&shell, &script);
    let env = |k: &str| match k {
        PROGRAM => Some(stub.to_string_lossy().into_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    let count = |m: &str| {
        let lines = log::read(&w.common).to_vec();
        lines.iter().filter(|l| l["move"] == m).count()
    };
    let until = Instant::now() + Duration::from_secs(20);
    while count(CLOSED) == 0 && Instant::now() < until {
        let _ = ends(&w.common, &env, &now, std::path::Path::new("/proc"));
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!((count(ASKED), count(CLOSED)), (1, 1));
    let asked = std::fs::read_to_string(&ran).unwrap();
    let day = format!("make question-day SINCE={now} FAILED=''\n");
    assert_eq!(asked.matches(&day).count(), 1);
    assert!(karo_lane::lane_wake::take_unread_split(&w.common).is_empty());
}
