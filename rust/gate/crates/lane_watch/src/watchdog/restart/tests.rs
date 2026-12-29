// The watchdog taken onto the current build in its own place, and the command that asks for it.

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::process::Command;

use karo_lane::lane_wake::WATCHDOG_LOCK;
use karo_os::tempdir::TempDir;
use serde_json::json;

use super::{
    again, asked, cli, cli_by, live, outrun, state, EVENT, GATE_VAR, STANDS_S, TAKEN, TOOK,
};
use crate::watchdog::{watch, Watch};

fn hold(common: &Path) -> std::fs::File {
    let lock = karo_text::names::lane_dir(common).join(WATCHDOG_LOCK);
    karo_os::tool::flock_within(&lock, 5.0).unwrap().unwrap()
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn the_new_watch_runs_in_the_old_one_s_place_with_its_lock_free_and_its_build_unnamed() {
    let t = TempDir::new("lane-watchdog-again");
    let common = t.path();
    let held = hold(common);
    let ran = RefCell::new(String::new());
    let exec = |c: &mut Command| {
        assert!(!karo_lane_facts::runner::lock_held(common, WATCHDOG_LOCK));
        *ran.borrow_mut() = format!("{c:?}");
        std::io::Error::other("a test")
    };
    let failed = again(common, &|_| None, held, &exec);
    assert_eq!(failed.code, 1);
    assert!(failed.stderr.contains("could not be run: a test"));
    let ran = ran.into_inner();
    assert!(
        ran.contains("karo-gate.sh\" \"lane\" \"watchdog\""),
        "{ran}"
    );
    assert!(ran.contains("KARO_GATE_TOOLS=\"1\""), "{ran}");
    assert!(ran.contains("-u KARO_GATE_FRESH"), "{ran}");
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    let held_2 = ran.contains("KARO_PROJECT_TREE=");
    assert!(held_2, "a tree with no launcher: {ran}");
}

// The command run whole: asked once it runs, the watch ends and gives its place to the program named - here none, the failure said.
// Its real `exec` changes the environment, so it runs in a child of the test binary: a failing one among other threads frees the
// environment under another test's spawn (486 T18, `lane_runner`'s `exec_tests`).
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn a_running_watch_that_is_asked_gives_its_place() {
    const IN_CHILD: &str = "KARO_WATCHDOG_EXEC_CHILD";
    if std::env::var_os(IN_CHILD).is_none() {
        let test = "watchdog::restart::tests::a_running_watch_that_is_asked_gives_its_place";
        let ran = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test, "--test-threads=1"])
            .env(IN_CHILD, "1")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&ran.stdout);
        assert!(ran.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    let t = karo_gate_task_tree::told::dir("lane-watchdog-restart-run");
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(karo_text::names::lane_dir(&common)).unwrap();
    let gate = t.path().join("no-gate").display().to_string();
    let env = |n: &str| match n {
        "LANE_WATCHDOG_S" => Some("0.05".to_owned()),
        "HOME" => Some(t.path().display().to_string()),
        GATE_VAR => Some(gate.clone()),
        _ => None,
    };
    let at = common.clone();
    let _host = crate::real::described::host(move |n| {
        if n == 1 {
            state::record(&at, &json!({"t": 1e12, "event": EVENT})).unwrap();
        }
    });
    let done = super::super::cli(&common, &env, &|_| Ok(json!([])));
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
    std::fs::create_dir_all(karo_text::names::lane_dir(common)).unwrap();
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
        karo_os::tool::flock_released(&held);
        state::record(common, &json!({"t": clock.get(), "event": "start"})).unwrap();
    };
    assert_eq!(cli_by(common, &now, &dying).code, 1);
    // a log that takes no write is the error
    let full = t.path().join("full");
    std::fs::create_dir_all(karo_text::names::lane_dir(&full)).unwrap();
    std::os::unix::fs::symlink("/dev/full", state::log_path(&full)).unwrap();
    let _held = hold(&full);
    assert_eq!(cli_by(&full, &now, &idle).code, 1);
}

// Catches a watch that goes on for hours by the rules of a build the kept tools have left (S2556's cache life, 2026-12-28), one that
// restarts for the same program under a new commit, and one that takes a tree's own build for the kept tools.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn a_new_program_among_the_kept_tools_is_seen_whichever_name_started_the_watch() {
    let t = TempDir::new("lane-watchdog-outrun");
    let at = |p: &str| t.path().join(p);
    for d in ["good", "good.aaaa", "tool"] {
        std::fs::create_dir_all(at(d)).unwrap();
    }
    std::fs::write(at("me"), "one program").unwrap();
    let new = |started: &str| {
        let started = at(started).display().to_string();
        let env = |n: &str| (n == "KARO_GATE_STARTED").then(|| started.clone());
        outrun(&env, &at("me"))
    };
    // none laid yet
    assert!(!new("good/karo-gate"));
    std::fs::write(at("good/karo-gate"), "one program").unwrap();
    assert!(!new("good/karo-gate") && !new("good.aaaa/karo-gate"));
    std::fs::write(at("good/karo-gate"), "two program").unwrap();
    assert!(new("good/karo-gate") && new("good.aaaa/karo-gate"));
    assert!(!new("tool/karo-gate"));
    // the build named as running is the one followed, not the newest
    std::fs::create_dir(at("running")).unwrap();
    std::fs::write(at("running/commit"), "aaaa").unwrap();
    std::fs::write(at("running/karo-gate"), "one program").unwrap();
    assert!(!new("good/karo-gate") && !new("good.aaaa/karo-gate"));
    assert!(!outrun(&|_| None, &at("me")));
}

// Catches a watch that restarts at each of the day's builds, and one that never does.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn a_watch_takes_a_new_build_once_it_has_stood_its_time_and_logs_it() {
    let t = karo_gate_task_tree::told::dir("lane-watchdog-took");
    let common = t.path();
    std::fs::create_dir_all(karo_text::names::lane_dir(common)).unwrap();
    let clock = Cell::new(1000.0);
    let w = Watch {
        common,
        poll_s: 60.0,
        every_s: 60.0,
        idle_s: 60.0,
        now: &|| clock.get(),
        sleep: &|s| clock.set(clock.get() + s),
        find: &Vec::new,
        active: &Option::default,
        lane: &|| Ok(None),
        heal: &Vec::new,
        desk: &|_, f| Ok(f),
        outrun: &|| true,
        unattended: false,
    };
    assert_eq!(watch(&w).unwrap(), [TAKEN]);
    assert_eq!(clock.get(), 1000.0 + STANDS_S);
    let log = state::lines(common);
    assert_eq!(log.last().unwrap()["event"], TOOK);
    assert!(!log.iter().any(|l| l["event"] == "wake"));
}
