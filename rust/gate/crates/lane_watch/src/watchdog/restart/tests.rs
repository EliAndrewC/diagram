// The watchdog taken onto the current build in its own place, and the command that asks for it.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::process::Command;

use l7r_base::tempdir::TempDir;
use l7r_lane::lane_wake::WATCHDOG_LOCK;
use serde_json::json;

use super::{again, asked, cli, cli_by, live, state, EVENT, GATE_VAR, TAKEN};

fn hold(common: &Path) -> std::fs::File {
    let lock = l7r_base::names::lane_dir(common).join(WATCHDOG_LOCK);
    l7r_base::tool::flock_within(&lock, 5.0).unwrap().unwrap()
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn the_new_watch_runs_in_the_old_one_s_place_with_its_lock_free_and_its_build_unnamed() {
    let t = TempDir::new("lane-watchdog-again");
    let common = t.path();
    let held = hold(common);
    let ran = RefCell::new(String::new());
    let exec = |c: &mut Command| {
        assert!(!l7r_lane::lane_wake::lock_held(common, WATCHDOG_LOCK));
        *ran.borrow_mut() = format!("{c:?}");
        std::io::Error::other("a test")
    };
    let carried = ["lane: meanwhile, owing nothing: x".to_owned()];
    let failed = again(common, &|_| None, held, &carried, &exec);
    assert_eq!(failed.code, 1);
    assert!(failed.stderr.contains("could not be run: a test"));
    let ran = ran.into_inner();
    assert!(ran.contains("l7r-gate.sh\" \"lane\" \"watchdog\""), "{ran}");
    assert!(ran.contains("L7R_GATE_TOOLS=\"1\""), "{ran}");
    assert!(ran.contains("-u L7R_GATE_FRESH"), "{ran}");
}

// The command run whole: asked once it runs, the watch ends and gives its place to the program named - here none, the failure said.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn a_running_watch_that_is_asked_gives_its_place() {
    let t = TempDir::new("lane-watchdog-restart-run");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(l7r_base::names::lane_dir(&common)).unwrap();
    let gate = t.path().join("no-gate").display().to_string();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" => Some("0.05".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        GATE_VAR => Some(gate.clone()),
        _ => None,
    };
    let done = std::thread::scope(|s| {
        let run =
            s.spawn(|| super::super::cli(&common, &env, &|_| super::super::line::Shown::default()));
        while state::lines(&common).is_empty() {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        state::record(&common, &json!({"t": 1e12, "event": EVENT})).unwrap();
        run.join().unwrap()
    });
    assert_eq!(done.code, 1, "{done:?}");
    assert!(done.stderr.contains("no-gate could not be run"));
    assert!(!state::lines(&common).iter().any(|l| l["event"] == "wake"));
    assert!(TAKEN.starts_with("watchdog: restarting"));
    let missing = live(&mut Command::new(t.path().join("no-gate")));
    assert_eq!(missing.kind(), std::io::ErrorKind::NotFound);
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn the_command_waits_for_the_new_one_s_start_and_its_lock_and_says_where_none_came() {
    let t = TempDir::new("lane-watchdog-restart-cli");
    let common = t.path();
    std::fs::create_dir_all(l7r_base::names::lane_dir(common)).unwrap();
    let none = cli(common);
    assert_eq!(none.code, 1);
    assert!(none.stderr.contains("none runs"), "{}", none.stderr);
    let held = hold(common);
    let clock = Cell::new(100.0);
    let now = || clock.get();
    // the new one's start comes on the third look; the one before it, of the watch that was asked, does not count
    state::record(common, &json!({"t": 50.0, "event": "start"})).unwrap();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        if clock.get() > 102.5 {
            let line = json!({"utc": "U", "t": clock.get(), "event": "start"});
            state::record(common, &line).unwrap();
        }
    };
    let up = cli_by(common, &now, &sleep);
    assert_eq!((up.code, clock.get()), (0, 103.0), "{up:?}");
    assert!(up
        .stdout
        .contains("restarted onto the kept tools' current build, its lock held since U"));
    assert!(asked(common, 100.0) && !asked(common, 100.5));
    // none came: the bound, and the two commands that do it by hand
    let idle = |s: f64| clock.set(clock.get() + s);
    let failed = cli_by(common, &now, &idle);
    assert_eq!(failed.code, 1);
    assert!(failed.stderr.contains("after 90 s"), "{}", failed.stderr);
    assert!(failed.stderr.contains("make watchdog-stop REASON="));
    // a start whose lock was let go again is none
    let dying = |s: f64| {
        clock.set(clock.get() + s);
        l7r_base::tool::flock_released(&held);
        state::record(common, &json!({"t": clock.get(), "event": "start"})).unwrap();
    };
    assert_eq!(cli_by(common, &now, &dying).code, 1);
    // a log that takes no write is the error
    let full = t.path().join("full");
    std::fs::create_dir_all(l7r_base::names::lane_dir(&full)).unwrap();
    std::os::unix::fs::symlink("/dev/full", state::log_path(&full)).unwrap();
    let _held = hold(&full);
    assert_eq!(cli_by(&full, &now, &idle).code, 1);
}
