// A watchdog the Stop is starting counts as one running (477 T560): its starters read, the wait's bound, and the wake-then-turn-end
// sequence run through the restart's own entry (`autostart::cli`) beside the lane rule on the real `/proc`.
// GUARD_EDIT_OK: feature 477 T560 - adding an operation: the pool-idle hold waits for the watchdog the Stop is starting, its cases

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::json;

use super::{starts_watchdog, watched};
use crate::guards::pool_idle_hooks::autostart::{cli, GATE_VAR};
use crate::guards::pool_idle_hooks::{judge_lane, process, Lane};
use crate::shared::lane_wake::{dir, WATCHDOG_LOCK};
use crate::shared::tempdir::TempDir;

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
        &[
            "bash",
            "/diagram/scripts/gates/l7r-gate.sh",
            "lane",
            "watchdog",
        ],
        &["make", "-s", "watchdog", ""],
        // GUARD_EDIT_OK: 477 T560 - the Stop entry's launcher before its exec, the plan review's aside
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

// GUARD_EDIT_OK: feature 477 T614 - fixing a guard that fires on correct work: a starter alive at the bound counts, its case
// RED FIRST (477 T614): a starter of the clone's watchdog still alive at the bound, the lock not yet taken, is the watchdog being
// started - waited for no longer than the bound, and counted. The old wait gave it up at the bound and held the stop with "no
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// watchdog of this clone runs" (10:28:30Z, 10:29:01Z and 10:51:28Z on 2026-12-16): the Stop's own restart took the lock at
// 10:30:29Z and 10:52:02Z, slowed by the build-slot wait, and the session's `make watchdog` by hand at 10:52:13Z was refused.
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
    // GUARD_EDIT_OK: 477 T560 - the bound's check on one line, its message reached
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

// RED FIRST's whole sequence (477 T560): the watchdog wakes the session and exits; the turn's end then runs the Stop's restart
// beside the lane rule. The stand-in gate wakes once, and on its second run takes the lock only after a pause, as the real start
// does after its launcher and the gate's wrapper - its shell, a starter by its `lane watchdog` words, living on while `flock`
// takes the lock as the real gate's process does (repair r536: an `exec flock` gave the starter's words up before the lock was
// taken, and the rule read neither, 35 of 320 runs red under load, 2026-12-15). The lane rule, reading the real `/proc`, finds the restart under way and passes
// the open batch, where it held the stop with "no watchdog of this clone runs".
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_turn_end_after_a_wake_passes_the_watchdog_its_own_stop_restarts() {
    let (tmp, coord) = world();
    let woke = tmp.path().join("woke");
    let lock = dir(&coord.join(".git")).join(WATCHDOG_LOCK);
    let gate = tmp.path().join("l7r-gate.sh");
    let script = format!(
        "#!/bin/sh\nif [ ! -e {w} ]; then : > {w}; echo 'watchdog: the lane owes a line'; exit 0; fi\nsleep 0.4\nflock {l} sleep 3\n",
        w = woke.display(),
        l = lock.display()
    );
    // written by `install`, never this process: a parallel test's fork can hold this process's write descriptor open, and the
    // wake's run then fails `Text file busy`, answered exit 0 with nothing (repair r538: check-2734, 2026-12-15; 451 T160)
    crate::guards::write_executable(&gate, &script);
    let stop = json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": coord, "stop_hook_active": false});
    // the wake: the watchdog's lines reach the session, and it exits
    crate::shared::env::set(GATE_VAR, &gate);
    let waking = cli(&stop.to_string());
    assert_eq!(waking.code, 2, "{waking:?}");
    // the turn's end: the Stop's restart and the lane rule side by side
    let (g, s) = (gate.clone(), stop.to_string());
    let restart = std::thread::spawn(move || {
        crate::shared::env::set(GATE_VAR, &g);
        cli(&s)
    });
    let proc = Path::new("/proc");
    let until = Instant::now() + Duration::from_secs(5);
    // no line of the wait rides on the race (r553): a `while` body went unreached when the watchdog was already up, and a
    // `loop`'s go-again when the first look found it
    let _ = std::iter::repeat_with(|| std::thread::sleep(Duration::from_millis(10)))
        .find(|()| process(proc, &coord, &starts_watchdog).is_some() || Instant::now() >= until);
    let said = judge_lane(
        &json!({"hook_event_name": "Stop", "last_assistant_message": "The batch runs."}),
        Some(&coord),
        proc,
    );
    let restarted = restart.join().unwrap();
    crate::shared::env::unset(GATE_VAR);
    assert_eq!(said, Lane::Quiet);
    assert_eq!(restarted.code, 0, "{restarted:?}");
}

// GUARD_EDIT_OK: feature 477 T569 - the watchdog that wakes during the Stop, restarted by the Stop's own entry, its case
// RED FIRST (477 T569): the watchdog RUNS as the turn ends, so the Stop's restart finds its lock held and starts none; the watchdog
// then wakes on a lane line and exits while the Stop's entries still run, and the lane rule, reading after, finds no lock and no
// starter and holds the open batch with "no watchdog of this clone runs" - 13:27:37Z and 13:46:32Z on 2026-12-15, the session
// starting it by hand each time. The restart now stands by while the lock is held and, the watchdog's last line a wake, starts it
// again at once: the stand-in gate runs and the lane rule passes the open batch.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_watchdog_that_wakes_during_the_stop_is_restarted_by_its_entry() {
    let (tmp, coord) = world();
    let lane = dir(&coord.join(".git"));
    let lock = lane.join(WATCHDOG_LOCK);
    let ran = tmp.path().join("ran");
    let gate = tmp.path().join("l7r-gate.sh");
    let script = format!(
        "#!/bin/sh\n: > {r}\nflock {l} sleep 3\n",
        r = ran.display(),
        l = lock.display()
    );
    crate::guards::write_executable(&gate, &script);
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
    let until = Instant::now() + Duration::from_secs(5);
    // a sleep before each look, no branch of its own: every line runs whether or not the lock is held at the first look
    let _ = std::iter::repeat_with(|| std::thread::sleep(Duration::from_millis(10))).find(|()| {
        Instant::now() >= until
            || crate::shared::lane_wake::lock_held(&coord.join(".git"), WATCHDOG_LOCK)
    });
    // the turn's end: the Stop's restart, the lock still held
    let stop = json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": coord, "stop_hook_active": false});
    let (g, s) = (gate.clone(), stop.to_string());
    let restart = std::thread::spawn(move || {
        crate::shared::env::set(GATE_VAR, &g);
        cli(&s)
    });
    // the watchdog wakes and exits mid-Stop; the lane rule reads once the restart's gate is under way, or after its bound
    running.wait().unwrap();
    let proc = Path::new("/proc");
    let until = Instant::now() + Duration::from_secs(5);
    while process(proc, &coord, &starts_watchdog).is_none() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
    }
    let said = judge_lane(
        &json!({"hook_event_name": "Stop", "last_assistant_message": "The batch runs."}),
        Some(&coord),
        proc,
    );
    let restarted = restart.join().unwrap();
    crate::shared::env::unset(GATE_VAR);
    assert_eq!(said, Lane::Quiet);
    assert!(ran.exists(), "{restarted:?}");
}

// GUARD_EDIT_OK: 477 T648 - fixing a slow Stop: a live starter read at once, its red-first case
// RED FIRST (477 T648): the turn end's lane rule, an open batch on the lane, no watchdog lock held and a starter of the clone's
// watchdog alive, passes the stop AT ONCE - a starter alive counts (T614), so the wait for its lock changed no answer but the one of a
// starter that died lockless, and cost the Stop up to 10 s: 21 coordinator Stops at 10.1-10.2 s in stop-timing.tsv (to
// 2026-12-17T00:01Z), against the GM's one second for the Stop's whole non-LLM work (477 request.md, 2026-12-16).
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
