// An amendment asked by `make spec-cycle` is started by the runner's sweep, and its end wakes the session once.

use std::path::Path;
use std::time::{Duration, Instant};

use karo_gate_core::record::repo::utc_now;
use karo_gate_lane_dispatch::dispatch::run::ends;
use karo_gate_lane_dispatch::spec_cycle::sweep::PROGRAM;

use super::World;

// Would catch a sweep that no pass of the runner takes, or an ask that `lane spec-cycle` lays where the runner does not look.
// Asserts SPEC_AMENDMENT_ONE_CYCLE.one_agent_runs_loop.
#[test]
fn an_amendment_asked_for_is_run_and_its_end_said_once() {
    let w = World::new("flow-spec-cycle");
    let stub = w.root.join("stub");
    karo_gate_core::write_executable(
        &stub,
        "#!/bin/sh\necho \"spec-cycle $4: FAITHFUL at round 1\"\n",
    );
    let env = |k: &str| match k {
        PROGRAM => Some(stub.to_string_lossy().into_owned()),
        "F" => Some("900".to_owned()),
        "WHAT" | "HEADING" => Some("a point".to_owned()),
        _ => None,
    };
    let lane = |words: &[&str]| {
        let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        crate::lane::cli(
            &words,
            &w.coordinator,
            Path::new("/no/such/karo-gate"),
            &env,
        )
    };
    let none = lane(&["spec-cycle", "run", "900"]);
    assert!(
        none.stdout.contains("no ask of this feature stands"),
        "{}",
        none.stderr
    );
    let laid = lane(&["spec-cycle"]);
    assert_eq!(laid.code, 0, "{}", laid.stderr);
    let until = Instant::now() + Duration::from_secs(20);
    let mut said = Vec::new();
    while said.is_empty() && Instant::now() < until {
        let made = ends(&w.common, &env, &utc_now(), Path::new("/proc"));
        said = made
            .into_iter()
            .filter(|v| v["why"] == "spec-cycle")
            .collect();
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(said.len(), 1);
    assert_eq!(said[0]["line"], "lane: spec-cycle 900: FAITHFUL at round 1");
    let after = ends(&w.common, &env, &utc_now(), Path::new("/proc"));
    assert!(after.iter().all(|v| v["why"] != "spec-cycle"));
}
