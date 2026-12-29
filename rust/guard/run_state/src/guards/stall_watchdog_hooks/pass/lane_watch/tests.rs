// The lane's watchdog down, up, stopped or never seen, a pass at a time over a scratch clone's lane.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::json;

use super::{line, Paths};
use karo_lane::lane_wake::watchdog::{record, seen};
use karo_lane::{lane_wake::take_unread, lane_wake::WATCHDOG_LOCK};
use karo_lane_facts::runner::RUNNER_LOCK;
use karo_os::tempdir::TempDir;
use karo_text::names::{lane_dir, LANE_LOG};

// 2026-12-22T18:25:00Z.
const NOW: f64 = 1_797_963_900.0;

struct World {
    _t: TempDir,
    p: Paths,
    common: PathBuf,
    ran: PathBuf,
}

// A clone whose lane's runner's lock is free, and a gate that writes the stand-in's mark and its session to `ran`.
fn world(tag: &str) -> World {
    let t = TempDir::new(&format!("guard-lane-watch-{tag}"));
    let clone = t.path().join("clone");
    let common = clone.join(".git");
    std::fs::create_dir_all(lane_dir(&common)).unwrap();
    let ran = t.path().join("ran");
    let gate = t.path().join("gate.sh");
    karo_os::testkit::write_executable(
        &gate,
        &format!(
            "#!/bin/sh\necho \"$1 $2 $KARO_WATCHDOG_UNATTENDED [$CLAUDE_CODE_SESSION_ID]\" >> {}\n",
            ran.display()
        ),
    );
    let mut p = Paths::from_env(&|_| None);
    p.mirror = clone;
    p.lane_gate = Some(gate);
    World {
        _t: t,
        p,
        common,
        ran,
    }
}

fn hold(common: &Path, name: &str) -> std::fs::File {
    karo_os::tool::flock_within(&lane_dir(common).join(name), 5.0)
        .unwrap()
        .unwrap()
}

// The stand-ins started, once `n` have written their line (they run detached).
fn started(w: &World, n: usize) -> String {
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let text = std::fs::read_to_string(&w.ran).unwrap_or_default();
        if text.lines().count() >= n || Instant::now() > until {
            return text;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

// The watchdog killed by hand: seen up at one pass, down at the next, over ten minutes down at the third - started then, and said
// once and hourly, each pass that finds it down starting it.
// Asserts STALLED_SESSION_MARKED.lane_watchdog_watched.
#[test]
fn one_down_past_ten_minutes_is_started_and_said_once_and_then_hourly() {
    let w = world("down");
    let _runner = hold(&w.common, RUNNER_LOCK);
    let watch = hold(&w.common, WATCHDOG_LOCK);
    assert_eq!(line(&w.p, NOW), None);
    assert_eq!(seen(&w.common), (Some(NOW), None));
    assert!(karo_os::tool::flock(&watch, "-u"));
    drop(watch);
    assert_eq!(line(&w.p, NOW + 300.0), None);
    assert!(!w.ran.exists());
    let said = line(&w.p, NOW + 660.0).unwrap();
    let want = "the lane's watchdog was down 11 minutes while the lane ran (last seen up 2026-12-22T18:25:00Z) - a stand-in is started";
    assert!(said.contains(want), "{said}");
    assert_eq!(started(&w, 1), "lane watchdog 1 []\n");
    let owed = take_unread(&w.common);
    let want = format!("lane: {want}");
    assert_eq!(owed.len(), 1);
    assert!(owed[0].starts_with(&want), "{owed:?}");
    // still down: started again, not said again till the hour
    assert_eq!(line(&w.p, NOW + 960.0), None);
    assert_eq!(started(&w, 2).lines().count(), 2);
    assert!(take_unread(&w.common).is_empty());
    assert!(line(&w.p, NOW + 660.0 + 3600.0).is_some());
    assert_eq!(take_unread(&w.common).len(), 1);
}

// Asserts STALLED_SESSION_MARKED.lane_watchdog_watched.
#[test]
fn a_lane_at_rest_is_left_and_a_recorded_stop_is_said_and_not_started_over() {
    let mut w = world("rest");
    let wake = json!({"t": NOW - 3000.0, "event": "wake"});
    record(&w.common, &wake).unwrap();
    // no runner lives
    assert_eq!(line(&w.p, NOW), None);
    let _runner = hold(&w.common, RUNNER_LOCK);
    // a dry pass says what it would do and does nothing, a watchdog that runs not even noted
    w.p.dry = true;
    let dry = line(&w.p, NOW).unwrap();
    let want = "would start the lane's watchdog, down 50 min";
    assert!(dry.contains(want), "{dry}");
    let watch = hold(&w.common, WATCHDOG_LOCK);
    assert_eq!(line(&w.p, NOW), None);
    // let go outright: a child another test starts meanwhile holds the file open too, and with it a lock merely dropped
    assert!(karo_os::tool::flock(&watch, "-u"));
    assert_eq!(seen(&w.common), (None, None));
    w.p.dry = false;
    let stop = json!({"t": NOW - 2000.0, "event": "stop", "reason": "the GM's stop"});
    record(&w.common, &stop).unwrap();
    // said once and then hourly, as every absence is, the stop and its time named
    let said = line(&w.p, NOW).unwrap();
    let want = "make watchdog-stop stopped it at 2026-12-22T17:51:40Z (the GM's stop) - nothing is started over a stop";
    assert!(said.contains(want), "{said}");
    assert_eq!(line(&w.p, NOW + 300.0), None);
    assert!(line(&w.p, NOW + 3600.0).is_some());
    assert_eq!(take_unread(&w.common).len(), 2);
    assert!(!w.ran.exists());
    // no lane, and no repository
    std::fs::remove_dir_all(lane_dir(&w.common)).unwrap();
    assert_eq!(line(&w.p, NOW), None);
    w.p.mirror = w.ran.clone();
    assert_eq!(line(&w.p, NOW), None);
}

// The coordinator's tree with no gate: said as such. A log that takes no line leaves it unsaid, for the next pass.
// Asserts STALLED_SESSION_MARKED.lane_watchdog_watched.
#[test]
fn one_that_cannot_be_started_says_so_and_an_unwritten_line_is_said_again() {
    let mut w = world("no-gate");
    w.p.lane_gate = None;
    let _runner = hold(&w.common, RUNNER_LOCK);
    let wake = json!({"t": NOW - 3000.0, "event": "wake"});
    record(&w.common, &wake).unwrap();
    std::fs::create_dir_all(lane_dir(&w.common).join(LANE_LOG)).unwrap();
    for _ in 0..2 {
        let said = line(&w.p, NOW).unwrap();
        assert!(said.contains("no stand-in could be started"), "{said}");
    }
    assert_eq!(seen(&w.common).1, None);
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    // a project's, with no launcher of its own: the running build's is started, told the coordinator's tree
    let kept = w.common.join("kept");
    std::fs::create_dir_all(kept.join("scripts/gates")).unwrap();
    let gate = kept.join("scripts/gates/karo-gate.sh");
    let told = w.common.join("told");
    let says = format!(
        "#!/bin/sh\necho \"$KARO_PROJECT_TREE\" > {0}.new\nmv {0}.new {0}\n",
        told.display()
    );
    karo_os::testkit::write_executable(&gate, &says);
    karo_text::env::set("KARO_GATE_STARTED", kept.join("karo-gate"));
    assert!(super::start(&w.p, &w.common));
    let since = std::time::Instant::now();
    while !told.exists() && since.elapsed() < std::time::Duration::from_secs(30) {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let tree = karo_text::layout::Layout::from_common(&w.common).coordinator();
    let said = std::fs::read_to_string(&told).unwrap();
    assert_eq!(said, format!("{}\n", tree.display()));
}
