// The watchdog's guard, gone or not, by its lock.

use std::cell::Cell;

use l7r_base::tempdir::TempDir;
use l7r_lane::lane_wake::watchdog::guard::LOCK;
use serde_json::json;

use super::{gone, state, KIND};

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn a_guard_gone_past_its_bound_is_said_once_an_hour_and_never_where_none_ever_ran() {
    let t = TempDir::new("lane-watchdog-guard-gone");
    let common = t.path();
    let lock = l7r_base::names::lane_dir(common).join(LOCK);
    std::fs::create_dir_all(l7r_base::names::lane_dir(common)).unwrap();
    let seen = Cell::new(1000.0);
    // no guard ever ran here: the session has no entry that starts one
    assert_eq!(gone(common, &seen, 9000.0, None), None);
    let held = l7r_base::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    assert_eq!(gone(common, &seen, 2000.0, None), None);
    assert!((seen.get() - 2000.0).abs() < 0.1);
    l7r_base::tool::flock_released(&held);
    // inside the bound of its last sight, or of the session's last write: the turn it woke may still run
    assert_eq!(gone(common, &seen, 2179.0, None), None);
    assert_eq!(gone(common, &seen, 2500.0, Some(2400.0)), None);
    let said = gone(common, &seen, 2500.0, Some(2300.0)).unwrap();
    assert_eq!(said.kind, KIND);
    let opens =
        "watchdog: its guard (l7r-hook WatchdogGuard) has not run since 1970-01-01T00:33:20Z";
    assert!(said.line.starts_with(opens), "{}", said.line);
    // said by a wake, it waits an hour
    let wake = json!({"t": 2500.0, "event": "wake", "found": [{"kind": KIND}]});
    state::record(common, &wake).unwrap();
    assert_eq!(gone(common, &seen, 6000.0, None), None);
    assert!(gone(common, &seen, 6100.0, None).is_some());
}
