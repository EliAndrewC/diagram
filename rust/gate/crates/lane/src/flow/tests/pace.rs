// The look at finished tasks is started by the runner's ends, its reader too, and its answers taken, with nobody woken and nothing held back.

use l7r_gate_core::record::repo::utc_now;
use l7r_lane::tiers::{set, By, RUN_DISPATCH};

use super::World;
use crate::dispatch::builder::SHELL;
use crate::dispatch::run::ends;
use crate::dispatch::run::pace::{ASKED, CLOSED, LOOKED};
use crate::dispatch::PROGRAM;
use crate::log;

// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_look_goes_from_its_start_to_its_answers_and_wakes_nobody() {
    let w = World::new("flow-pace");
    let now = utc_now();
    let by = By {
        why: "the flow of S1927",
        who: "test",
        utc: &now,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let (stub, shell) = (w.root.join("stub"), w.root.join("shell"));
    l7r_gate_core::write_executable(&stub, "#!/bin/sh\necho 'moved-s: NOTE S1'\n");
    // the coordinator's shell, in which `make pace` leaves its row
    let rows = l7r_text::names::lane_dir(&w.common).join("pace.jsonl");
    let id = serde_json::json!({"id": "check-1"});
    log::append(
        &w.common,
        &now,
        l7r_gate_lane_tier::snapshot::promoted::EVENT,
        &id,
    )
    .unwrap();
    std::fs::create_dir_all(rows.parent().unwrap()).unwrap();
    let script = format!(
        "#!/bin/sh\ncase \"$2\" in *'make -s pace '*) echo '{{\"utc\":\"{now}\",\"past\":{{\"moved-s\":1}}}}' > '{}';; esac\n",
        rows.display()
    );
    l7r_gate_core::write_executable(&shell, &script);
    let env = |k: &str| match k {
        PROGRAM => Some(stub.to_string_lossy().into_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    let made = |m: &str| log::read(&w.common).iter().any(|l| l["move"] == m);
    // the row is written by a program let go, so the sweeps go on until it is there
    for _ in 0..400 {
        let _ = ends(&w.common, &env, &now, std::path::Path::new("/proc"));
        if made(CLOSED) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    assert!(made(LOOKED) && made(ASKED) && made(CLOSED));
    assert!(l7r_lane::lane_wake::take_unread_split(&w.common).is_empty());
}
