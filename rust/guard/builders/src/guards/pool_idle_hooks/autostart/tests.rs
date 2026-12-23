// RED FIRST (477 T488, owed #251): nothing started the coordinator's watchdog at a session's start - the coordinator's own session
// starts it and is woken by its wake; every other session, a lock held, a stop and a refusal start or wake nothing.
// GUARD_EDIT_OK: feature 477 T488 - adding an operation: the watchdog started at session start, its cases

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{answer, cli, coordinator_tree, killed, stand_by, GATE_VAR, STANDBY_VAR};
use l7r_base::tempdir::TempDir;

// A clone whose pool registry holds its own directory `c` as the coordinator's tree, and a builder's `b1` beside it.
fn world(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let dir = TempDir::new(&format!("guard-watchdog-start-{tag}"));
    let coord = dir.path().join("c");
    let builder = dir.path().join("c/.worktrees/b1");
    std::fs::create_dir_all(coord.join(".git")).unwrap();
    std::fs::create_dir_all(builder.join(".git")).unwrap();
    let pool = json!({"trees": [
        {"tree": coord, "feature": "", "tasks": ["coordinator"], "since": ""},
        {"tree": builder, "feature": "477", "tasks": ["T488"], "since": ""},
    ]});
    std::fs::write(coord.join(".git/builder-pool.json"), pool.to_string()).unwrap();
    std::fs::write(builder.join(".git/builder-pool.json"), pool.to_string()).unwrap();
    (dir, coord, builder)
}

fn start(cwd: &Path) -> Value {
    json!({"hook_event_name": "SessionStart", "session_id": "s1", "cwd": cwd, "source": "startup"})
}

// Asserts COORDINATOR_KEPT_AWAKE.coordinator_alone.
#[test]
fn only_the_coordinator_s_own_session_is_watched() {
    let (_dir, coord, builder) = world("who");
    assert_eq!(
        coordinator_tree(&start(&coord.join("rust")), false),
        Some(coord.clone())
    );
    assert_eq!(coordinator_tree(&start(&coord), true), None);
    assert_eq!(coordinator_tree(&start(&builder), false), None);
    let mut agent = start(&coord);
    agent["agent_type"] = json!("builder");
    assert_eq!(coordinator_tree(&agent, false), None);
    let mut sub = start(&coord);
    sub["agent_id"] = json!("a1");
    assert_eq!(coordinator_tree(&sub, false), None);
    assert_eq!(coordinator_tree(&json!({}), false), None);
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_wake_reaches_the_session_and_a_stop_a_refusal_or_an_error_is_silent() {
    let woke = answer(
        Some(0),
        "watchdog: an owed item is due\nwatchdog: act on it\n",
    );
    assert_eq!(
        (woke.code, woke.stderr.as_str()),
        (2, "watchdog: an owed item is due\nwatchdog: act on it\n")
    );
    for (code, out) in [
        (Some(0), "watchdog: stopped (the GM asked)\n"),
        (Some(2), ""),
        (Some(1), ""),
        (Some(0), ""),
        (None, ""),
    ] {
        let a = answer(code, out);
        assert_eq!((a.code, a.stderr.as_str()), (0, ""), "{code:?} {out}");
    }
}

// A stand-in for the gate at `path`: it prints its args, its directory and the session id it was handed, exit 0.
fn stub(path: &Path) {
    // written by `install`, never this process: a script it wrote itself can be "Text file busy" when run (451 T160, repair r538)
    l7r_base::testkit::write_executable(
        path,
        "#!/bin/sh\necho \"watchdog: $1 $2 in $(pwd) for $CLAUDE_CODE_SESSION_ID\"\n",
    );
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_coordinator_s_start_runs_the_watchdog_once_by_its_lock() {
    let (dir, coord, builder) = world("run");
    let gate = dir.path().join("gate.sh");
    stub(&gate);
    l7r_base::env::set(GATE_VAR, &gate);
    let said = cli(&start(&coord).to_string());
    assert_eq!(said.code, 2, "{said:?}");
    let canon = coord.canonicalize().unwrap();
    let want = format!("watchdog: lane watchdog in {} for s1\n", canon.display());
    assert_eq!(said.stderr, want);
    // a builder's session starts none
    assert_eq!(cli(&start(&builder).to_string()).code, 0);
    // nor does a child session (`claude -p --agent builder`, 500 T29), even in the coordinator's tree
    let builder = l7r_lane::lane_wake::agent::testkit::hook(true);
    let child = cli(&start(&coord).to_string());
    drop(builder);
    assert_eq!(child.code, 0, "{child:?}");
    // 502 T36: the coordinator's own hook carries the same variable, and starts it: read from the hook, none started for 28.8 hours
    let main = l7r_lane::lane_wake::agent::testkit::hook(false);
    let own = cli(&start(&coord).to_string());
    drop(main);
    assert_eq!(own.stderr, want, "{own:?}");
    // one runs already (its lock held past the stand-by's bound, 477 T569): none started
    l7r_base::env::set(STANDBY_VAR, "0.2");
    let lock = coord.join(".git").join(l7r_base::names::LANE_DIR);
    let lock = lock.join(l7r_lane::lane_wake::WATCHDOG_LOCK);
    let held = l7r_base::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    assert_eq!(cli(&start(&coord).to_string()).code, 0);
    drop(held);
    // a gate that cannot be run wakes nothing
    l7r_base::env::set(GATE_VAR, dir.path().join("missing"));
    assert_eq!(cli(&start(&coord).to_string()).code, 0);
    l7r_base::env::unset(GATE_VAR);
    // no stand-in named: the tree's own gate, which this scratch tree lacks - nothing woken
    assert_eq!(cli(&start(&coord).to_string()).code, 0);
}

// A tree the registry names that is gone is compared as written (it cannot be resolved), so it holds no session's tree.
// Asserts COORDINATOR_KEPT_AWAKE.coordinator_alone.
#[test]
fn a_gone_tree_the_registry_names_holds_no_session() {
    let (dir, coord, _builder) = world("gone");
    let pool = json!({"trees": [
        {"tree": dir.path().join("gone"), "feature": "", "tasks": ["coordinator"], "since": ""},
    ]});
    std::fs::write(coord.join(".git/builder-pool.json"), pool.to_string()).unwrap();
    assert_eq!(coordinator_tree(&start(&coord), false), None);
}

// The entry that runs it: a `SessionStart` hook of the project's settings, `asyncRewake`, so its exit 2 wakes the session.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_session_start_entry_runs_it_with_async_rewake() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.claude/settings.json");
    let settings: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let entries = settings["hooks"]["SessionStart"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let hooks: Vec<Value> = entries
        .iter()
        .flat_map(|e| e["hooks"].as_array().cloned().unwrap_or_default())
        .collect();
    let ours = hooks.iter().find(|h| {
        h["command"]
            .as_str()
            .unwrap_or("")
            .ends_with("l7r-hook Watchdog") // the launcher maps Watchdog to --watchdog-start (477 T498)
    });
    assert!(ours.is_some_and(|h| h["asyncRewake"] == true), "{hooks:?}");
}

// GUARD_EDIT_OK: feature 477 T515 - the watchdog restarted at each Stop, its case
// RED FIRST (477 T515): the watchdog exits once it has woken the session, and only `SessionStart` started it - on 2026-12-14 it
// was down from 01:25Z, so nothing flagged three runner builders hung from ~04:10Z. A `Stop` entry of the project's settings
// runs the same start, `asyncRewake`, and a `Stop` input starts the watchdog as a session's start does.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_stop_entry_restarts_the_watchdog_after_its_wake() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.claude/settings.json");
    let settings: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let hooks: Vec<Value> = settings["hooks"]["Stop"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .flat_map(|e| e["hooks"].as_array().cloned().unwrap_or_default())
        .collect();
    let ours = hooks.iter().find(|h| {
        h["command"]
            .as_str()
            .unwrap_or("")
            .ends_with("l7r-hook Watchdog")
    });
    assert!(ours.is_some_and(|h| h["asyncRewake"] == true), "{hooks:?}");
    let (dir, coord, _builder) = world("stop");
    let gate = dir.path().join("gate.sh");
    stub(&gate);
    l7r_base::env::set(GATE_VAR, &gate);
    let stop = json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": coord, "stop_hook_active": false});
    let said = cli(&stop.to_string());
    l7r_base::env::unset(GATE_VAR);
    assert_eq!(said.code, 2, "{said:?}");
    let woke = said.stderr.starts_with("watchdog: lane watchdog in ");
    assert!(woke, "{said:?}");
}

// GUARD_EDIT_OK: feature 477 T569 - the restart's stand-by, its cases
// THE STAND-BY (477 T569): a held lock is waited for up to the bound, and only a watchdog that ended on a wake is started again - a
// stop, a log with no line or a last line that is no wake (a killed watchdog's own start) is not, nor one still running at the bound.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_stand_by_restarts_only_a_watchdog_that_ended_on_a_wake() {
    let (_dir, coord, _builder) = world("standby");
    let common = coord.join(".git");
    let lane = l7r_base::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let log = lane.join("watchdog.jsonl");
    // no watchdog's line at all
    assert!(!stand_by(&common, 0.0));
    for (last, restarts) in [("wake", true), ("stop", false), ("start", false)] {
        let lines = format!("{{\"event\":\"start\"}}\n{{\"event\":\"{last}\"}}\ntorn\n");
        std::fs::write(&log, lines).unwrap();
        assert_eq!(stand_by(&common, 0.0), restarts, "{last}");
    }
    // held past the bound: waited for, then left
    std::fs::write(&log, "{\"event\":\"wake\"}\n").unwrap();
    let held = l7r_base::tool::flock_within(&lane.join(l7r_lane::lane_wake::WATCHDOG_LOCK), 5.0)
        .unwrap()
        .unwrap();
    let began = std::time::Instant::now();
    assert!(!stand_by(&common, 0.3));
    assert!(began.elapsed() >= std::time::Duration::from_millis(300));
    drop(held);
    assert!(stand_by(&common, 0.3));
}

// 502 T36: a watchdog killed - itself, or under its launcher - is started again by the entry that ran it, and the session woken by
// the next one's wake; one something kills each time is started three times more and left.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_killed_watchdog_is_started_again_and_its_wake_reaches_the_session() {
    assert!(killed(None) && killed(Some(137)) && killed(Some(143)));
    assert!(!killed(Some(0)) && !killed(Some(2)) && !killed(Some(1)));
    let (dir, coord, _builder) = world("killed");
    let gate = dir.path().join("gate.sh");
    l7r_base::testkit::write_executable(
        &gate,
        "#!/bin/sh\necho x >> \"$PWD/runs\"\n[ $(wc -l < \"$PWD/runs\") -gt 1 ] || kill -9 $$\necho \"watchdog: up again\"\n",
    );
    l7r_base::env::set(GATE_VAR, &gate);
    let said = cli(&start(&coord).to_string());
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (2, "watchdog: up again\n")
    );
    std::fs::remove_file(coord.join("runs")).unwrap();
    l7r_base::testkit::write_executable(&gate, "#!/bin/sh\necho x >> \"$PWD/runs\"\nexit 137\n");
    let said = cli(&start(&coord).to_string());
    l7r_base::env::unset(GATE_VAR);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let runs = std::fs::read_to_string(coord.join("runs")).unwrap();
    assert_eq!(runs.lines().count(), 4);
}

// 502 T36: the stand-in the stall watchdog started holds the lock and wakes no one, so a turn end starts the session's own beside it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_stand_in_s_lock_holds_no_start() {
    let (dir, coord, _builder) = world("stand-in");
    let gate = dir.path().join("gate.sh");
    stub(&gate);
    l7r_base::env::set(GATE_VAR, &gate);
    l7r_base::env::set(STANDBY_VAR, "0.2");
    let lane = l7r_base::names::lane_dir(&coord.join(".git"));
    let _held = l7r_base::tool::flock_within(&lane.join(l7r_lane::lane_wake::WATCHDOG_LOCK), 5.0)
        .unwrap()
        .unwrap();
    let log = lane.join("watchdog.jsonl");
    std::fs::write(&log, "{\"event\":\"start\",\"unattended\":true}\n").unwrap();
    assert_eq!(cli(&start(&coord).to_string()).code, 2);
    std::fs::write(&log, "{\"event\":\"start\"}\n").unwrap();
    assert_eq!(cli(&start(&coord).to_string()).code, 0);
    l7r_base::env::unset(GATE_VAR);
    l7r_base::env::unset(STANDBY_VAR);
}

// GUARD_EDIT_OK: feature 477 T597 - a recorded stop held across turn ends, its case
// RED FIRST (477 T597): after `make watchdog-stop REASON='the weekly soft cap is reached'` (2026-12-16 ~02:5xZ and ~03:5xZ) the
// Stop's restart started the watchdog again at the next turn end, and it woke the session on free trees each turn while no new
// work could start. A stop standing - the log's last start or stop a stop - starts nothing and is named; a later start (`make
// watchdog`) or a cap set in `caps.json` after it lifts it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_recorded_stop_holds_until_a_start_or_a_cap_change_lifts_it() {
    let (dir, coord, _builder) = world("held");
    let gate = dir.path().join("gate.sh");
    stub(&gate);
    l7r_base::env::set(GATE_VAR, &gate);
    let caps = dir.path().join("usage-cap");
    std::fs::create_dir_all(&caps).unwrap();
    l7r_base::env::set("USAGE_CAP_DIR", &caps);
    let lane = l7r_base::names::lane_dir(&coord.join(".git"));
    std::fs::create_dir_all(&lane).unwrap();
    let log = lane.join("watchdog.jsonl");
    let stopped = "{\"event\":\"start\",\"t\":100}\n{\"event\":\"wake\",\"t\":150}\n{\"event\":\"stop\",\"t\":200,\"reason\":\"the weekly soft cap is reached\"}\n";
    std::fs::write(&log, stopped).unwrap();
    let stop = json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": coord, "stop_hook_active": false});
    let said = cli(&stop.to_string());
    assert_eq!((said.code, said.stderr.as_str()), (0, ""), "{said:?}");
    let named = said.stdout.contains("the weekly soft cap is reached");
    assert!(named, "{said:?}");
    assert!(said.stdout.contains("make watchdog"), "{said:?}");
    // a session's start holds to it too
    assert_eq!(cli(&start(&coord).to_string()).code, 0);
    // a cap set before the stop lifts nothing; one set after it does
    std::fs::write(
        caps.join("caps.json"),
        "{\"a1\":{\"cap\":85,\"set_at\":150}}",
    )
    .unwrap();
    assert_eq!(cli(&stop.to_string()).code, 0);
    std::fs::write(
        caps.join("caps.json"),
        "{\"a1\":{\"cap\":85,\"set_at\":250}}",
    )
    .unwrap();
    assert_eq!(cli(&stop.to_string()).code, 2);
    // a start after the stop (`make watchdog`) lifts it
    std::fs::remove_file(caps.join("caps.json")).unwrap();
    assert_eq!(cli(&stop.to_string()).code, 0);
    std::fs::write(
        &log,
        format!("{stopped}{{\"event\":\"start\",\"t\":300}}\n"),
    )
    .unwrap();
    assert_eq!(cli(&stop.to_string()).code, 2);
    l7r_base::env::unset(GATE_VAR);
    l7r_base::env::unset("USAGE_CAP_DIR");
}

// RED FIRST (494 T91): a coordinator the runner restarted onto an update said nothing and began no turn. Its resumed start, in
// the main checkout and not its tree, is told once with the exit that wakes it; any other start or session is not.
// Asserts COORDINATOR_KEPT_AWAKE.restart_on_update.
// GUARD_EDIT_OK: feature 494 T91 - adding an operation: a restarted coordinator told so, its cases
#[test]
fn a_session_the_runner_restarted_is_told_once_and_woken() {
    let (dir, coord, _builder) = world("restarted");
    // the coordinator's tree is another than the one the session starts in
    let tree = dir.path().join("coordinator");
    std::fs::create_dir_all(&tree).unwrap();
    let pool =
        json!({"trees": [{"tree": tree, "feature": "", "tasks": ["coordinator"], "since": ""}]});
    std::fs::write(coord.join(".git/builder-pool.json"), pool.to_string()).unwrap();
    let common = coord.join(".git");
    let tried = json!({"event": "try", "session": "s1", "job": "j1", "from": "2.1.352", "to": "2.1.353", "running": []});
    l7r_lane::respawn::append(&common, &tried).unwrap();
    let mut back = start(&coord);
    // a start that is no resume, a sub-agent's and another session's are told nothing
    assert_eq!(cli(&back.to_string()).code, 0);
    back["source"] = json!("resume");
    let mut other = back.clone();
    other["session_id"] = json!("s2");
    assert_eq!(cli(&other.to_string()).code, 0);
    let mut sub = back.clone();
    sub["agent_id"] = json!("a1");
    assert_eq!(cli(&sub.to_string()).code, 0);
    let said = cli(&back.to_string());
    assert_eq!(said.code, 2, "{said:?}");
    let watchdog = format!("starts it again in {}", tree.display());
    for want in ["from Claude Code 2.1.352 to 2.1.353", &watchdog] {
        assert!(said.stderr.contains(want), "{want}: {said:?}");
    }
    // told once; and the end of its turn starts the watchdog in its tree, though it stands in the main checkout (T91's plan review)
    let gate = dir.path().join("gate.sh");
    stub(&gate);
    l7r_base::env::set(GATE_VAR, &gate);
    let stop = json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": coord});
    let woke = cli(&stop.to_string());
    let canon = tree.canonicalize().unwrap();
    let want = format!("watchdog: lane watchdog in {} for s1\n", canon.display());
    assert_eq!((woke.code, woke.stderr), (2, want));
    // another session standing there starts none
    other["hook_event_name"] = json!("Stop");
    assert_eq!(cli(&other.to_string()).code, 0);
    l7r_base::env::unset(GATE_VAR);
}
