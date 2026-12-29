// A watchdog that the Stop is starting counts as one running: its starters are read, the wait's bound is held, and the sequence
// of a wake and then the turn's end runs through the restart's own entry (`autostart::cli`) beside the lane rule on the real
// `/proc`.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use serde_json::json;

use super::{starts_watchdog, watched};
use crate::guards::pool_idle_hooks::autostart::tests::{ran, Held};
use crate::guards::pool_idle_hooks::autostart::{cli, cli_by, GATE_VAR};
use crate::guards::pool_idle_hooks::{judge_lane, process, Lane};
use karo_lane::lane_wake::WATCHDOG_LOCK;
use karo_os::tempdir::TempDir;
use karo_text::names::lane_dir;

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
        &["/usr/bin/karo-guard", "--watchdog-start"][..],
        &[
            "bash",
            "/karo/scripts/hooks/karo-guard.sh",
            "--watchdog-start",
            "",
        ],
        &[
            "/home/u/.cache/l7r-cargo-target/tool/karo-gate",
            "lane",
            "watchdog",
        ],
        // The lane's own program.
        &["/x/tool/karo-gate-lane", "lane", "watchdog"],
        &[
            "bash",
            "/karo/scripts/gates/karo-gate.sh",
            "lane",
            "watchdog",
        ],
        &["make", "-s", "watchdog", ""],
        // The Stop entry's launcher, before its exec.
        &["/bin/sh", "/karo/scripts/hooks/karo-hook", "Watchdog"],
    ] {
        assert!(starts_watchdog(&argv(start)), "{start:?}");
    }
    for other in [
        &["/usr/bin/karo-guard", "--idle-check"][..],
        &["bash", "/karo/scripts/gates/karo-gate.sh", "lane", "wait"],
        &["/usr/bin/other", "lane", "watchdog"],
        &["make", "watchdog-stop"],
        &["/bin/sh", "/karo/scripts/hooks/karo-hook", "Idle"],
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
    let clock = Held::new(&|| ());
    let (common, proc) = (clone.join(".git"), dir.path().join("proc"));
    assert!(clock.by(|c| watched(&common, &clone, &proc, 0.3, c)));
    assert_eq!(clock.paused.get(), Duration::from_millis(300));
}

// The coordinator's tree `c`, named so by its pool registry, with an open batch on its lane.
fn world() -> (TempDir, PathBuf) {
    let dir = TempDir::new("guard-watchdog-starting-turn");
    let coord = dir.path().join("c");
    std::fs::create_dir_all(coord.join(".git/karo-lane")).unwrap();
    let coord = coord.canonicalize().unwrap();
    let pool =
        json!({"trees": [{"tree": coord, "feature": "", "tasks": ["coordinator"], "since": ""}]});
    std::fs::write(coord.join(".git/builder-pool.json"), pool.to_string()).unwrap();
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    std::fs::write(
        coord.join(".git/karo-lane/lane.jsonl"),
        format!("{batch}\n"),
    )
    .unwrap();
    (dir, coord)
}

// The whole sequence: the watchdog wakes the session and exits, and the turn's end then runs the Stop's restart beside the lane
// rule. The stand-in gate wakes once, and its second run lives until the rule has judged, never taking the lock, as the real
// start has not yet while its launcher and the gate's wrapper run. Its shell is a starter by its `lane watchdog` words. The lane
// rule, reading the real `/proc`, finds the restart under way and passes the open batch.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_turn_end_after_a_wake_passes_the_watchdog_its_own_stop_restarts() {
    let (tmp, coord) = world();
    let woke = tmp.path().join("woke");
    let judged = tmp.path().join("judged");
    let gate = tmp.path().join("karo-gate.sh");
    let script = format!(
        "#!/bin/sh\nif [ ! -e {w} ]; then : > {w}; echo 'watchdog: the lane owes a line'; exit 0; fi\ntimeout 60 sh -c 'until [ -e {j} ]; do sleep 0.01; done'\nexit 0\n",
        w = woke.display(),
        j = judged.display()
    );
    // Written by a child process, through `write_executable`: a parallel test's fork can hold this process's write descriptor
    // open, and the wake's run would then fail with `Text file busy`, which is answered exit 0 with nothing.
    karo_os::testkit::write_executable(&gate, &script);
    let stop = json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": coord, "stop_hook_active": false});
    // the wake: the watchdog's lines reach the session, and it exits
    karo_text::env::set(GATE_VAR, &gate);
    let waking = cli(&stop.to_string());
    assert_eq!(waking.code, 2, "{waking:?}");
    // The turn's end: the Stop's restart and the lane rule side by side.
    let (g, s) = (gate.clone(), stop.to_string());
    let restart = std::thread::spawn(move || {
        karo_text::env::set(GATE_VAR, &g);
        cli(&s)
    });
    let proc = Path::new("/proc");
    // `poll::until`, not a `while` of the test's own, whose body would go unreached whenever the watchdog was already up. A
    // minute, and a gate that lives until the rule has judged: on a loaded machine neither five seconds nor three were enough.
    let _ = karo_base::poll::until(FIVE_S * 12, TEN_MS, || {
        process(proc, &coord, &starts_watchdog).is_some()
    });
    let said = judge_lane(
        &json!({"hook_event_name": "Stop", "last_assistant_message": "The batch runs."}),
        Some(&coord),
        proc,
    );
    std::fs::write(&judged, "").unwrap();
    let restarted = restart.join().unwrap();
    karo_text::env::unset(GATE_VAR);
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
    // the running watchdog: its lock held; in the stand-by's first pause it writes its wake line and exits
    let running = karo_os::tool::flock_within(&lane.join(WATCHDOG_LOCK), 5.0).unwrap();
    let running = RefCell::new(running);
    let wakes = || {
        let wake = json!({"utc": "2026-12-15T13:46:24Z", "t": 1.0, "event": "wake", "found": []});
        std::fs::write(lane.join("watchdog.jsonl"), format!("{wake}\n")).unwrap();
        // let go by `flock -u`, not by the drop alone: a forked child keeps a copy of the descriptor
        assert!(karo_os::tool::flock(&running.take().unwrap(), "-u"));
    };
    // the restart's gate, alive in `/proc` as the lane rule reads it
    let proc = tmp.path().join("proc");
    let said = RefCell::new(None);
    let stop = json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": coord, "stop_hook_active": false});
    let gate = |_: &mut Command| {
        let at = proc.join("41");
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(
            at.join("cmdline"),
            "bash\0/x/karo-gate.sh\0lane\0watchdog\0",
        )
        .unwrap();
        std::os::unix::fs::symlink(&coord, at.join("cwd")).unwrap();
        let last = json!({"hook_event_name": "Stop", "last_assistant_message": "The batch runs."});
        *said.borrow_mut() = Some(judge_lane(&last, Some(&coord), &proc));
        Ok(ran(0, ""))
    };
    let restarted = Held::new(&wakes).by(|c| cli_by(&stop.to_string(), c, &gate));
    assert_eq!(said.into_inner(), Some(Lane::Quiet), "{restarted:?}");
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
