// The coordinator's own session starts its watchdog and is woken by its wake; every other session, a lock held, a stop and a refusal
// start or wake nothing.

use std::cell::Cell;
use std::ffi::OsStr;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::{answer, cli, cli_by, coordinator_tree, killed, stand_by, GATE_VAR, STANDBY_VAR};
use crate::guards::pool_idle_hooks::starting::{Clock, REAL};
use karo_hooks::protocol::Reply;
use karo_os::tempdir::TempDir;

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

// The clock of a wait that takes no time: each pause runs `meanwhile` and moves the time on by its length.
pub(in super::super) struct Held<'a> {
    from: Instant,
    pub(in super::super) paused: Cell<Duration>,
    meanwhile: &'a dyn Fn(),
}

impl<'a> Held<'a> {
    pub(in super::super) fn new(meanwhile: &'a dyn Fn()) -> Self {
        Self {
            from: Instant::now(),
            paused: Cell::new(Duration::ZERO),
            meanwhile,
        }
    }

    // `ask` given this clock.
    pub(in super::super) fn by<T>(&self, ask: impl FnOnce(Clock) -> T) -> T {
        let pause = |d: Duration| {
            (self.meanwhile)();
            self.paused.set(self.paused.get() + d);
        };
        ask(Clock {
            now: &|| self.from + self.paused.get(),
            pause: &pause,
        })
    }
}

// What a run of the gate that ended with the wait status `status` printed.
pub(in super::super) fn ran(status: i32, out: &str) -> Output {
    Output {
        status: ExitStatus::from_raw(status),
        stdout: out.as_bytes().to_vec(),
        stderr: Vec::new(),
    }
}

// [`cli`] with the gate answered in memory: it says its words, its directory and the session id it was handed, exit 0.
fn cli_said(stdin: &str) -> Reply {
    let gate = |asked: &mut Command| {
        let words: Vec<_> = asked.get_args().map(OsStr::to_string_lossy).collect();
        let at = asked.get_current_dir().unwrap().canonicalize().unwrap();
        let id = asked
            .get_envs()
            .find(|(name, _)| *name == "CLAUDE_CODE_SESSION_ID");
        let id = id.unwrap().1.unwrap().to_string_lossy();
        let said = format!(
            "watchdog: {} in {} for {id}\n",
            words.join(" "),
            at.display()
        );
        Ok(ran(0, &said))
    };
    Held::new(&|| ()).by(|clock| cli_by(stdin, clock, &gate))
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_coordinator_s_start_runs_the_watchdog_once_by_its_lock() {
    let (dir, coord, builder) = world("run");
    let said = cli_said(&start(&coord).to_string());
    assert_eq!(said.code, 2, "{said:?}");
    let canon = coord.canonicalize().unwrap();
    let want = format!("watchdog: lane watchdog in {} for s1\n", canon.display());
    assert_eq!(said.stderr, want);
    // a builder's session starts none
    assert_eq!(cli_said(&start(&builder).to_string()).code, 0);
    // nor does a child session (`claude -p --agent builder`), even in the coordinator's tree
    let builder = karo_lane_facts::agent::testkit::hook(true);
    let child = cli_said(&start(&coord).to_string());
    drop(builder);
    assert_eq!(child.code, 0, "{child:?}");
    // the coordinator's own hook carries `CLAUDE_CODE_CHILD_SESSION` too, and starts it: only the session's own process tells a child
    // session
    let main = karo_lane_facts::agent::testkit::hook(false);
    let own = cli_said(&start(&coord).to_string());
    drop(main);
    assert_eq!(own.stderr, want, "{own:?}");
    // one runs already (its lock held past the stand-by's bound): none started
    karo_text::env::set(STANDBY_VAR, "0.2");
    let lock = coord.join(".git").join(karo_text::names::LANE_DIR);
    let lock = lock.join(karo_lane::lane_wake::WATCHDOG_LOCK);
    let held = karo_os::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    assert_eq!(cli_said(&start(&coord).to_string()).code, 0);
    karo_os::tool::flock_released(&held);
    // a gate that cannot be run wakes nothing
    karo_text::env::set(GATE_VAR, dir.path().join("missing"));
    assert_eq!(cli(&start(&coord).to_string()).code, 0);
    karo_text::env::unset(GATE_VAR);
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
            .ends_with("karo-hook Watchdog") // the launcher maps Watchdog to --watchdog-start
    });
    assert!(ours.is_some_and(|h| h["asyncRewake"] == true), "{hooks:?}");
}

// The watchdog exits once it has woken the session, so a session's start alone would leave it down after its first wake. A `Stop`
// entry of the project's settings runs the same start, `asyncRewake`, and a `Stop` input starts the watchdog as a session's start does.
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
            .ends_with("karo-hook Watchdog")
    });
    assert!(ours.is_some_and(|h| h["asyncRewake"] == true), "{hooks:?}");
    let (_dir, coord, _builder) = world("stop");
    let stop = json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": coord, "stop_hook_active": false});
    let said = cli_said(&stop.to_string());
    assert_eq!(said.code, 2, "{said:?}");
    let woke = said.stderr.starts_with("watchdog: lane watchdog in ");
    assert!(woke, "{said:?}");
}

// THE STAND-BY: a held lock is waited for up to the bound, and only a watchdog that ended on a wake is started again - a stop, a log
// with no line or a last line that is no wake (a killed watchdog's own start) is not, nor one still running at the bound.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_stand_by_restarts_only_a_watchdog_that_ended_on_a_wake() {
    let (_dir, coord, _builder) = world("standby");
    let common = coord.join(".git");
    let lane = karo_text::names::lane_dir(&common);
    std::fs::create_dir_all(&lane).unwrap();
    let log = lane.join("watchdog.jsonl");
    // no watchdog's line at all
    assert!(!stand_by(&common, 0.0, REAL));
    for (last, restarts) in [("wake", true), ("stop", false), ("start", false)] {
        let lines = format!("{{\"event\":\"start\"}}\n{{\"event\":\"{last}\"}}\ntorn\n");
        std::fs::write(&log, lines).unwrap();
        assert_eq!(stand_by(&common, 0.0, REAL), restarts, "{last}");
    }
    // what went to the desk's helper is no wake of the session's
    let desk = "{\"event\":\"start\"}\n{\"event\":\"wake\",\"desk\":true}\n";
    std::fs::write(&log, desk).unwrap();
    assert!(!stand_by(&common, 0.0, REAL));
    // held past the bound: waited for, then left
    std::fs::write(&log, "{\"event\":\"wake\"}\n").unwrap();
    let held = karo_os::tool::flock_within(&lane.join(karo_lane::lane_wake::WATCHDOG_LOCK), 5.0)
        .unwrap()
        .unwrap();
    let clock = Held::new(&|| ());
    assert!(!clock.by(|c| stand_by(&common, 0.3, c)));
    assert!(clock.paused.get() >= Duration::from_millis(300));
    karo_os::tool::flock_released(&held);
    assert!(stand_by(&common, 0.3, REAL));
}

// A watchdog killed - itself, or under its launcher - is started again by the entry that ran it, and the session woken by the next
// one's wake; one something kills each time is started three times more and left.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_killed_watchdog_is_started_again_and_its_wake_reaches_the_session() {
    assert!(killed(None) && killed(Some(137)) && killed(Some(143)));
    assert!(!killed(Some(0)) && !killed(Some(2)) && !killed(Some(1)));
    let (_dir, coord, _builder) = world("killed");
    let runs = Cell::new(0);
    // each run killed as it starts while there are no more than `dies` of them
    let entry = |dies: i32, how: i32| {
        runs.set(0);
        let gate = |_: &mut Command| {
            runs.set(runs.get() + 1);
            Ok(if runs.get() > dies {
                ran(0, "watchdog: up again\n")
            } else {
                ran(how, "")
            })
        };
        let clock = Held::new(&|| ());
        let said = clock.by(|c| cli_by(&start(&coord).to_string(), c, &gate));
        (
            said.code,
            said.stderr,
            runs.get(),
            clock.paused.get().as_secs(),
        )
    };
    // by a signal, a pause before the next start
    let up = "watchdog: up again\n".to_owned();
    assert_eq!(entry(1, 9), (2, up, 2, 1));
    // under its launcher, whose exit is 128 and the signal's number
    assert_eq!(entry(9, 137 << 8), (0, String::new(), 4, 3));
}

// The stand-in the stall watchdog started holds the lock and wakes no one, so a turn end starts the session's own beside it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_stand_in_s_lock_holds_no_start() {
    let (_dir, coord, _builder) = world("stand-in");
    karo_text::env::set(STANDBY_VAR, "0.2");
    let lane = karo_text::names::lane_dir(&coord.join(".git"));
    let _held = karo_os::tool::flock_within(&lane.join(karo_lane::lane_wake::WATCHDOG_LOCK), 5.0)
        .unwrap()
        .unwrap();
    let log = lane.join("watchdog.jsonl");
    std::fs::write(&log, "{\"event\":\"start\",\"unattended\":true}\n").unwrap();
    assert_eq!(cli_said(&start(&coord).to_string()).code, 2);
    std::fs::write(&log, "{\"event\":\"start\"}\n").unwrap();
    assert_eq!(cli_said(&start(&coord).to_string()).code, 0);
    karo_text::env::unset(STANDBY_VAR);
}

// After `make watchdog-stop REASON='the weekly soft cap is reached'` the next turn end must not start the watchdog again: it would
// wake the session each turn while no new work can start. A stop standing - the log's last start or stop a stop - starts nothing and
// is named; a later start (`make watchdog`) or a cap set in `caps.json` after it lifts it.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_recorded_stop_holds_until_a_start_or_a_cap_change_lifts_it() {
    let (dir, coord, _builder) = world("held");
    let caps = dir.path().join("usage-cap");
    std::fs::create_dir_all(&caps).unwrap();
    karo_text::env::set("USAGE_CAP_DIR", &caps);
    let lane = karo_text::names::lane_dir(&coord.join(".git"));
    std::fs::create_dir_all(&lane).unwrap();
    let log = lane.join("watchdog.jsonl");
    let stopped = "{\"event\":\"start\",\"t\":100}\n{\"event\":\"wake\",\"t\":150}\n{\"event\":\"stop\",\"t\":200,\"reason\":\"the weekly soft cap is reached\"}\n";
    std::fs::write(&log, stopped).unwrap();
    let stop = json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": coord, "stop_hook_active": false});
    let said = cli_said(&stop.to_string());
    assert_eq!((said.code, said.stderr.as_str()), (0, ""), "{said:?}");
    let named = said.stdout.contains("the weekly soft cap is reached");
    assert!(named, "{said:?}");
    assert!(said.stdout.contains("make watchdog"), "{said:?}");
    // a session's start holds to it too
    assert_eq!(cli_said(&start(&coord).to_string()).code, 0);
    // a cap set before the stop lifts nothing; one set after it does
    std::fs::write(
        caps.join("caps.json"),
        "{\"a1\":{\"cap\":85,\"set_at\":150}}",
    )
    .unwrap();
    assert_eq!(cli_said(&stop.to_string()).code, 0);
    std::fs::write(
        caps.join("caps.json"),
        "{\"a1\":{\"cap\":85,\"set_at\":250}}",
    )
    .unwrap();
    assert_eq!(cli_said(&stop.to_string()).code, 2);
    // a start after the stop (`make watchdog`) lifts it
    std::fs::remove_file(caps.join("caps.json")).unwrap();
    assert_eq!(cli_said(&stop.to_string()).code, 0);
    std::fs::write(
        &log,
        format!("{stopped}{{\"event\":\"start\",\"t\":300}}\n"),
    )
    .unwrap();
    assert_eq!(cli_said(&stop.to_string()).code, 2);
    karo_text::env::unset("USAGE_CAP_DIR");
}

// A coordinator the runner restarted onto an update begins no turn by itself. Its resumed start, in the main checkout and not its tree,
// is told once with the exit that wakes it; any other start or session is not.
// Asserts COORDINATOR_KEPT_AWAKE.restart_on_update.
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
    karo_lane::respawn::append(&common, &tried).unwrap();
    let mut back = start(&coord);
    // a start that is no resume, a sub-agent's and another session's are told nothing
    assert_eq!(cli_said(&back.to_string()).code, 0);
    back["source"] = json!("resume");
    let mut other = back.clone();
    other["session_id"] = json!("s2");
    assert_eq!(cli_said(&other.to_string()).code, 0);
    let mut sub = back.clone();
    sub["agent_id"] = json!("a1");
    assert_eq!(cli_said(&sub.to_string()).code, 0);
    let said = cli_said(&back.to_string());
    assert_eq!(said.code, 2, "{said:?}");
    let watchdog = format!("starts it again in {}", tree.display());
    for want in ["from Claude Code 2.1.352 to 2.1.353", &watchdog] {
        assert!(said.stderr.contains(want), "{want}: {said:?}");
    }
    // told once; and the end of its turn starts the watchdog in its tree, though it stands in the main checkout
    let stop = json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": coord});
    let woke = cli_said(&stop.to_string());
    let canon = tree.canonicalize().unwrap();
    let want = format!("watchdog: lane watchdog in {} for s1\n", canon.display());
    assert_eq!((woke.code, woke.stderr), (2, want));
    // another session standing there starts none
    other["hook_event_name"] = json!("Stop");
    assert_eq!(cli_said(&other.to_string()).code, 0);
}
