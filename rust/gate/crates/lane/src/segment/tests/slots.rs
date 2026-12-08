//! 470 T150 (the GM 2026-12-05: "before showing me the promoting stats and the validating stats, I would like to see something like 3
//! builder slots"): the line opens with the builder slots the system allows - the recorded count (`make builders-set`) lowered to
//! the living sampler's stepped one, `L7R_BUILDERS` over both, as `builder_queue::builders` reads it - never the builders active.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{put, repo};
use serde_json::json;

use crate::lane::tests::ask;

/// The whole line, its slots included (the module's `segment` takes them off).
fn whole(dir: &Path) -> String {
    let said = ask(&["segment"], dir);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    said.stdout
}

/// `n` builder slots as the line reads them, `L7R_BUILDERS` over `n` where the test's own process names one.
pub(super) fn head(n: usize) -> String {
    let n = std::env::var("L7R_BUILDERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(n);
    format!("{}{}", super::super::slots(n), super::super::SEP)
}

/// This process, as the sampler's pid file names a living sampler: its pid and start time.
fn me() -> String {
    let pid = std::process::id();
    let proc_stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
    let start = proc_stat
        .rsplit_once(')')
        .unwrap()
        .1
        .split_whitespace()
        .nth(19)
        .unwrap()
        .to_owned();
    format!("{pid} {start}")
}

#[test]
fn the_line_opens_with_the_recorded_slots_lowered_to_the_living_sampler_s_step_never_the_builders_active(
) {
    let dir = repo("lane-segment-slots");
    let root = dir.path();
    let rest = "promotion queue empty · validation queue empty\n";
    // no record: the knob's default, 4
    assert_eq!(whole(root), format!("{}{rest}", head(4)));
    // the recorded count (make builders-set N=3), in the clone and in the coordinator's tree the registry below names
    let record = |n: &str| {
        let text = json!({"builders": {"state": n}}).to_string();
        put(root, "docs/settings/switches.json", &text);
        put(root, "coordinator/docs/settings/switches.json", &text);
    };
    record("3");
    assert_eq!(whole(root), format!("{}{rest}", head(3)));
    // two trees held by builders in flight: the slots, not the builders active
    super::pool(root, "HEAD");
    assert_eq!(whole(root), format!("{}{rest}", head(3)));
    // a step the sampler wrote with no living sampler is not read; a living one lowers the count
    put(
        root,
        ".git/l7r-builders-auto.json",
        &json!({"count": 2}).to_string(),
    );
    assert_eq!(whole(root), format!("{}{rest}", head(3)));
    put(root, ".git/l7r-sampler.pid", &me());
    assert_eq!(whole(root), format!("{}{rest}", head(2)));
    // never raised past the recorded count
    put(
        root,
        ".git/l7r-builders-auto.json",
        &json!({"count": 5}).to_string(),
    );
    assert_eq!(whole(root), format!("{}{rest}", head(3)));
    // one slot in the singular
    record("1");
    assert!(whole(root).starts_with(&head(1)));
}

#[test]
fn one_slot_reads_in_the_singular_and_more_in_the_plural() {
    use super::super::slots;
    assert_eq!(
        (slots(0), slots(1), slots(3)),
        (
            "0 build slots".to_owned(),
            "1 build slot".to_owned(),
            "3 build slots".to_owned()
        )
    );
}
