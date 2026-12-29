// The guard over a scratch lane: the watchdog's lock and log, a clock that only the guard's own sleeps move.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::{
    take, watch, why, Bounds, Guard, Why, AGAIN_S, DOWN_S, HAND_S, LAST_S, LOCK, LOG, NEXT, POLL_S,
};
use crate::lane_wake::watchdog::{record, see};
use crate::lane_wake::WATCHDOG_LOCK;
use karo_os::tempdir::TempDir;
use karo_text::names::lane_dir;

fn lane(tag: &str) -> (TempDir, PathBuf) {
    let t = TempDir::new(&format!("lane-guard-{tag}"));
    let common = t.path().to_path_buf();
    std::fs::create_dir_all(lane_dir(&common)).unwrap();
    (t, common)
}

fn hold(common: &Path) -> std::fs::File {
    karo_os::tool::flock_within(&lane_dir(common).join(WATCHDOG_LOCK), 5.0)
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
            karo_os::tool::flock_released(&held);
        }
    };
    let (at, line) = guard(&common, (1000.0, 9e9), None, &each).unwrap();
    assert!((at - 1480.0).abs() < 0.1, "{at}");
    assert_eq!(
        line,
        "watchdog-guard: NO WATCHDOG RUNS since 1970-01-01T00:21:40Z (3 min): it died - started 1970-01-01T00:16:40Z, no line of its \
         end. Nothing wakes you for the lane or the owed list. Start it now: `make watchdog`, run_in_background: true (or, rightly off, \
         make watchdog-stop REASON=\"<why>\" FOR=<minutes, at most 120>, and WORDS=\"<the GM's>\" where they have the scheduler off: quiet till it is on or work waits). Said again every 10 min while it is down."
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

// Would catch the wakes of 2026-12-27, one every two hours of a stop that the GM had asked for; and a stop for new code left standing.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn a_stop_on_the_gm_s_word_stands_till_the_scheduler_is_on_or_work_waits() {
    // a level down, so that the clone's settings stand in the scratch too
    let (t, _) = lane("gm");
    let common = t.path().join("common");
    std::fs::create_dir_all(lane_dir(&common)).unwrap();
    let stop = |t: f64, gm: bool| {
        let mut l = json!({"t": t, "event": "stop", "reason": "scheduler off", "until": t + 60.0});
        if gm {
            l["gm"] = json!("turn it off");
        }
        record(&common, &l).unwrap();
    };
    let git = |args: &[&str]| {
        assert!(karo_os::testkit::git::run(&common.to_string_lossy(), args).ok());
    };
    let now = karo_os::iso::now();
    stop(now, true);
    // most of a day with nothing waiting
    assert_eq!(guard(&common, (now, now + 72_000.0), None, QUIET), None);
    // the same stop with no words of theirs speaks at its time
    stop(now, false);
    let (at, _) = guard(&common, (now, 9e9), None, QUIET).unwrap();
    assert!((at - now - 60.0).abs() < 0.1, "{at}");
    // work short of develop: not while it is under the heartbeat's hour, then said with what waits
    stop(now + 100.0, true);
    git(&["init", "-q"]);
    git(&["commit", "-q", "--allow-empty", "-m", "develop"]);
    git(&["update-ref", "refs/heads/develop", "HEAD"]);
    git(&["commit", "-q", "--allow-empty", "-m", "staging"]);
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    let (at, line) = guard(&common, (now + 100.0, 9e9), None, QUIET).unwrap();
    assert!((3590.0..4400.0).contains(&(at - now)), "{}", at - now);
    let said = "now past, and work waits: staging 1 commit(s) ahead of develop";
    assert!(line.contains(said), "{line}");
    // an owed item come due
    let next = now + 9000.0;
    git(&["update-ref", "refs/heads/develop", "HEAD"]);
    stop(next, true);
    let item = json!({"note": "ask the GM", "when": "2026-01-01", "state": "open"});
    std::fs::write(common.join(crate::owed_due::FILE), format!("{item}\n")).unwrap();
    let (at, line) = guard(&common, (next, 9e9), None, QUIET).unwrap();
    assert!((at - next - 60.0).abs() < 0.1, "{at}");
    assert!(line.contains("and an owed item is due: #1 ask the GM"));
    // the scheduler on again is said at the next look, not at the next asking of the lane
    std::fs::remove_file(common.join(crate::owed_due::FILE)).unwrap();
    stop(next + 9000.0, true);
    let by = crate::tiers::By {
        why: "the GM said so",
        who: "E",
        utc: "2026-12-28T20:00:00Z",
    };
    let on = |t: f64| {
        if t > next + 9200.0 {
            let clone = karo_lane_facts::knobs::clone_of(&common);
            crate::tiers::set(&clone, crate::tiers::RUN_DISPATCH, "runner", by).unwrap();
        }
    };
    let (at, line) = guard(&common, (next + 9000.0, 9e9), None, &on).unwrap();
    assert!((at - next - 9240.0).abs() < 0.1, "{at}");
    assert!(line.contains("now past, and the scheduler is on again. Nothing wakes you"));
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
        hand_s: HAND_S,
        last_s: LAST_S,
    };
    assert_eq!(named, want);
    assert!((Bounds::of(&|_| None).poll_s - POLL_S).abs() < 0.1);
}

// Would catch the guard of 2026-12-25, which held its lock until the harness ended it at 24 hours, each Stop's own having ended at once.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn an_old_guard_gives_its_lock_to_a_stop_s_and_a_young_one_keeps_it() {
    let (_t, common) = lane("hand");
    let b = Bounds {
        poll_s: -4.8,
        ..Bounds::of(&|_| None)
    };
    let first = take(&common, &b, false, 1000.0).unwrap();
    let kept = std::fs::read_to_string(lane_dir(&common).join(LOCK)).unwrap();
    assert_eq!(kept, "1000");
    // young: a Stop's ends at once, having asked for nothing
    assert!(take(&common, &b, false, 999.0 + HAND_S).is_none());
    assert!(!lane_dir(&common).join(NEXT).exists());
    // old: a Stop's asks, and one alone
    assert!(take(&common, &b, false, 1000.0 + HAND_S).is_none());
    assert!(lane_dir(&common).join(NEXT).exists());
    let asks = karo_os::tool::flock_within(&lane_dir(&common).join(NEXT), 5.0)
        .unwrap()
        .unwrap();
    let long = Bounds {
        poll_s: 3600.0,
        ..b
    };
    assert!(take(&common, &long, false, 1000.0 + HAND_S).is_none());
    // the old one, the watchdog running, ends at its first look past that age, and says nothing
    record(&common, &json!({"t": 900.0, "event": "start"})).unwrap();
    let up = hold(&common);
    let last = Cell::new(0.0);
    let each = |t: f64| last.set(t);
    assert_eq!(guard(&common, (1000.0, 9e9), None, &each), None);
    assert!((last.get() - 1000.0 - HAND_S).abs() < 0.1);
    // with the watchdog down it stays and says so, its count not begun again
    let each = |t: f64| {
        if t >= 1000.0 + HAND_S {
            karo_os::tool::flock_released(&up);
        }
    };
    let (at, line) = guard(&common, (1000.0, 9e9), None, &each).unwrap();
    assert!((at - 1000.0 - HAND_S - 120.0).abs() < 0.1, "{at}");
    assert!(line.contains("NO WATCHDOG RUNS"), "{line}");
    karo_os::tool::flock_released(&asks);
    // its lock let go while a Stop's waits: taken at once, the new one's time in it
    let wait = Bounds { poll_s: 25.0, ..b };
    let next = std::thread::scope(|s| {
        let waits = s.spawn(|| take(&common, &wait, false, 2000.0 + HAND_S));
        while !crate::lane_wake::watchdog::guard::lock_held(&common, NEXT) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        drop(first);
        waits.join().unwrap()
    });
    assert!(next.is_some());
    let kept = std::fs::read_to_string(lane_dir(&common).join(LOCK)).unwrap();
    assert_eq!(kept, (2000.0 + HAND_S).to_string());
    // and it no longer asks, or it would give way to itself hours later
    assert!(!crate::lane_wake::watchdog::guard::lock_held(&common, NEXT));
}

// Would catch a guard ended unseen where no turn ends for a day.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn a_guard_no_turn_replaced_wakes_the_session_an_hour_before_its_hook_is_ended() {
    let (_t, common) = lane("aged");
    record(&common, &json!({"t": 900.0, "event": "start"})).unwrap();
    let up = hold(&common);
    let (at, line) = guard(&common, (1000.0, 9e9), None, QUIET).unwrap();
    assert!((at - 1000.0 - LAST_S).abs() < 0.1, "{at}");
    assert_eq!(
        line,
        "watchdog-guard: this guard of the watchdog has run 23 hours, its hook is ended at 24, and no turn has ended to replace it. End \
         this turn: that starts the next. It asks nothing else."
    );
    // it is no word on the watchdog: one that dies then is said at its own time
    karo_os::tool::flock_released(&up);
    let from = at + 60.0;
    let (at, line) = guard(&common, (from, 9e9), None, QUIET).unwrap();
    assert!((at - from - DOWN_S).abs() < 0.1, "{at}");
    assert!(line.contains("NO WATCHDOG RUNS"), "{line}");
}
