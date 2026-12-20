// 497 T38: a builder's green check, asked again with its crates in another order, runs nothing; and the builder the runner briefs after
// it in the same held tree is told of that green and to hand in. 494 T63's third builder ran it whole again, 130 minutes, 2026-12-19.

use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_lane::tiers::{set, By, RUN_DISPATCH};
use serde_json::json;

use super::World;
use crate::dispatch::run::{sweep, DISPATCHED};
use crate::{log, moves};

const RUN: &str = "2026-12-18T08:00:00Z";

#[test]
fn a_green_check_outlives_its_builder_and_the_next_one_is_told_to_hand_in() {
    let w = World::new("flow-last-check");
    let by = By {
        why: "the flow of 497 T38",
        who: "test",
        utc: RUN,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let listed = [("900 T01".to_owned(), None)];
    l7r_lane::pool_hold::run::set(&w.common, &listed, ("the flow", RUN), (false, 2, 10)).unwrap();
    // the first builder's check, and the same one its crates turned round
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../scripts/gates/last-run.sh");
    let own = w.tree.join("scripts/gates/last-run.sh");
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::copy(script, &own).unwrap();
    let rules = w.common.join("rules.mk");
    let count = w.common.join("count");
    let recipe = format!("builder-checks:\n\t@echo ran >> {}\n", count.display());
    std::fs::write(&rules, recipe).unwrap();
    for crates in ["CRATE=b a", "CRATE=a b"] {
        let mut c = Command::new("bash");
        c.arg(&own).args(["builder-checks", crates]);
        c.current_dir(&w.tree).env("MAKEFILES", &rules);
        for name in [
            "MAKEFLAGS",
            "MAKELEVEL",
            "GIT_DIR",
            "GIT_WORK_TREE",
            "CRATE",
            "ONLY",
            "RUST_OWN",
            "L7R_GATE_KEPT_SAID",
            "L7R_RUST_FRESH",
        ] {
            c.env_remove(name);
        }
        assert!(c.status().unwrap().success());
    }
    assert_eq!(std::fs::read_to_string(&count).unwrap(), "ran\n");
    // it ends with nothing handed in, and the sweep briefs the next in the tree
    let tree = w.tree.to_string_lossy();
    let cmd = format!("printf 'BUILDER-BRIEF 900 T01 KIND=fix JOBS=1 TREE={tree}\\nREPORT to <git common dir>/l7r-reports/900-T01.md\\n'");
    let sent = json!({"move": DISPATCHED, "task": "900 T01", "run": RUN, "pid": 4242, "agent_log": "/l/1.log", "builder": tree, "marker": "run-900-T01", "report": "", "cmd": cmd});
    log::append(&w.common, RUN, moves::MOVE, &sent).unwrap();
    let stub = w.root.join("claude-stand-in");
    l7r_gate_core::write_executable(&stub, "#!/bin/sh\ncat\n");
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == crate::dispatch::PROGRAM).then(|| program.clone());
    let _ = sweep(
        &w.common,
        &env,
        "2026-12-18T09:00:00Z",
        Path::new("/no/proc"),
    );
    let lines = log::read(&w.common).to_vec();
    let again = lines.iter().rfind(|l| l["move"] == DISPATCHED).unwrap();
    let out = PathBuf::from(again["agent_log"].as_str().unwrap());
    let told = || std::fs::read_to_string(&out).unwrap_or_default();
    let want = "`make builder-checks 'CRATE=b a'` ended GREEN (exit 0)";
    assert!(
        (0..750).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            told().contains(want) && told().contains("hand in next")
        }),
        "{}",
        told()
    );
}
