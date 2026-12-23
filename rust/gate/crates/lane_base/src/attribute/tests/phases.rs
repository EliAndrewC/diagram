// What a gate's phases left unnamed (501 T77, `attribute::phases`).

use serde_json::json;
use std::path::Path;

use crate::attribute::phases::{suites, unread};
use crate::attribute::{reds, Red};
use crate::place::Place;

// The reds of `output` beside a red Phase line of `step` in `lib`.
fn read(step: &str, output: &str) -> Vec<Red> {
    let line = json!({"ev": "Phase", "step": step, "t0": "2", "t1": "3", "code": 1, "clone": "/t", "crates": ["lib"]});
    let events = [line];
    reds(
        &events,
        ("1", "9"),
        &Place::read(Path::new("/t"), &events),
        output,
    )
}

fn phases(step: &str, output: &str) -> Vec<String> {
    let said = unread(output, &read(step, output));
    said.iter()
        .filter_map(|u| u.split(' ').nth(1).map(str::to_owned))
        .collect()
}

#[test]
fn a_failed_phase_no_red_is_of_is_unread_and_one_a_red_names_is_not() {
    let failed = |of: &str| format!("\u{1b}[1mGATE FAILED: {of}\u{1b}[0m (every phase ran)\n");
    assert_eq!(phases("lint", &failed("static hooks-test")), ["hooks-test"]);
    assert_eq!(
        phases("lint", &failed("static format counters-inert")),
        ["format", "counters-inert"]
    );
    assert!(phases("format", &failed("format")).is_empty());
    let suite = "HOOK TESTS FAILED: g.sh.5\n".to_owned();
    assert_eq!(
        phases("x", &(suite + &failed("static hooks-test"))),
        ["static"]
    );
    // a Rust test's message names a path of static's, a shell check's finding one of hooks-test's
    let rust = "thread 't' panicked at gate/a.rs:1:1:\nrust/b.rs is wrong\n\n".to_owned();
    assert_eq!(
        phases("x", &(rust + &failed("static hooks-test"))),
        ["hooks-test"]
    );
    let check = "pipe-race: scripts/a.sh:3: a race\nhooks-test FAILED: pipe-race\n".to_owned();
    assert_eq!(
        phases("x", &(check + &failed("static hooks-test"))),
        ["static"]
    );
}

#[test]
fn a_green_gate_and_a_preflight_s_refusal_leave_no_phase_unread() {
    assert!(phases("lint", "gate green\n").is_empty());
    assert!(phases("lint", "GATE FAILED: preflight (fix it and re-run)\n").is_empty());
}

#[test]
fn a_red_suite_is_named_once_by_its_kept_log_a_shard_its_own() {
    let line = "\u{1b}[1mHOOK TESTS FAILED: g.sh.5 (whole log kept: /c/a.log)\u{1b}[0m\n";
    let text = format!("{line}{line}HOOK TESTS FAILED: h.sh\nother\n");
    assert_eq!(suites(&text), ["hooks g.sh.5 (log /c/a.log)", "hooks h.sh"]);
}

// Catches a promotion's red joined test build (502 T51) naming every change under its family, where the red crate's own line after it
// names the culprit alone.
#[test]
fn a_red_joined_build_is_no_unit_and_the_red_crate_s_own_line_places_its_change() {
    let (a, b) = ("2026-11-28T03:01:00.000Z", "2026-11-28T03:02:00.000Z");
    let red = |crates: &[&str]| super::phase("build", 101, a, b, "/lane", crates);
    let events = [
        red(&["rust/gate/crates/land", "rust/gate/crates/lane"]),
        red(&["rust/gate/crates/lane"]),
    ];
    let read = super::reds(&events, super::SPAN, &super::at("/lane"), "");
    let units: Vec<&str> = read.iter().map(|r| r.unit.as_str()).collect();
    assert_eq!(units, ["rust/gate/crates/lane build"]);
    let innocent = super::change(&["rust/gate/crates/land/src/x.rs"], &["T01"]);
    let culprit = super::change(&["rust/gate/crates/lane/src/y.rs"], &["T02"]);
    let placed = vec![(1, vec!["rust/gate/crates/lane build".to_owned()])];
    assert_eq!(
        super::attribute(&read, &[innocent, culprit]),
        super::Verdict::Placed(placed)
    );
}
