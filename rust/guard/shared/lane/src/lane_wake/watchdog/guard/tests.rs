// The guard over a scratch lane: the watchdog's lock and log, a clock that only the guard's own sleeps move.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::{watch, why, Bounds, Guard, Why, AGAIN_S, DOWN_S, LOG, POLL_S};
use crate::lane_wake::watchdog::{record, see};
use crate::lane_wake::WATCHDOG_LOCK;
use l7r_os::tempdir::TempDir;
use l7r_text::names::lane_dir;

fn lane(tag: &str) -> (TempDir, PathBuf) {
    let t = TempDir::new(&format!("lane-guard-{tag}"));
    let common = t.path().to_path_buf();
    std::fs::create_dir_all(lane_dir(&common)).unwrap();
    (t, common)
}

fn hold(common: &Path) -> std::fs::File {
    l7r_os::tool::flock_within(&lane_dir(common).join(WATCHDOG_LOCK), 5.0)
        .unwrap()
        .unwrap()
}

// A guard begun at `from`, `each` run after each of its sleeps with the time then, the session's last write `active`: the time it
// spoke and its line. The session ends at `till`, and none is said then.
fn guard(
    common: &Path,
    (from, till): (f64, f64),
    active: Option<f64>,
    each: &dyn Fn(f64),
) -> Option<(f64, String)> {
    let clock = Cell::new(from);
    let line = watch(&Guard {
        common,
        bounds: Bounds::of(&|_| None),
        now: &|| clock.get(),
        sleep: &|s| {
            clock.set(clock.get() + s);
            each(clock.get());
        },
        active: &|| active,
        live: &|| clock.get() < till,
    })?;
    Some((clock.get(), line))
}

const QUIET: &dyn Fn(f64) = &|_| ();

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn a_watchdog_that_died_is_said_three_minutes_after_it_was_last_seen() {
    let (_t, common) = lane("died");
    record(&common, &json!({"t": 1000.0, "event": "start"})).unwrap();
    let held = hold(&common);
    // seen until 1300, then killed
    let each = |t: f64| {
        if t > 1300.0 {
            l7r_os::tool::flock_released(&held);
        }
    };
    let (at, line) = guard(&common, (1000.0, 9e9), None, &each).unwrap();
    assert!((at - 1480.0).abs() < 0.1, "{at}");
    assert_eq!(
        line,
        "watchdog-guard: NO WATCHDOG RUNS since 1970-01-01T00:21:40Z (3 min): it died - started 1970-01-01T00:16:40Z, no line of its \
         end. Nothing wakes you for the lane or the owed list. Start it now: `make watchdog`, run_in_background: true (or, rightly off, \
         make watchdog-stop REASON=\"<why>\" FOR=<minutes, at most 120>). Said again every 10 min while it is down."
    );
    // still down: the next guard, begun as that turn ended, says it ten minutes after, from the same time
    let (at, line) = guard(&common, (1500.0, 9e9), None, QUIET).unwrap();
    assert!((at - 2100.0).abs() < 0.1, "{at}");
    assert!(line.contains("since 1970-01-01T00:21:40Z (13 min)"));
    // back again: quiet till the session ends
    record(&common, &json!({"t": 2200.0, "event": "start"})).unwrap();
    let _held = hold(&common);
    assert_eq!(guard(&common, (2200.0, 9000.0), None, QUIET), None);
    let log = std::fs::read_to_string(lane_dir(&common).join(LOG)).unwrap();
    assert_eq!(log.lines().count(), 2);
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn a_stop_is_quiet_for_its_time_and_said_past_it() {
    let (_t, common) = lane("stopped");
    let stop = json!({"t": 1000.0, "event": "stop", "reason": "new code", "until": 2800.0});
    record(&common, &json!({"t": 900.0, "event": "start"})).unwrap();
    record(&common, &stop).unwrap();
    assert_eq!(guard(&common, (1000.0, 2790.0), None, QUIET), None);
    let (at, line) = guard(&common, (1000.0, 9e9), None, QUIET).unwrap();
    assert!((at - 2800.0).abs() < 0.1, "{at}");
    let said = "since 1970-01-01T00:16:40Z (30 min): stopped on purpose at 1970-01-01T00:16:40Z (new code), quiet till 1970-01-01T00:46:40Z, now past.";
    assert!(line.contains(said), "{line}");
    // stopped again: quiet for the new time, down since the first; a stop that names no time has ten minutes
    record(
        &common,
        &json!({"t": 2900.0, "event": "stop", "reason": "the cap"}),
    )
    .unwrap();
    let (at, line) = guard(&common, (2900.0, 9e9), None, QUIET).unwrap();
    assert!((at - 3500.0).abs() < 0.1, "{at}");
    assert!(line.contains("since 1970-01-01T00:16:40Z (41 min)"));
}

// A turn at work after a wake is no outage; a session gone quiet with the watchdog still off is, and so is the longest turn.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn after_a_wake_the_time_counts_from_the_session_s_last_write() {
    let (_t, common) = lane("woke");
    record(&common, &json!({"t": 1000.0, "event": "wake"})).unwrap();
    let at = |active: Option<f64>| {
        let said = guard(&common, (1000.0, 9e9), active, QUIET).unwrap();
        let _ = std::fs::remove_file(lane_dir(&common).join(LOG));
        assert!(said
            .1
            .contains("it woke this session at 1970-01-01T00:16:40Z and nothing"));
        said.0
    };
    assert!((at(None) - 1180.0).abs() < 0.1);
    assert!((at(Some(1240.0)) - 1420.0).abs() < 0.1);
    assert!((at(Some(8e9)) - 1780.0).abs() < 0.1);
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn a_stand_in_alone_or_no_start_at_all_is_down() {
    let (_t, common) = lane("alone");
    let (at, line) = guard(&common, (1000.0, 9e9), None, QUIET).unwrap();
    assert!((at - 1180.0).abs() < 0.1, "{at}");
    assert!(line.contains("(3 min): its log holds no start."), "{line}");
    record(&common, &json!({"t": 2000.0, "event": "start"})).unwrap();
    record(
        &common,
        &json!({"t": 2600.0, "event": "start", "unattended": true}),
    )
    .unwrap();
    // a pass of the stall watchdog saw it later than its own log did
    see(&common, Some(2030.0), None);
    let _held = hold(&common);
    let (_, line) = guard(&common, (2600.0, 9e9), None, QUIET).unwrap();
    assert!(line.contains("since 1970-01-01T00:33:50Z"), "{line}");
    assert!(line.contains("stand-in runs, which wakes no session."));
    assert_eq!(why(&common, None).0, Why::Died(2000.0));
    // what went to the desk's helper woke nobody
    record(
        &common,
        &json!({"t": 2100.0, "event": "wake", "desk": true}),
    )
    .unwrap();
    assert_eq!(why(&common, None).0, Why::Died(2000.0));
}

#[test]
fn a_bound_is_its_knob_s_or_its_default() {
    let named = Bounds::of(&|n| Some(if n.ends_with("_POLL_S") { "5" } else { "x" }.to_owned()));
    let want = Bounds {
        poll_s: 5.0,
        down_s: DOWN_S,
        again_s: AGAIN_S,
    };
    assert_eq!(named, want);
    assert!((Bounds::of(&|_| None).poll_s - POLL_S).abs() < 0.1);
}
