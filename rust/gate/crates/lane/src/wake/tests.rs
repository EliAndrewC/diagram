//! The wake-up (feature 461 T20) on a scratch common directory and a clock of its own: the owed lines past the mark printed once
//! and the mark moved, the wait blocking until one comes; a dead runner over an open batch said once a death and only after the
//! grace; the quiet cases - a live runner, no open batch; the command's knobs and its exits.

use std::cell::{Cell, RefCell};
use std::path::Path;

use l7r_shared::lane_wake::heartbeat::HEARTBEAT_S;
use l7r_shared::tempdir::TempDir;
use serde_json::{json, Value};

use super::{
    dead, unserved, wait, wait_cli, waiting_on, Wait, DEAD, FIXUP_STALL_S, SETTLE_S, STALL_S,
};
use crate::log::{self, HandIn};

/// The age at which a hold is stale on these tests' clock (461 T152), which starts at 1000 s: a hold placed at the epoch is stale
/// from the tenth sleep on (1050 s), and one placed in 2026 - ahead of the clock, so zero seconds old - never.
const HOLD_S: f64 = 1050.0;

/// The most sleeps a wait of these tests may take on its fake clock (461 T108): 20 times the 50 of the longest wait here, and at
/// 5 s a poll 83 minutes of the wait's own time, past the stall bound's 45.
const SLEEPS: usize = 1000;

/// Each fake sleep's first step, its count given: a wait still asleep past [`SLEEPS`] is red here. WHY (461 T108): a fake sleep
/// returns at once, so a wait whose line never comes - the code under it wrong, or the stub of a red-first run - spins with no end;
/// one did for 25 minutes (2026-11-28T00:03Z, the T56 builder's stubbed `unserved`, ended by hand). No wall-clock timeout: it counts
/// the wait's own polls, so the same run is red at the same sleep on any machine under any load.
fn tick(n: usize) {
    assert!(n <= SLEEPS, "{n} sleeps and no line came");
}

fn line(common: &Path, event: &str, fields: &Value) {
    log::append(common, "2026-11-28T03:00:00Z", event, fields).unwrap();
}

fn owed(common: &Path, text: &str) {
    line(common, "owed", &json!({"batch": "461-1", "line": text}));
}

/// A wait on `common` over a clock that each sleep moves on, the runner `alive` as given, and `at_sleep` run at each sleep with its
/// count; the lines it returned and the sleeps it took.
fn run(
    common: &Path,
    alive: bool,
    at_sleep: &dyn Fn(usize),
) -> (Result<Vec<String>, String>, usize) {
    run_on(common, alive, None, at_sleep)
}

/// [`run`] with the hand-ins waiting given, as from phase 2's base (461 T56).
fn run_on(
    common: &Path,
    alive: bool,
    waiting: Option<&dyn Fn() -> Vec<HandIn>>,
    at_sleep: &dyn Fn(usize),
) -> (Result<Vec<String>, String>, usize) {
    let clock = Cell::new(1000.0);
    let sleeps = Cell::new(0);
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        tick(sleeps.get());
        at_sleep(sleeps.get());
    };
    let alive = move || alive;
    let w = Wait {
        common,
        poll_s: 5.0,
        grace_s: 30.0,
        stall_s: STALL_S,
        fixup_stall_s: FIXUP_STALL_S,
        hold_s: HOLD_S,
        heartbeat_s: HEARTBEAT_S,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting,
        pool_idle: None,
        offer: None,
    };
    (wait(&w), sleeps.get())
}

/// A sleep that does nothing more: the first test asserts it was never reached, the dead runner's test reaches it.
fn nothing(_: usize) {}

/// 461 T108: a wait whose line never comes - the code under it wrong, or a stub's - ends red at the fake clock's ceiling, where it
/// spun on a sleep that returns at once until the run was killed (25 minutes, 2026-11-28T00:03Z).
#[test]
#[should_panic(expected = "1001 sleeps and no line came")]
fn a_wait_whose_line_never_comes_ends_red_at_the_fake_clock_s_ceiling() {
    let t = TempDir::new("lane-wake-never");
    let _ = run(t.path(), false, &nothing);
}

/// The live runner's wait, which reads the log each tick, ends the same way.
#[test]
#[should_panic(expected = "1001 sleeps and no line came")]
fn a_live_wait_whose_line_never_comes_ends_red_too() {
    let t = TempDir::new("lane-wake-never-live");
    let _ = run_live_at(t.path(), 0.0, &nothing);
}

#[test]
fn owed_lines_past_the_mark_are_printed_once_and_the_wait_blocks_for_the_next() {
    let t = TempDir::new("lane-wake-once");
    let c = t.path();
    line(
        c,
        "batch",
        &json!({"batch": "461-1", "changes": ["a1b2c3d4e5"]}),
    );
    owed(
        c,
        "lane: batch 461-1 landed - 461 T01 (1 change(s), 1 run(s), 4.2 minutes)",
    );
    line(
        c,
        "landed",
        &json!({"batch": "461-1", "landed": ["a1b2c3d4e5"]}),
    );
    let (got, sleeps) = run(c, false, &nothing);
    assert_eq!(
        got.unwrap(),
        ["lane: batch 461-1 landed - 461 T01 (1 change(s), 1 run(s), 4.2 minutes)"]
    );
    assert_eq!(sleeps, 0);
    // nothing past the mark now: the wait sleeps until the lane owes the next line, and prints that one alone
    let (got, sleeps) = run(c, false, &|n| {
        if n == 3 {
            owed(c, "lane: batch 461-2 landed");
        }
    });
    assert_eq!(got.unwrap(), ["lane: batch 461-2 landed"]);
    assert_eq!(sleeps, 3);
}

#[test]
fn a_dead_runner_over_an_open_batch_is_said_once_a_death_after_the_grace() {
    let t = TempDir::new("lane-wake-dead");
    let c = t.path();
    line(c, "start", &json!({"pid": 7, "why": "make lane-start"}));
    line(
        c,
        "batch",
        &json!({"batch": "461-1", "changes": ["a1b2c3d4e5", "f6a7b8c9d0"]}),
    );
    line(
        c,
        "carry",
        &json!({"batch": "461-1", "code": 1, "conflict": ["x.rs"]}),
    );
    line(
        c,
        "stop",
        &json!({"pid": 7, "why": "error: lane: batch 461-1: carry stopped"}),
    );
    let (got, sleeps) = run(c, false, &nothing);
    assert_eq!(
        got.unwrap(),
        ["lane: the runner is not running and batch 461-1 is open (2 change(s), gating 1; it stopped: error: lane: batch 461-1: carry stopped) - make lane-start resumes it"]
    );
    // the grace: 30 s of 5 s polls, the first poll at once
    assert_eq!(sleeps, 6);
    let last = log::read(c).pop().unwrap();
    assert_eq!(
        (last["event"].as_str(), last["why"].as_str()),
        (Some("owed"), Some(DEAD))
    );
    // said once a death: the re-armed wait blocks until the lane owes another line
    let (got, _) = run(c, false, &|n| {
        if n == 20 {
            owed(c, "lane: batch 461-1 landed");
        }
    });
    assert_eq!(got.unwrap(), ["lane: batch 461-1 landed"]);
    // a runner started again and killed with no stop line: a new death, said again
    line(c, "start", &json!({"pid": 8, "why": "resume 461-1"}));
    let (got, _) = run(c, false, &nothing);
    assert!(got.unwrap()[0]
        .ends_with("it ended with no stop line (killed)) - make lane-start resumes it"));
}

#[test]
fn a_red_run_s_own_line_tells_the_death_so_one_red_wakes_once() {
    let t = TempDir::new("lane-wake-red");
    let c = t.path();
    line(c, "start", &json!({"pid": 7, "why": "make lane-start"}));
    line(
        c,
        "batch",
        &json!({"batch": "461-1", "changes": ["a1b2c3d4e5"]}),
    );
    // the runner's own line that it stopped with the batch open (461 T15: a `make` with no exit code), then its stop
    line(
        c,
        "owed",
        &json!({"batch": "461-1", "stopped": true, "line": "lane: batch 461-1: make land ended with no exit code at attempt 1 (it could not start, or was killed) - the runner stopped, the batch open: a.log"}),
    );
    line(
        c,
        "stop",
        &json!({"pid": 7, "why": "error: lane: batch 461-1 red"}),
    );
    let (got, _) = run(c, false, &nothing);
    assert!(got.unwrap()[0].contains("no exit code at attempt 1"));
    // the re-armed wait, far past the grace, says no death: the runner's line told it
    let (got, sleeps) = run(c, false, &|n| {
        if n == 20 {
            owed(c, "lane: batch 461-1 landed");
        }
    });
    assert_eq!(
        (got.unwrap(), sleeps),
        (vec!["lane: batch 461-1 landed".to_owned()], 20)
    );
    assert!(!log::read(c).iter().any(|l| l["why"] == DEAD));
}

/// 464 T67: a runner that stops on an error while the wait runs wakes it, though its own `owed` line was shown first at a prompt
/// (the mark moved past it) - lane-24's runner stopped at 21:45Z on 2026-11-29 and the wait blocked on; an idle stop stays quiet.
#[test]
fn a_runner_stopping_on_an_error_during_the_wait_wakes_it_though_the_prompt_took_its_line() {
    let t = TempDir::new("lane-wake-stopped");
    let c = t.path();
    line(c, "start", &json!({"pid": 7, "why": "make lane-start"}));
    line(
        c,
        "stop",
        &json!({"pid": 7, "why": "error: an earlier stop"}),
    );
    line(c, "start", &json!({"pid": 8, "why": "resume 461-1"}));
    line(
        c,
        "batch",
        &json!({"batch": "461-1", "changes": ["a1b2c3d4e5"]}),
    );
    let (got, sleeps) = run(c, false, &|n| {
        if n == 1 {
            line(c, "stop", &json!({"pid": 8, "why": "idle"}));
        }
        if n == 2 {
            line(
                c,
                "owed",
                &json!({"batch": "461-1", "stopped": true, "line": "lane: batch 461-1: make land's first pass refused at attempt 2"}),
            );
            line(
                c,
                "stop",
                &json!({"pid": 8, "why": "error: lane: batch 461-1: refused"}),
            );
            // the prompt hook shows the owed line first
            let _ = l7r_shared::lane_wake::take_unread(c);
        }
    });
    let got = got.unwrap();
    assert_eq!(sleeps, 2);
    assert_eq!(got.len(), 1);
    let said = &got[0];
    let both = said.contains("the runner stopped (error: lane: batch 461-1: refused)");
    assert!(both && said.contains("make lane"), "{got:?}");
}

/// 461 T15: a red attempt's ejection owes its line while the runner goes on to the next attempt, so it tells no death - a runner
/// killed after it leaves the batch open, and that death is said once.
#[test]
fn an_ejection_s_line_tells_no_death_so_a_runner_killed_after_it_is_said() {
    let t = TempDir::new("lane-wake-ejected");
    let c = t.path();
    line(c, "start", &json!({"pid": 7, "why": "make lane-start"}));
    line(
        c,
        "batch",
        &json!({"batch": "461-1", "changes": ["a1b2c3d4e5", "f6a7b8c9d0"]}),
    );
    owed(c, "lane: batch 461-1 red at attempt 1 - 461 T02 ejected as repair r1 (red: lib/two test) - make builder-next hands it to a fresh builder: a.log");
    let (got, _) = run(c, false, &nothing);
    assert!(got.unwrap()[0].contains("ejected as repair r1"));
    // far past the grace (50 polls against the grace's 6) a wait that said nothing fails here, so the old rule's silence is a red, not
    // a hang on the fake clock; one line, so the guard no right answer reaches leaves no line unrun (461 T62)
    let (got, _) = run(c, false, &|n| assert!(n < 50));
    assert!(got.unwrap()[0].starts_with("lane: the runner is not running and batch 461-1 is open"));
    assert_eq!(log::read(c).iter().filter(|l| l["why"] == DEAD).count(), 1);
}

#[test]
fn a_live_runner_or_no_open_batch_is_quiet() {
    let t = TempDir::new("lane-wake-quiet");
    let c = t.path();
    line(
        c,
        "batch",
        &json!({"batch": "461-1", "changes": ["a1b2c3d4e5"]}),
    );
    let (got, _) = run(c, true, &|n| {
        if n == 12 {
            owed(c, "lane: escape");
        }
    });
    assert_eq!(got.unwrap(), ["lane: escape"]);
    // the batch landed and the runner gone (idle, or make lane-stop): nothing is stranded, so nothing is said
    line(
        c,
        "landed",
        &json!({"batch": "461-1", "landed": ["a1b2c3d4e5"]}),
    );
    line(c, "stop", &json!({"pid": 7, "why": "idle"}));
    let (got, _) = run(c, false, &|n| {
        if n == 12 {
            owed(c, "lane: escape 2");
        }
    });
    assert_eq!(got.unwrap(), ["lane: escape 2"]);
    assert!(!log::read(c).iter().any(|l| l["why"] == DEAD));
    assert!(dead(&log::read(c)).is_none());
    // no log at all: no batch, no runner, nothing written
    assert!(dead(&[]).is_none());
}

#[test]
fn a_runner_seen_inside_the_grace_starts_it_again() {
    let t = TempDir::new("lane-wake-grace");
    let c = t.path();
    line(
        c,
        "batch",
        &json!({"batch": "461-1", "changes": ["a1b2c3d4e5"]}),
    );
    // the runner gone at polls 0-4, holding the lock at poll 5, gone again after: the grace runs from poll 6, so the line comes at 12
    let polls = RefCell::new(0);
    let clock = Cell::new(0.0);
    let now = || clock.get();
    let sleep = |s: f64| clock.set(clock.get() + s);
    let alive = || {
        // one poll a sleep here, so the polls are this wait's count
        tick(*polls.borrow());
        *polls.borrow_mut() += 1;
        *polls.borrow() == 6
    };
    let w = Wait {
        common: c,
        poll_s: 5.0,
        grace_s: 30.0,
        stall_s: STALL_S,
        fixup_stall_s: FIXUP_STALL_S,
        hold_s: HOLD_S,
        heartbeat_s: HEARTBEAT_S,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: None,
        pool_idle: None,
        offer: None,
    };
    assert!(wait(&w).unwrap()[0].contains("batch 461-1 is open"));
    assert!((clock.get() - 60.0).abs() < 1e-9);
}

#[test]
fn the_command_prints_the_lines_and_refuses_a_knob_that_is_no_number() {
    let t = TempDir::new("lane-wake-cli");
    let c = t.path();
    owed(c, "lane: one");
    owed(c, "lane: two");
    let got = wait_cli(c, &|_| None);
    assert_eq!(
        (got.stdout.as_str(), got.code),
        ("lane: one\nlane: two\n", 0)
    );
    // nothing past the mark: the command sleeps on the real clock until a line comes
    let writer = {
        let c = c.to_path_buf();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            owed(&c, "lane: three");
        })
    };
    let slept = wait_cli(c, &|k| (k == "LANE_WAIT_POLL_S").then(|| "0.01".to_owned()));
    writer.join().unwrap();
    assert_eq!(slept.stdout, "lane: three\n");
    let bad = wait_cli(c, &|k| {
        (k == "LANE_DEAD_GRACE_S").then(|| "soon".to_owned())
    });
    assert_eq!(bad.code, 2);
    assert!(bad.stderr.contains("LANE_DEAD_GRACE_S=soon"));
}

#[test]
fn a_dead_line_that_cannot_be_written_is_an_error() {
    use std::os::unix::fs::PermissionsExt as _;
    let t = TempDir::new("lane-wake-ro");
    let c = t.path();
    line(
        c,
        "batch",
        &json!({"batch": "461-1", "changes": ["a1b2c3d4e5"]}),
    );
    let file = log::path(c);
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();
    let got = wait_cli(c, &|k| (k != "HAND_IN_BASE").then(|| "0".to_owned()));
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(got.code, 1);
    assert!(got.stderr.contains("lane.jsonl"));
}

fn hand_in(tasks: &str, commit: &str, at: &str) -> HandIn {
    HandIn {
        feature: "461".to_owned(),
        tasks: tasks.split(',').map(str::to_owned).collect(),
        commit: commit.to_owned(),
        at: at.to_owned(),
        repair_of: None,
        build_half: false,
    }
}

/// 461 T56: from phase 2's base every hand-in starts the runner, so a waiting hand-in no runner serves (its start failed) is said
/// once a hand-in after the grace - a later hand-in whose start fails too said itself - and phase 1's is quiet.
#[test]
fn a_waiting_hand_in_no_runner_serves_is_said_once_from_phase_2_s_base() {
    let t = TempDir::new("lane-wake-unserved");
    let c = t.path();
    let one = hand_in("T12", "a1b2c3d4e5f6", "2026-11-28T04:00:00Z");
    let ins = RefCell::new(vec![one.clone()]);
    let waiting = || ins.borrow().clone();
    // phase 1 (no seam): quiet far past the grace
    let (got, _) = run_on(c, false, None, &|n| {
        if n == 20 {
            owed(c, "lane: phase 1");
        }
    });
    assert_eq!(got.unwrap(), ["lane: phase 1"]);
    // phase 2, no lane line at all: said after the grace, naming the hand-in
    let (got, sleeps) = run_on(c, false, Some(&waiting), &|n| assert!(n < 50));
    assert_eq!(
        got.unwrap(),
        ["lane: the runner is not running and 1 hand-in(s) wait with no batch formed (461 T12 (a1b2c3d4e5); no runner has started) - make lane-start starts it"]
    );
    assert_eq!(sleeps, 6);
    let last = log::read(c).pop().unwrap();
    assert_eq!(
        (last["why"].as_str(), &last["unserved"]),
        (Some(DEAD), &json!(["a1b2c3d4e5f6"]))
    );
    // said once: the re-armed wait blocks until another line
    let (got, _) = run_on(c, false, Some(&waiting), &|n| {
        if n == 20 {
            owed(c, "lane: next");
        }
    });
    assert_eq!(got.unwrap(), ["lane: next"]);
    // a second hand-in whose start failed too, after an idle runner's lines: said itself, the first not again
    line(c, "start", &json!({"pid": 9, "why": "make lane-start"}));
    line(c, "stop", &json!({"pid": 9, "why": "idle"}));
    line(
        c,
        "owed",
        &json!({"why": DEAD, "unserved": ["a1b2c3d4e5f6"], "line": "x"}),
    );
    assert_eq!(run(c, false, &nothing).0.unwrap(), ["x"]);
    let two = hand_in("T14", "f6e5d4c3b2a1", "2026-11-28T05:00:00Z");
    ins.borrow_mut().push(two);
    let (got, _) = run_on(c, false, Some(&waiting), &|n| assert!(n < 50));
    assert_eq!(
        got.unwrap(),
        ["lane: the runner is not running and 1 hand-in(s) wait with no batch formed (461 T14 (f6e5d4c3b2); it stopped: idle) - make lane-start starts it"]
    );
    // a live runner serves them: quiet
    let (got, _) = run_on(c, true, Some(&waiting), &|n| {
        if n == 20 {
            owed(c, "lane: live");
        }
    });
    assert_eq!(got.unwrap(), ["lane: live"]);
}

#[test]
fn an_open_batch_or_a_make_lane_stop_over_the_hand_in_says_no_unserved_line() {
    let one = hand_in("T12", "a1b2c3d4e5f6", "2026-11-28T04:00:00Z");
    let later = hand_in("T14", "f6e5d4c3b2a1", "2026-11-28T06:00:00Z");
    let start = json!({"event": "start", "utc": "2026-11-28T03:00:00Z"});
    let stop =
        json!({"event": "stop", "why": "make lane-stop NOW=1", "utc": "2026-11-28T05:00:00Z"});
    // the coordinator stopped the runner over the first on purpose: only the one handed in after is said
    let got = unserved(
        &[start.clone(), stop.clone()],
        &[one.clone(), later.clone()],
    );
    assert_eq!(got, [later.clone()]);
    // a start after that stop: both again
    let restart = json!({"event": "start", "utc": "2026-11-28T07:00:00Z"});
    let both = unserved(&[start.clone(), stop, restart], &[one.clone(), later]);
    assert_eq!(both.len(), 2);
    assert!(super::unserved_line(&[start.clone()], &[one.clone()])
        .ends_with("(killed)) - make lane-start starts it"));
    // a batch open: its own death line says it
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["a1b2c3d4e5f6"]});
    assert!(unserved(&[start, batch], &[one]).is_empty());
}

fn git(repo: &Path, args: &[&str]) -> String {
    let out = l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// The command on a real repository: a done ref and its pool line, the clone's `hand-in-base` at `origin` (and at `staged`, 461
/// T130), no runner - the hand-in said; at `clone` none; a `HAND_IN_BASE=` in the environment refused; read as
/// `make lane` reads it: none once the lane landed it or `origin/main` holds it, none with no pool log.
#[test]
fn the_command_from_phase_2_s_base_says_a_real_hand_in_no_runner_serves() {
    let t = TempDir::new("lane-wake-unserved-cli");
    git(t.path(), &["init", "-q"]);
    git(
        t.path(),
        &["commit", "-q", "--allow-empty", "-m", "461 T12: one"],
    );
    let sha = git(t.path(), &["rev-parse", "HEAD"]);
    let common = t.path().join(".git");
    assert!(waiting_on(&common).is_empty());
    git(t.path(), &["update-ref", "refs/l7r/done/461-T12", &sha]);
    let done = json!({"event": "done", "handed_in": true, "detail": "461 T12", "commit": sha, "utc": "2026-11-28T04:00:00Z"});
    std::fs::write(common.join("builder-pool.log"), format!("{done}\n")).unwrap();
    assert_eq!(waiting_on(&common).len(), 1);
    let env = |k: &str| (k != "HAND_IN_BASE").then(|| "0".to_owned());
    let knob = |base: &str| {
        let record = json!({"hand-in-base": {"state": base}}).to_string();
        l7r_gate_core::ci::fixtures::put(t.path(), "dev/switches.json", &record);
    };
    // the variable that was the knob, given: refused, naming the command that sets it
    let given = wait_cli(&common, &|_| Some("clone".to_owned()));
    assert_eq!((given.code, given.stdout.as_str()), (2, ""));
    assert!(given
        .stderr
        .starts_with("lane: HAND_IN_BASE=clone is no longer read from the environment (461 T130)"));
    knob("clone");
    // phase 1's base, named: no death line, the wait ended by the next line a thread writes
    let writer = {
        let c = common.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            log::append(
                &c,
                "2026-11-28T04:30:00Z",
                "owed",
                &json!({"line": "lane: phase 1"}),
            )
            .unwrap();
        })
    };
    let quiet = wait_cli(&common, &|k| {
        (k != "HAND_IN_BASE").then(|| "0.01".to_owned())
    });
    writer.join().unwrap();
    assert_eq!(quiet.stdout, "lane: phase 1\n");
    assert!(!log::read(&common).iter().any(|l| l["why"] == DEAD));
    // the death owed at once (grace 0); a wait that says none is ended by a line two seconds on, a red rather than a hang
    let late = {
        let c = common.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(2));
            log::append(
                &c,
                "2026-11-28T04:40:00Z",
                "owed",
                &json!({"line": "lane: late"}),
            )
            .unwrap();
        })
    };
    knob("staged");
    let got = wait_cli(&common, &env);
    late.join().unwrap();
    assert_eq!(got.code, 0);
    assert!(got.stdout.contains(&format!("461 T12 ({})", &sha[..10])));
    // origin/main holds it: landed, nothing waits
    git(t.path(), &["update-ref", "refs/remotes/origin/main", &sha]);
    assert!(waiting_on(&common).is_empty());
    git(t.path(), &["update-ref", "-d", "refs/remotes/origin/main"]);
    // the lane landed it: nothing waits, and origin/main is not asked
    let landed = json!({"batch": "461-1", "landed": [sha]});
    log::append(&common, "2026-11-28T05:00:00Z", "landed", &landed).unwrap();
    assert!(waiting_on(&common).is_empty());
}

/// 461 T63: a later hand-in of the task supersedes an earlier one though it has left the lane - its done ref is deleted only when it
/// is carried or landed, or overwritten by a later hand-in still - so the earlier one, kept on the lane by a stopped batch's line,
/// waits for nothing: the Stop rule's reading (`l7r_shared::lane_wake`), which this crate's did not share.
#[test]
fn a_later_hand_in_off_the_lane_still_supersedes_an_earlier_one_on_it() {
    let t = TempDir::new("lane-wake-superseded-off-lane");
    git(t.path(), &["init", "-q"]);
    for s in ["461 T12: one", "461 T12: two"] {
        git(t.path(), &["commit", "-q", "--allow-empty", "-m", s]);
    }
    let (one, two) = (
        git(t.path(), &["rev-parse", "HEAD~1"]),
        git(t.path(), &["rev-parse", "HEAD"]),
    );
    let common = t.path().join(".git");
    let done = |sha: &str, at: &str| json!({"event": "done", "handed_in": true, "detail": "461 T12", "commit": sha, "utc": at});
    let pool = format!("{}\n{}\n", done(&one, "u1"), done(&two, "u2"));
    std::fs::write(common.join("builder-pool.log"), pool).unwrap();
    log::append(
        &common,
        "u3",
        "batch",
        &json!({"batch": "461-1", "changes": [one]}),
    )
    .unwrap();
    log::append(
        &common,
        "u4",
        "stop",
        &json!({"batch": "461-1", "why": "arbiter"}),
    )
    .unwrap();
    // the later one's ref stands: it waits, the earlier superseded
    git(t.path(), &["update-ref", "refs/l7r/done/461-T12", &two]);
    let waits: Vec<String> = waiting_on(&common).into_iter().map(|h| h.commit).collect();
    assert_eq!(waits, [two]);
    // carried by hand, its ref gone: off the lane, and the earlier one still superseded by it
    git(t.path(), &["update-ref", "-d", "refs/l7r/done/461-T12"]);
    assert!(waiting_on(&common).is_empty());
}

/// A wait with a live runner on a clock that starts at `start` (epoch seconds) and each sleep moves on, `at_sleep` run at each sleep.
fn run_live_at(common: &Path, start: f64, at_sleep: &dyn Fn(usize)) -> Result<Vec<String>, String> {
    let clock = Cell::new(start);
    let sleeps = Cell::new(0);
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        tick(sleeps.get());
        at_sleep(sleeps.get());
    };
    let alive = || true;
    let w = Wait {
        common,
        poll_s: 5.0,
        grace_s: 30.0,
        stall_s: STALL_S,
        fixup_stall_s: FIXUP_STALL_S,
        hold_s: HOLD_S,
        heartbeat_s: HEARTBEAT_S,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: None,
        pool_idle: None,
        offer: None,
    };
    wait(&w)
}

/// 461 T107: batch 461-4's gate hung 4 h 51 min with the runner alive and no line written, and `make lane-wait` woke no one. A live
/// runner's open batch with no line past the stall bound (`STALL_S`, 45 minutes) is said once - the batch, its state and its attempt
/// file - and a re-armed wait is quiet over it until the batch writes again; a batch inside the bound is quiet.
#[test]
fn a_batch_gating_past_the_stall_bound_with_no_line_is_said_once() {
    let t = TempDir::new("lane-wake-stall");
    let c = t.path();
    line(c, "start", &json!({"pid": 7, "why": "make lane-start"}));
    line(
        c,
        "batch",
        &json!({"batch": "461-4", "changes": ["bf68e5b8d8"]}),
    );
    line(
        c,
        "carry",
        &json!({"batch": "461-4", "code": 0, "conflict": []}),
    );
    let attempts = c.join(log::DIR).join("attempts");
    std::fs::create_dir_all(&attempts).unwrap();
    std::fs::write(attempts.join("461-4-1.log"), "gate\n").unwrap();
    let at = l7r_shared::iso::parse("2026-11-28T03:00:00Z").unwrap();
    let sentinel = |n: usize| {
        if n == 3 {
            owed(c, "lane: sentinel");
        }
    };
    // inside the bound (40 minutes of silence): quiet
    assert_eq!(
        run_live_at(c, at + 2400.0, &sentinel).unwrap(),
        ["lane: sentinel"]
    );
    // past it (50 minutes): said, naming the batch, its state and its attempt file
    let got = run_live_at(c, at + 3000.0, &sentinel).unwrap();
    let file = attempts.join("461-4-1.log").display().to_string();
    let said = format!(
        "lane: batch 461-4 has written no line for 50 minutes (gating 1) with the runner alive - its attempt file: {file}"
    );
    assert_eq!(got.len(), 1);
    assert!(got[0].starts_with(&said), "{}", got[0]);
    // once: the re-armed wait is quiet over the same silence
    assert_eq!(
        run_live_at(c, at + 3600.0, &sentinel).unwrap(),
        ["lane: sentinel"]
    );
}

/// 461 T107 (its repair): a batch a stopped runner left open (461 T109: a refusal before the ticks after a green gate) lies silent
/// past the bound, and the next runner resumes it, writing no line of the batch until its carries end. The resume is no stall: the
/// silence counts from the runner's `start` line, a stall said before that start does not count as this one's, and a resume silent
/// past the bound is said.
#[test]
fn a_resumed_batch_counts_its_silence_from_the_runners_start() {
    let said = |utc: &str| json!({"utc": utc, "event": "owed", "batch": "461-6", "why": "stalled"});
    let mut lane = vec![
        json!({"utc": "2026-11-28T00:00:00Z", "event": "batch", "batch": "461-6", "changes": ["7072da6aee"]}),
        json!({"utc": "2026-11-28T03:00:00Z", "event": "start", "pid": 9, "why": "resume 461-6"}),
    ];
    let at = l7r_shared::iso::parse("2026-11-28T03:00:00Z").unwrap();
    // the batch's own line is three hours old, the runner started a minute ago: no stall
    assert_eq!(super::stalled(&lane, at + 60.0, STALL_S), None);
    // the resume silent past the bound is one, the stall said before its start not this one's
    lane.insert(1, said("2026-11-28T01:00:00Z"));
    let (b, quiet) = super::stalled(&lane, at + 3000.0, STALL_S).unwrap();
    assert_eq!((b.id.as_str(), quiet), ("461-6", 3000.0));
    // said since the start: quiet again
    lane.push(said("2026-11-28T03:50:00Z"));
    assert_eq!(super::stalled(&lane, at + 3600.0, STALL_S), None);
}

/// 461 T120: a batch awaiting its fix-up builder's commit is WAITING. Its runner ended idle on purpose, so no death line; it writes
/// no line while the builder works, so the stall bound never fires on it; past its own longer bound (`FIXUP_STALL_S`) it is said
/// once, the runner alive or not; and a batch whose fix-up was taken is an ordinary batch again.
#[test]
fn a_batch_awaiting_its_fix_up_is_neither_dead_nor_stalled_and_is_said_once_past_its_own_bound() {
    let ev = |utc: &str, event: &str, more: Value| {
        let mut l = json!({"utc": utc, "event": event, "batch": "lane-3"});
        for (k, v) in more.as_object().unwrap() {
            l[k] = v.clone();
        }
        l
    };
    let asked = "2026-11-28T03:00:00Z";
    let mut lane = vec![
        ev(
            "2026-11-28T02:00:00Z",
            "batch",
            json!({"changes": ["7072da6aee"]}),
        ),
        ev("2026-11-28T02:50:00Z", "run", json!({"n": 1, "code": 2})),
    ];
    let at = l7r_shared::iso::parse(asked).unwrap();
    // no fix-up asked: nothing awaited
    assert_eq!(super::awaiting(&lane, at + 1e6, FIXUP_STALL_S), None);
    lane.push(ev(asked, "fixup", json!({"n": 1, "repair": "r3"})));
    lane.push(ev(
        asked,
        "owed",
        json!({"line": "lane: one fix-up builder is owed"}),
    ));
    assert_eq!(dead(&lane), None);
    // nor a line for a hand-in waiting behind it: the batch is open
    let behind = hand_in("T14", "f6e5d4c3b2a1", "2026-11-28T03:30:00Z");
    assert!(unserved(&lane, &[behind]).is_empty());
    assert_eq!(super::stalled(&lane, at + 1e6, STALL_S), None);
    assert_eq!(super::awaiting(&lane, at + 60.0, FIXUP_STALL_S), None);
    let (b, waited, repair) = super::awaiting(&lane, at + 12000.0, FIXUP_STALL_S).unwrap();
    assert_eq!(
        (b.id.as_str(), waited, repair.as_str()),
        ("lane-3", 12000.0, "r3")
    );
    assert_eq!(
        super::awaiting_line(Path::new("/nonexistent"), &b, waited, &repair),
        "lane: batch lane-3 has awaited its fix-up builder's commit for 200 minutes (repair r3, kind fixup): none on refs/l7r/batch/lane-3 yet - is its builder briefed and alive? Nothing joins the batch, and no later hand-in lands, until that commit arrives"
    );
    // said once
    let mut told = lane.clone();
    told.push(ev(
        "2026-11-28T06:20:00Z",
        "owed",
        json!({"why": "stalled"}),
    ));
    assert_eq!(super::awaiting(&told, at + 20000.0, FIXUP_STALL_S), None);
    // a `fixup` line with no time is quiet
    let mut timeless = lane.clone();
    timeless[2]["utc"] = json!("when");
    assert_eq!(
        super::awaiting(&timeless, at + 20000.0, FIXUP_STALL_S),
        None
    );
    // the fix-up taken: its attempt's `carry` line makes the batch an ordinary one, stalled like any other
    lane.push(ev("2026-11-28T04:00:00Z", "carry", json!({"code": 0})));
    assert_eq!(super::awaiting(&lane, at + 20000.0, FIXUP_STALL_S), None);
    assert!(super::stalled(&lane, at + 20000.0, STALL_S).is_some());
    assert!(dead(&lane).is_some());
}

/// 461 T120, the wait itself: over a batch awaiting its fix-up a dead runner is quiet, and past the fix-up's bound the wait writes
/// its one line, a live runner or none.
#[test]
fn the_wait_is_quiet_over_a_batch_awaiting_its_fix_up_and_says_it_once_past_the_bound() {
    let t = TempDir::new("lane-wake-fixup");
    let c = t.path();
    line(
        c,
        "batch",
        &json!({"batch": "lane-3", "changes": ["7072da6aee"]}),
    );
    line(
        c,
        "fixup",
        &json!({"batch": "lane-3", "n": 1, "repair": "r3"}),
    );
    let sentinel = |n: usize| {
        if n == 8 {
            owed(c, "lane: sentinel");
        }
    };
    // no runner, past the dead runner's grace: nothing but the sentinel
    let (got, sleeps) = run(c, false, &sentinel);
    assert_eq!(
        (got.unwrap(), sleeps),
        (vec!["lane: sentinel".to_owned()], 8)
    );
    let at = l7r_shared::iso::parse("2026-11-28T03:00:00Z").unwrap();
    let got = run_live_at(c, at + FIXUP_STALL_S, &sentinel).unwrap();
    assert_eq!(got.len(), 1);
    assert!(got[0].starts_with(
        "lane: batch lane-3 has awaited its fix-up builder's commit for 180 minutes (repair r3"
    ));
    assert_eq!(
        run_live_at(c, at + FIXUP_STALL_S + 60.0, &sentinel).unwrap(),
        ["lane: sentinel"]
    );
}

/// 461 T152: a held lane is a stated state. With `make lane-hold` standing, no runner is the hold's doing: neither the hand-ins
/// queued under it nor a batch left open are said as a death, however far past the grace; once it is released the grace runs from
/// the release, and what is still unserved is said.
#[test]
fn under_a_hold_no_runner_is_no_fault_and_the_grace_runs_from_the_release() {
    let t = TempDir::new("lane-wake-held");
    let c = t.path();
    let one = hand_in("T12", "a1b2c3d4e5f6", "2026-11-28T04:00:00Z");
    let waiting = || vec![one.clone()];
    let hold = l7r_shared::lane_hold::Hold {
        utc: "2026-11-28T03:30:00Z".to_owned(),
        reason: "a landing by hand".to_owned(),
        who: "the coordinator".to_owned(),
    };
    l7r_shared::lane_hold::write(c, &hold).unwrap();
    // hand-ins wait and no runner serves them, far past the grace: quiet, ended only by a line
    let (got, _) = run_on(c, false, Some(&waiting), &|n| {
        if n == 20 {
            owed(c, "lane: held on");
        }
    });
    assert_eq!(got.unwrap(), ["lane: held on"]);
    // a batch left open under the hold: quiet too
    line(
        c,
        "batch",
        &json!({"batch": "461-1", "changes": ["a1b2c3d4e5f6"]}),
    );
    let (got, _) = run_on(c, false, Some(&waiting), &|n| {
        if n == 20 {
            line(c, "owed", &json!({"line": "lane: still held"}));
        }
    });
    assert_eq!(got.unwrap(), ["lane: still held"]);
    assert!(!log::read(c).iter().any(|l| l["why"] == DEAD));
    // released at the tenth sleep with no runner started: the death said one grace later, six polls on
    let (got, sleeps) = run_on(c, false, Some(&waiting), &|n| {
        if n == 10 {
            assert_eq!(l7r_shared::lane_hold::remove(c), Ok(true));
        }
    });
    assert!(got.unwrap()[0].starts_with("lane: the runner is not running and batch 461-1 is open"));
    assert_eq!(sleeps, 16);
    // the same with no batch formed: the hand-ins queued under the hold are said unserved one grace after its release
    let t = TempDir::new("lane-wake-held-queued");
    let c = t.path();
    l7r_shared::lane_hold::write(c, &hold).unwrap();
    let (got, sleeps) = run_on(c, false, Some(&waiting), &|n| {
        if n == 10 {
            assert_eq!(l7r_shared::lane_hold::remove(c), Ok(true));
        }
    });
    assert!(got.unwrap()[0]
        .starts_with("lane: the runner is not running and 1 hand-in(s) wait with no batch formed"));
    assert_eq!(sleeps, 16);
}

/// 461 T152 (its plan review): a hold forgotten after a landing by hand is not left to the coordinator's next turn. Once it is
/// `LANE_HOLD_STALE_S` old with a hand-in waiting or a batch open under it, the wait says it once a hold - its age, holder and
/// reason, what waits, `make lane-release`; a young hold, and a stale one nothing waits under, wake no one.
#[test]
fn a_hold_gone_stale_over_waiting_work_wakes_the_wait_once() {
    let t = TempDir::new("lane-wake-stale-hold");
    let c = t.path();
    let one = hand_in("T12", "a1b2c3d4e5f6", "2026-11-28T04:00:00Z");
    let ins = RefCell::new(Vec::new());
    let waiting = || ins.borrow().clone();
    let old = l7r_shared::lane_hold::Hold {
        utc: "1970-01-01T00:00:00Z".to_owned(),
        reason: "a landing by hand".to_owned(),
        who: "the coordinator".to_owned(),
    };
    l7r_shared::lane_hold::write(c, &old).unwrap();
    // stale from the tenth sleep, nothing waiting under it: quiet, ended only by a line
    let (got, _) = run_on(c, false, Some(&waiting), &|n| {
        if n == 20 {
            owed(c, "lane: idle under it");
        }
    });
    assert_eq!(got.unwrap(), ["lane: idle under it"]);
    // a hand-in waits: young for nine sleeps, said at the tenth, when the hold is 1050 s old
    ins.borrow_mut().push(one);
    let (got, sleeps) = run_on(c, false, Some(&waiting), &|n| assert!(n < 50));
    assert_eq!(
        got.unwrap(),
        ["lane: the lane is still HELD (17 min, by the coordinator: a landing by hand) and 1 hand-in(s) wait under it, which no runner serves until it is released - make lane-release lifts the hold and starts the runner"]
    );
    assert_eq!(sleeps, 10);
    let last = log::read(c).pop().unwrap();
    assert_eq!(
        (last["why"].as_str(), last["held_since"].as_str()),
        (Some(super::HOLD), Some("1970-01-01T00:00:00Z"))
    );
    // said once a hold: a re-armed wait blocks until another line, a batch left open under it too
    line(
        c,
        "batch",
        &json!({"batch": "461-1", "changes": ["a1b2c3d4e5f6"]}),
    );
    let (got, _) = run_on(c, false, Some(&waiting), &|n| {
        if n == 20 {
            owed(c, "lane: next");
        }
    });
    assert_eq!(got.unwrap(), ["lane: next"]);
    // another hold is another saying: phase 1 (no hand-ins asked), its time unread and so stale at once, the open batch under it
    std::fs::write(l7r_shared::lane_hold::path(c), "{").unwrap();
    let (got, sleeps) = run(c, false, &nothing);
    assert_eq!(
        got.unwrap(),
        ["lane: the lane is still HELD (since an unread time, by an unread holder: its file does not parse) and batch 461-1 is open under it, which no runner serves until it is released - make lane-release lifts the hold and starts the runner"]
    );
    assert_eq!(sleeps, 0);
    // both at once, as the function says them; a hold a second short of the bound says nothing
    let lane = log::read(c);
    let young = l7r_shared::lane_hold::Hold {
        utc: "1970-01-01T00:10:00Z".to_owned(),
        ..old
    };
    let both = super::held_stale(&lane, &young, 3000.0, 1800.0, &waiting()).unwrap();
    assert!(both.contains("(40 min, by the coordinator: a landing by hand) and batch 461-1 is open and 1 hand-in(s) wait under it"));
    assert_eq!(
        super::held_stale(&lane, &young, 2399.0, 1800.0, &waiting()),
        None
    );
}

// 464 T160: the heartbeat's wake, in its own file (this one is at the 1,000-line bar)
mod heartbeat;
mod settle;
// 468 T129: the wakes that owe nothing
mod info;
// 470 T114: the pool idle over a handout that would now succeed, and an owed item come due
mod pool;

/// RED FIRST (463 T156, step 9's unit B2i): a hand-in kept on its handout's task branch (D5), no done ref beside it, waits as one
/// under a done ref does, and waits no more once its branch is deleted.
#[test]
fn a_hand_in_kept_on_a_task_branch_waits() {
    let t = TempDir::new("lane-wake-task-branch");
    git(t.path(), &["init", "-q"]);
    git(
        t.path(),
        &["commit", "-q", "--allow-empty", "-m", "461 T12: one"],
    );
    let sha = git(t.path(), &["rev-parse", "HEAD"]);
    let common = t.path().join(".git");
    let done = json!({"event": "done", "handed_in": true, "detail": "461 T12", "commit": sha, "utc": "2026-11-28T04:00:00Z"});
    std::fs::write(common.join("builder-pool.log"), format!("{done}\n")).unwrap();
    assert!(waiting_on(&common).is_empty());
    git(t.path(), &["update-ref", "refs/heads/task/461-T12", &sha]);
    let waits: Vec<String> = waiting_on(&common).into_iter().map(|h| h.commit).collect();
    assert_eq!(waits, [sha]);
    git(t.path(), &["update-ref", "-d", "refs/heads/task/461-T12"]);
    assert!(waiting_on(&common).is_empty());
}
