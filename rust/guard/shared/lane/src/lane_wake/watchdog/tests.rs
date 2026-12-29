// The watchdog's being down, read from a scratch lane: its lock, its log, the passes' sight of it, a runner's lock.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{
    attended, back, down, lane_runs, lines, log_path, newest, record, see, seen, since,
    stop_standing, unattended, Down, BLOCK,
};
use crate::{lane_wake::CHECK_LOCK, lane_wake::WATCHDOG_LOCK};
use karo_lane_facts::runner::RUNNER_LOCK;
use karo_os::tempdir::TempDir;
use karo_text::names::lane_dir;

fn lane(tag: &str) -> (TempDir, PathBuf) {
    let t = TempDir::new(&format!("lane-watchdog-{tag}"));
    let common = t.path().to_path_buf();
    std::fs::create_dir_all(lane_dir(&common)).unwrap();
    (t, common)
}

fn hold(common: &Path, name: &str) -> std::fs::File {
    karo_os::tool::flock_within(&lane_dir(common).join(name), 5.0)
        .unwrap()
        .unwrap()
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn it_is_down_past_ten_minutes_only_while_the_lane_runs_and_a_stop_that_stands_is_named() {
    let up_till = |since| Some(Down { since, stop: None });
    let (_t, common) = lane("down");
    record(&common, &json!({"t": 1000.0, "event": "wake"})).unwrap();
    // no runner: nothing to watch
    assert!(!lane_runs(&common));
    assert_eq!(down(&common, 9000.0, None), None);
    let runner = hold(&common, CHECK_LOCK);
    assert!(lane_runs(&common));
    assert_eq!(down(&common, 1600.0, None), None);
    assert_eq!(down(&common, 1601.0, None), up_till(1000.0));
    drop(runner);
    let _runner = hold(&common, RUNNER_LOCK);
    assert_eq!(down(&common, 1601.0, None), up_till(1000.0));
    // one killed long after its start wrote no line: a pass's sight of it is the later word
    see(&common, Some(5000.0), None);
    assert_eq!(seen(&common), (Some(5000.0), None));
    assert_eq!(down(&common, 5500.0, None), None);
    assert_eq!(down(&common, 5700.0, None), up_till(5000.0));
    // it runs
    let watch = hold(&common, WATCHDOG_LOCK);
    assert_eq!(down(&common, 5700.0, None), None);
    // let go outright: a child another test starts meanwhile holds the file open too, and with it a lock merely dropped
    assert!(karo_os::tool::flock(&watch, "-u"));
    // stopped on purpose: named with its time, until a cap set since lifts the stop
    let stop = json!({"t": 6000.0, "event": "stop", "reason": "the GM's stop"});
    record(&common, &stop).unwrap();
    let stopped = down(&common, 9000.0, None).unwrap();
    assert_eq!(stopped.stop, Some(("the GM's stop".to_owned(), 6000.0)));
    std::fs::write(common.join("caps.json"), "{\"eli\": {\"set_at\": 7000.0}}").unwrap();
    assert_eq!(down(&common, 9000.0, Some(&common)), up_till(6000.0));
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn one_never_seen_to_run_is_not_down() {
    let (_t, common) = lane("never");
    let _runner = hold(&common, RUNNER_LOCK);
    assert_eq!(seen(&common), (None, None));
    assert_eq!(down(&common, 9000.0, None), None);
    assert_eq!(stop_standing(&common, None), None);
}

// Asserts COORDINATOR_KEPT_AWAKE.unwoken_stop.
#[test]
fn a_stand_in_holds_the_lock_and_is_no_wake_source() {
    let (_t, common) = lane("stand-in");
    assert!(!attended(&common));
    let _watch = hold(&common, WATCHDOG_LOCK);
    assert!(attended(&common));
    let start = json!({"t": 1.0, "event": "start", "unattended": true});
    record(&common, &start).unwrap();
    record(&common, &json!({"t": 2.0, "event": "wake"})).unwrap();
    assert!(unattended(&common) && !attended(&common));
    record(&common, &json!({"t": 3.0, "event": "start"})).unwrap();
    assert!(!unattended(&common) && attended(&common));
    assert_eq!(lines(&common).len(), 3);
    // a log that cannot be written is named
    let gone = common.join("none");
    let said = record(&gone, &json!({})).unwrap_err();
    let path = log_path(&gone).display().to_string();
    assert!(said.contains(&path), "{said}");
}

// Catches the watch parsing its whole log at each poll, as it did at 1.5 MB, a line lost or cut where two blocks meet, and one longer than a
// block.
//
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_log_is_read_from_its_end_back_to_what_is_asked_and_no_further() {
    let (_t, common) = lane("back");
    let all = |common: &Path| {
        let mut out = Vec::new();
        back(common, &mut |l| {
            out.push(l);
            true
        });
        out.reverse();
        out
    };
    assert_eq!(all(&common), lines(&common));
    let size = usize::try_from(BLOCK).unwrap();
    for i in 0..300_u32 {
        let pad = if i == 150 { 3 * size } else { 700 };
        let line = json!({"t": f64::from(i), "event": "wake", "pad": "x".repeat(pad)});
        record(&common, &line).unwrap();
    }
    // a line another writer has only begun
    let mut text = std::fs::read(log_path(&common)).unwrap();
    text.extend(b"{\"t\": 300");
    std::fs::write(log_path(&common), text).unwrap();
    let whole = lines(&common);
    assert_eq!(whole.len(), 300);
    assert_eq!(all(&common), whole);
    assert_eq!(since(&common, 100.0), whole[100..]);
    assert_eq!(since(&common, 400.0), Vec::<serde_json::Value>::new());
    let mut read = 0;
    back(&common, &mut |l| {
        read += 1;
        l["t"] != 295.0
    });
    assert_eq!(read, 5);
    assert_eq!(newest(&common, &|l| l["t"] == 7.0), Some(whole[7].clone()));
    assert_eq!(newest(&common, &|l| l["t"] == 900.0), None);
}
