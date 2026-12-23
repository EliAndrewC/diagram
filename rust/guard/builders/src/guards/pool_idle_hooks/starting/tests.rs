// A watchdog that the Stop is starting counts as one running: its starters are read, the wait's bound is held, and the sequence
// of a wake and then the turn's end runs through the restart's own entry (`autostart::cli`) beside the lane rule on the real
// `/proc`.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::json;

use super::{starts_watchdog, watched};
use crate::guards::pool_idle_hooks::autostart::{cli, GATE_VAR};
use crate::guards::pool_idle_hooks::{judge_lane, process, Lane};
use l7r_base::names::lane_dir;
use l7r_base::tempdir::TempDir;
use l7r_lane::lane_wake::WATCHDOG_LOCK;

// A test's wait (`poll::until`): its bound and the time between looks.
const FIVE_S: Duration = Duration::from_secs(5);
const TEN_MS: Duration = Duration::from_millis(10);

fn argv(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn each_start_of_the_watchdog_is_read_and_nothing_else() {
    for start in [
        &["/usr/bin/l7r-guard", "--watchdog-start"][..],
        &[
            "bash",
            "/diagram/scripts/hooks/l7r-guard.sh",
            "--watchdog-start",
            "",
        ],
        &[
            "/home/u/.cache/l7r-cargo-target/tool/l7r-gate",
            "lane",
            "watchdog",
        ],
        // The lane's own program.
        &["/x/tool/l7r-gate-lane", "lane", "watchdog"],
        &[
            "bash",
            "/diagram/scripts/gates/l7r-gate.sh",
            "lane",
            "watchdog",
        ],
        &["make", "-s", "watchdog", ""],
        // The Stop entry's launcher, before its exec.
        &["/bin/sh", "/diagram/scripts/hooks/l7r-hook", "Watchdog"],
    ] {
        assert!(starts_watchdog(&argv(start)), "{start:?}");
    }
    for other in [
        &["/usr/bin/l7r-guard", "--idle-check"][..],
        &["bash", "/diagram/scripts/gates/l7r-gate.sh", "lane", "wait"],
        &["/usr/bin/other", "lane", "watchdog"],
        &["make", "watchdog-stop"],
        &["/bin/sh", "/diagram/scripts/hooks/l7r-hook", "Idle"],
        &[],
    ] {
        assert!(!starts_watchdog(&argv(other)), "{other:?}");
    }
}

// A starter of the clone's watchdog still alive at the bound, the lock not yet taken, is the watchdog being started: it is waited
// for no longer than the bound, and counted. A start can be slowed past any bound by the wait for a build slot, and a stop held
// then would have the session start a second watchdog by hand, which is refused.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_starter_alive_at_the_bound_counts_and_is_waited_for_no_longer() {
    let dir = TempDir::new("guard-watchdog-starting-bound");
    let clone = dir.path().join("c");
    let at = dir.path().join("proc/41");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::create_dir_all(&clone).unwrap();
    std::fs::write(at.join("cmdline"), "make\0watchdog\0").unwrap();
    std::os::unix::fs::symlink(&clone, at.join("cwd")).unwrap();
    let began = Instant::now();
    assert!(watched(
        &clone.join(".git"),
        &clone,
        &dir.path().join("proc"),
        0.3
    ));
    // The bound is checked on one line, so that no line of the message goes unreached.
    let took = began.elapsed();
    let bounded = took >= Duration::from_millis(300) && took < Duration::from_secs(3);
    assert!(bounded, "{took:?}");
}

// The coordinator's tree `c`, named so by its pool registry, with an open batch on its lane.
fn world() -> (TempDir, PathBuf) {
    let dir = TempDir::new("guard-watchdog-starting-turn");
    let coord = dir.path().join("c");
    std::fs::create_dir_all(coord.join(".git/l7r-lane")).unwrap();
    let coord = coord.canonicalize().unwrap();
    let pool =
        json!({"trees": [{"tree": coord, "feature": "", "tasks": ["coordinator"], "since": ""}]});
    std::fs::write(coord.join(".git/builder-pool.json"), pool.to_string()).unwrap();
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    std::fs::write(coord.join(".git/l7r-lane/lane.jsonl"), format!("{batch}\n")).unwrap();
    (dir, coord)
}

// The whole sequence: the watchdog wakes the session and exits, and the turn's end then runs the Stop's restart beside the lane
// rule. The stand-in gate wakes once, and on its second run takes the lock only after a pause, as the real start does after its
// launcher and the gate's wrapper. Its shell, a starter by its `lane watchdog` words, lives on while `flock` takes the lock, as
// the real gate's process does: an `exec flock` would give the starter's words up before the lock was taken, and under load the
// rule would read neither. The lane rule, reading the real `/proc`, finds the restart under way and passes the open batch.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_turn_end_after_a_wake_passes_the_watchdog_its_own_stop_restarts() {
    let (tmp, coord) = world();
    let woke = tmp.path().join("woke");
    let lock = lane_dir(&coord.join(".git")).join(WATCHDOG_LOCK);
    let judged = tmp.path().join("judged");
    let gate = tmp.path().join("l7r-gate.sh");
    let script = format!(
        "#!/bin/sh\nif [ ! -e {w} ]; then : > {w}; echo 'watchdog: the lane owes a line'; exit 0; fi\nsleep 0.4\nflock {l} timeout 60 sh -c 'until [ -e {j} ]; do sleep 0.05; done'\nexit 0\n",
        w = woke.display(),
        l = lock.display(),
        j = judged.display()
    );
    // Written by a child process, through `write_executable`: a parallel test's fork can hold this process's write descriptor
    // open, and the wake's run would then fail with `Text file busy`, which is answered exit 0 with nothing.
    l7r_base::testkit::write_executable(&gate, &script);
    let stop = json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": coord, "stop_hook_active": false});
    // the wake: the watchdog's lines reach the session, and it exits
    l7r_base::env::set(GATE_VAR, &gate);
    let waking = cli(&stop.to_string());
    assert_eq!(waking.code, 2, "{waking:?}");
    // The turn's end: the Stop's restart and the lane rule side by side.
    let (g, s) = (gate.clone(), stop.to_string());
    let restart = std::thread::spawn(move || {
        l7r_base::env::set(GATE_VAR, &g);
        cli(&s)
    });
    let proc = Path::new("/proc");
    // `poll::until`, not a `while` of the test's own, whose body would go unreached whenever the watchdog was already up. A
    // minute, and a lock held until the rule has judged: on a loaded machine neither five seconds nor three were enough.
    let _ = l7r_base::poll::until(FIVE_S * 12, TEN_MS, || {
        process(proc, &coord, &starts_watchdog).is_some()
    });
    let said = judge_lane(
        &json!({"hook_event_name": "Stop", "last_assistant_message": "The batch runs."}),
        Some(&coord),
        proc,
    );
    std::fs::write(&judged, "").unwrap();
    let restarted = restart.join().unwrap();
    l7r_base::env::unset(GATE_VAR);
    assert_eq!(said, Lane::Quiet);
    assert_eq!(restarted.code, 0, "{restarted:?}");
}

// The watchdog RUNS as the turn ends, so the Stop's restart finds its lock held; the watchdog then wakes on a lane line and exits
// while the Stop's entries still run. The restart stands by while the lock is held and, the watchdog's last line being a wake,
// starts it again at once: the stand-in gate runs, and the lane rule passes the open batch. Without the stand-by the lane rule,
// reading after the exit, would find no lock and no starter and hold the stop.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_watchdog_that_wakes_during_the_stop_is_restarted_by_its_entry() {
    let (tmp, coord) = world();
    let lane = lane_dir(&coord.join(".git"));
    let lock = lane.join(WATCHDOG_LOCK);
    let ran = tmp.path().join("ran");
    let gate = tmp.path().join("l7r-gate.sh");
    let script = format!(
        "#!/bin/sh\n: > {r}\nflock {l} sleep 3\n",
        r = ran.display(),
        l = lock.display()
    );
    l7r_base::testkit::write_executable(&gate, &script);
    // the running watchdog: its lock held, then its wake line written and its exit
    let wake = json!({"utc": "2026-12-15T13:46:24Z", "t": 1.0, "event": "wake", "found": []});
    let mut running = std::process::Command::new("flock")
        .arg(&lock)
        .args([
            "sh",
            "-c",
            &format!(
                "sleep 0.6; echo '{wake}' >> {}",
                lane.join("watchdog.jsonl").display()
            ),
        ])
        .spawn()
        .unwrap();
    // `poll::until`, so that every line is covered whether or not the lock is held at the first look.
    let _ = l7r_base::poll::until(FIVE_S, TEN_MS, || {
        l7r_lane::lane_wake::lock_held(&coord.join(".git"), WATCHDOG_LOCK)
    });
    // the turn's end: the Stop's restart, the lock still held
    let stop = json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": coord, "stop_hook_active": false});
    let (g, s) = (gate.clone(), stop.to_string());
    let restart = std::thread::spawn(move || {
        l7r_base::env::set(GATE_VAR, &g);
        cli(&s)
    });
    // the watchdog wakes and exits mid-Stop; the lane rule reads once the restart's gate is under way, or after its bound
    running.wait().unwrap();
    let proc = Path::new("/proc");
    let _ = l7r_base::poll::until(FIVE_S, TEN_MS, || {
        process(proc, &coord, &starts_watchdog).is_some()
    });
    let said = judge_lane(
        &json!({"hook_event_name": "Stop", "last_assistant_message": "The batch runs."}),
        Some(&coord),
        proc,
    );
    let restarted = restart.join().unwrap();
    l7r_base::env::unset(GATE_VAR);
    assert_eq!(said, Lane::Quiet);
    assert!(ran.exists(), "{restarted:?}");
}

// With an open batch on the lane, no watchdog's lock held and a starter of the clone's watchdog alive, the turn end's lane rule
// passes the stop AT ONCE. A starter alive counts anyway, so a wait for its lock would only make the Stop slower.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_turn_end_reads_a_live_starter_at_once() {
    let (tmp, coord) = world();
    let proc = tmp.path().join("proc");
    let at = proc.join("41");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("cmdline"), "make\0watchdog\0").unwrap();
    std::os::unix::fs::symlink(&coord, at.join("cwd")).unwrap();
    let began = Instant::now();
    let said = judge_lane(
        &json!({"hook_event_name": "Stop", "last_assistant_message": "The batch runs."}),
        Some(&coord),
        &proc,
    );
    let took = began.elapsed();
    assert_eq!(said, Lane::Quiet);
    assert!(took < Duration::from_secs(1), "{took:?}");
}
