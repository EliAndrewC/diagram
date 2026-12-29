// The host's io and the build-slot waits are reported, not deciding. The io was measured: a high reading went with no slower builder, and a
// step down did not lower it. The waits were not measured: `count_recorded` lets no wait send a count back. Neither steps the count down or
// holds a step up, and both stand among a step's figures.

use serde_json::json;

use super::super::{Adjuster, MEM_UP_S};
use super::{append, pool_with, wait_line};
use karo_lane::builder_auto;

// Would catch either reading put back among those that decide, or left out of what a step records.
// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn high_host_io_and_slot_waits_step_nothing_down_hold_no_step_up_and_stand_in_its_figures() {
    let dir = karo_os::tempdir::TempDir::new("adjust-reported");
    let common = dir.join("git");
    pool_with(&common, &["c-t1"]);
    // 2026-11-26T12:00:00Z
    let t: u64 = 1_795_694_400;
    let row = |cores: f64| {
        json!({"held": ["461 T1"], "host": {"io_full": [0.0, 0.0, 13.6]},
            "others": [{"id": "d0f463e1a723", "cpu_cores": cores}]})
    };
    let mut a = Adjuster::new();
    assert_eq!(a.after(&common, &mut row(0.1), t, 5, 10), None);
    // one tree waiting on a build slot throughout
    append(
        &common.join("karo-events/461-landing-lane.jsonl"),
        &wait_line(
            "c-t1",
            "2026-11-26T12:00:00Z",
            "2026-11-26T12:40:00Z",
            false,
        ),
    );
    let mut said = Vec::new();
    for i in 1..=2 * MEM_UP_S / 10 {
        // another container busy at one sample alone: the only step down there is
        let mut row = row(if i == 60 { 3.0 } else { 0.1 });
        said.extend(a.after(&common, &mut row, t + i * 10, 5, 10));
    }
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].contains("builders 5 -> 4 (ceiling 5): another container"));
    assert!(said[1].contains("builders 4 -> 5 (ceiling 5): no other container busy for 5 min"));
    let figures = &builder_auto::record(&common).unwrap()["figures"];
    assert_eq!(figures["host"]["io_full"][2], 13.6);
    assert!(figures["slot_wait"]["per_tree_hour"].as_f64().unwrap() > 50.0);
}
