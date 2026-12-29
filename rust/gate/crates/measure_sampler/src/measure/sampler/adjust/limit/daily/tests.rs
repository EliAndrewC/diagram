use serde_json::json;

use crate::measure::sampler::adjust::limit::{tell, WHY};

const GIB: u64 = 1 << 30;

// Would catch the change of every night and morning told to the GM as news, as at 6 AM on 2026-12-26, and any other change of the limit kept
// from them.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn the_day_s_own_change_is_recorded_and_told_to_nobody() {
    // midnight by the GM's clock
    let day = 1_798_261_200;
    let run = |hour_min: (u64, u64), from: u64, to: u64| {
        let dir = karo_os::tempdir::TempDir::new("adjust-limit-daily");
        let at = day + hour_min.0 * 3600 + hour_min.1 * 60;
        let limits = (Some(from * GIB), Some(to * GIB));
        let said = tell(&dir, at, limits, (12, 12, 12), (0, 0)).unwrap();
        let log = std::fs::read_to_string(dir.join("karo-lane/lane.jsonl")).unwrap();
        let line: serde_json::Value = serde_json::from_str(&log).unwrap();
        assert_eq!((&line["why"], &line["to"]), (&json!(WHY), &json!(to * GIB)));
        let wakes = karo_lane::lane_wake::owes(&dir);
        assert_eq!(said.contains("Tell the GM this"), wakes, "{said}");
        wakes
    };
    for (at, from, to) in [
        ((1, 0), 10, 12),
        ((1, 46), 10, 12),
        ((6, 1), 12, 10),
        ((5, 1), 12, 10),
    ] {
        assert!(!run(at, from, to), "{at:?}");
    }
    for (at, from, to) in [
        ((1, 0), 12, 10),
        ((6, 1), 10, 8),
        ((6, 1), 12, 8),
        ((13, 7), 10, 12),
        ((7, 0), 12, 10),
    ] {
        assert!(run(at, from, to), "{at:?} {from} {to}");
    }
}
