// The wake-up on a scratch common directory and a clock of its own: the owed lines past the mark printed once and the mark moved,
// the wait blocking until one comes; a dead runner over an open batch said once a death and only after the grace; the quiet
// cases, a live runner and no open batch; the command's knobs and its exits.

use std::cell::{Cell, RefCell};
use std::path::Path;

use crate::real::described;
use l7r_gate_task_tree::told;
use l7r_lane::lane_wake::heartbeat::HEARTBEAT_S;
use serde_json::{json, Value};

use super::{dead, unserved, wait, wait_cli, Wait, DEAD, FIXUP_STALL_S, SETTLE_S, STALL_S};
use crate::log::{self, HandIn};
use crate::waiting::waiting_on;

// The age at which a hold is stale on these tests' clock, which starts at 1000 s. A hold placed at the epoch is stale from the
// tenth sleep on (1050 s); one placed in 2026 is ahead of the clock, so it reads as zero seconds old and is never stale.
pub(super) const HOLD_S: f64 = 1050.0;

// The most sleeps a wait of these tests may take on its fake clock: just past the 720 polls of 5 s that a heartbeat's second hour takes,
// the longest wait here.
const SLEEPS: usize = 750;

std::thread_local! {
    // the ceiling in force, less than [`SLEEPS`] where a test's wait is to reach it ([`Ceiling`])
    static CEILING: Cell<usize> = const { Cell::new(SLEEPS) };
}

// A lower ceiling of sleeps on this thread until it is dropped, by the test's own panic too.
struct Ceiling;

impl Ceiling {
    fn at(n: usize) -> Self {
        CEILING.set(n);
        Self
    }
}

impl Drop for Ceiling {
    fn drop(&mut self) {
        CEILING.set(SLEEPS);
    }
}

// Each fake sleep's first step, its count given, which fails a wait still asleep past the ceiling. A fake sleep returns at once,
// so a wait whose line never comes would otherwise spin with no end. It counts the wait's own polls and not the time, so that the
// same fault fails at the same sleep on any machine under any load.
pub(super) fn tick(n: usize) {
    assert!(n <= CEILING.get(), "{n} sleeps and no line came");
}

fn line(common: &Path, event: &str, fields: &Value) {
    log::append(common, "2026-11-28T03:00:00Z", event, fields).unwrap();
}

fn owed(common: &Path, text: &str) {
    line(common, "owed", &json!({"batch": "461-1", "line": text}));
}

// A wait on `common` with the runner `alive` as given, over a clock that each sleep moves on; `at_sleep` is run at each sleep
// with its count. The lines it returned and the sleeps it took.
fn run(
    common: &Path,
    alive: bool,
    at_sleep: &dyn Fn(usize),
) -> (Result<Vec<String>, String>, usize) {
    run_on(common, alive, None, at_sleep)
}

// [`run`] with the hand-ins waiting given, as where a hand-in starts the runner.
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
        heartbeat: None,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting,
        offer: None,
        drained: None,
        briefs: &Vec::new,
        promotion: None,
        quiet: None,
    };
    (wait(&w), sleeps.get())
}

// A sleep that does nothing more. It is a named function because some tests never sleep, and a closure in one of those would be a
// line that no test runs.
fn nothing(_: usize) {}

// A wait whose line never comes, because the code under it is wrong, ends red at the fake clock's ceiling instead of spinning.
#[test]
#[should_panic(expected = "21 sleeps and no line came")]
fn a_wait_whose_line_never_comes_ends_red_at_the_fake_clock_s_ceiling() {
    let t = told::dir("lane-wake-never");
    let _ceiling = Ceiling::at(20);
    let _ = run(t.path(), false, &nothing);
}

// The live runner's wait, which reads the log each tick, ends the same way.
#[test]
#[should_panic(expected = "21 sleeps and no line came")]
fn a_live_wait_whose_line_never_comes_ends_red_too() {
    let t = told::dir("lane-wake-never-live");
    let _ceiling = Ceiling::at(20);
    let _ = run_live_at(t.path(), 0.0, &nothing);
}

#[test]
fn owed_lines_past_the_mark_are_printed_once_and_the_wait_blocks_for_the_next() {
    let t = told::dir("lane-wake-once");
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
    let t = told::dir("lane-wake-dead");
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
    let last = log::read(c).to_vec().pop().unwrap();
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
    let t = told::dir("lane-wake-red");
    let c = t.path();
    line(c, "start", &json!({"pid": 7, "why": "make lane-start"}));
    line(
        c,
        "batch",
        &json!({"batch": "461-1", "changes": ["a1b2c3d4e5"]}),
    );
    // the runner's own line that it stopped with the batch open, then its stop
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
    assert!(!log::read(c).to_vec().iter().any(|l| l["why"] == DEAD));
}

// A runner that stops on an error while the wait runs wakes it, though its own `owed` line was shown first at a prompt, which
// moved the mark past it. An idle stop stays quiet.
#[test]
fn a_runner_stopping_on_an_error_during_the_wait_wakes_it_though_the_prompt_took_its_line() {
    let t = told::dir("lane-wake-stopped");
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
            let _ = l7r_lane::lane_wake::take_unread(c);
        }
    });
    let got = got.unwrap();
    assert_eq!(sleeps, 2);
    assert_eq!(got.len(), 1);
    let said = &got[0];
    let both = said.contains("the runner stopped (error: lane: batch 461-1: refused)");
    assert!(both && said.contains("make lane"), "{got:?}");
}

// A red attempt's ejection owes its line while the runner goes on to the next attempt, so it tells no death: a runner killed
// after it leaves the batch open, and that death is said once.
#[test]
fn an_ejection_s_line_tells_no_death_so_a_runner_killed_after_it_is_said() {
    let t = told::dir("lane-wake-ejected");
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
    // a wait that says nothing far past the grace (50 polls against its 6) fails here and does not hang on the fake clock. The
    // check is one line, so that no line goes unrun where the wait is right
    let (got, _) = run(c, false, &|n| assert!(n < 50));
    assert!(got.unwrap()[0].starts_with("lane: the runner is not running and batch 461-1 is open"));
    assert_eq!(
        log::read(c)
            .to_vec()
            .iter()
            .filter(|l| l["why"] == DEAD)
            .count(),
        1
    );
}

#[test]
fn a_live_runner_or_no_open_batch_is_quiet() {
    let t = told::dir("lane-wake-quiet");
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
    assert!(!log::read(c).to_vec().iter().any(|l| l["why"] == DEAD));
    assert!(dead(&log::read(c).to_vec()).is_none());
    // no log at all: no batch, no runner, nothing written
    assert!(dead(&[]).is_none());
}

#[test]
fn a_runner_seen_inside_the_grace_starts_it_again() {
    let t = told::dir("lane-wake-grace");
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
        heartbeat: None,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: None,
        offer: None,
        drained: None,
        briefs: &Vec::new,
        promotion: None,
        quiet: None,
    };
    assert!(wait(&w).unwrap()[0].contains("batch 461-1 is open"));
    assert!((clock.get() - 60.0).abs() < 1e-9);
}

#[test]
fn the_command_prints_the_lines_and_refuses_a_knob_that_is_no_number() {
    let t = told::dir("lane-wake-cli");
    let c = t.path();
    owed(c, "lane: one");
    owed(c, "lane: two");
    let got = wait_cli(c, &|_| None);
    assert_eq!(
        (got.stdout.as_str(), got.code),
        ("lane: one\nlane: two\n", 0)
    );
    // nothing past the mark: the command sleeps until a line comes
    let at = c.to_path_buf();
    let _host = described::host(move |n| {
        if n == 3 {
            owed(&at, "lane: three");
        }
    });
    let slept = wait_cli(c, &|_| None);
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
    let t = told::dir("lane-wake-ro");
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

// Where every hand-in starts the runner, a waiting hand-in that no runner serves (its start failed) is said once after the grace,
// and a later one whose start fails too is said itself. Where the coordinator lands hand-ins by hand, waiting ones are quiet.
#[test]
fn a_waiting_hand_in_no_runner_serves_is_said_once_from_phase_2_s_base() {
    let t = told::dir("lane-wake-unserved");
    let c = t.path();
    let one = hand_in("T12", "a1b2c3d4e5f6", "2026-11-28T04:00:00Z");
    let ins = RefCell::new(vec![one.clone()]);
    let waiting = || ins.borrow().clone();
    // hand-ins landed by hand (no hand-ins given): quiet far past the grace
    let (got, _) = run_on(c, false, None, &|n| {
        if n == 20 {
            owed(c, "lane: phase 1");
        }
    });
    assert_eq!(got.unwrap(), ["lane: phase 1"]);
    // a hand-in starts the runner, and the lane has no line at all: said after the grace, naming the hand-in
    let (got, sleeps) = run_on(c, false, Some(&waiting), &|n| assert!(n < 50));
    assert_eq!(
        got.unwrap(),
        ["lane: the runner is not running and 1 hand-in(s) wait with no batch formed (461 T12 (a1b2c3d4e5); no runner has started) - make lane-start starts it"]
    );
    assert_eq!(sleeps, 6);
    let last = log::read(c).to_vec().pop().unwrap();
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

pub(super) fn git(repo: &Path, args: &[&str]) -> String {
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

// The command on a real repository with a done ref, its pool line and no runner. With the clone's `hand-in-base` at `origin` or
// `staged` the hand-in is said, and at `clone` it is not. A `HAND_IN_BASE=` in the environment is refused. What waits is read as
// `make lane` reads it: nothing once the lane has landed it or `origin/main` holds it, and nothing with no pool log.
#[test]
fn the_command_from_phase_2_s_base_says_a_real_hand_in_no_runner_serves() {
    let t = told::dir("lane-wake-unserved-cli");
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
        l7r_gate_core::ci::fixtures::put(t.path(), "docs/settings/switches.json", &record);
    };
    // the environment variable of the same name, given: refused, naming the command that sets the base
    let given = wait_cli(&common, &|_| Some("clone".to_owned()));
    assert_eq!((given.code, given.stdout.as_str()), (2, ""));
    assert!(given
        .stderr
        .starts_with("lane: HAND_IN_BASE=clone is no longer read from the environment (461 T130)"));
    knob("clone");
    // the base at `clone`: no death line, the wait ended by the next line written
    let c = common.clone();
    let host = described::host(move |n| {
        if n == 3 {
            owed(&c, "lane: phase 1");
        }
    });
    let quiet = wait_cli(&common, &|k| {
        (k != "HAND_IN_BASE").then(|| "0.01".to_owned())
    });
    drop(host);
    assert_eq!(quiet.stdout, "lane: phase 1\n");
    assert!(!log::read(&common).to_vec().iter().any(|l| l["why"] == DEAD));
    // the death is owed at once (grace 0)
    let _host = described::host(nothing);
    knob("staged");
    let got = wait_cli(&common, &env);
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

// A later hand-in of a task supersedes an earlier one even after it has left the lane. Its done ref is deleted only when it is
// carried or landed, or overwritten by a later hand-in still, so an earlier one that a stopped batch's line keeps on the lane
// waits for nothing.
#[test]
fn a_later_hand_in_off_the_lane_still_supersedes_an_earlier_one_on_it() {
    let t = told::dir("lane-wake-superseded-off-lane");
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

// the stalls and the holds
mod live;
use live::run_live_at;

mod heartbeat;
mod settle;

mod info;
// the wakes from outside the lane's log
mod pool;

// A hand-in kept on its task branch, with no done ref beside it, waits as one under a done ref does, and waits no more once its
// branch is deleted.
#[test]
fn a_hand_in_kept_on_a_task_branch_waits() {
    let t = told::dir("lane-wake-task-branch");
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

// A supervisor's `gave-up` line wakes the wait once, with its words, and then no more.
#[test]
fn a_supervisor_s_gave_up_line_wakes_the_wait_once() {
    let t = told::dir("lane-wake-gave-up");
    let c = t.path();
    let said = "lane: the lane's runner (pid 7) died again - it was killed - after 3 restart(s) within 3600 s";
    line(
        c,
        "gave-up",
        &json!({"supervisor": "lane", "died": 7, "why": "it was killed", "line": said}),
    );
    let (got, sleeps) = run(c, true, &nothing);
    assert_eq!(got.unwrap(), [said]);
    assert_eq!(sleeps, 0);
    // said: the next wait blocks for the next owed line, the gave-up not said again
    let (got, sleeps) = run(c, true, &|n| {
        if n == 2 {
            owed(c, "lane: batch 461-2 landed");
        }
    });
    assert_eq!(got.unwrap(), ["lane: batch 461-2 landed"]);
    assert_eq!(sleeps, 2);
}

// Each part that `live` builds for the wait answers as the tree stands: the clock, the sleep, the runner's life, the hand-ins
// waiting, the drain and the quiet wait's work. It would catch one that the command's own tests never ask, since their first poll
// may already find its line.
#[test]
fn the_live_wait_s_seams_each_answer() {
    let t = told::dir("lane-wake-live-seams");
    git(t.path(), &["init", "-q", "-b", "main"]);
    let common = t.path().join(".git");
    let record = json!({"hand-in-base": {"state": "staged"}}).to_string();
    l7r_gate_core::ci::fixtures::put(t.path(), "docs/settings/switches.json", &record);
    let by = l7r_lane::tiers::By {
        why: "489 T73's test",
        who: "test",
        utc: "2026-12-20T12:00:00Z",
    };
    l7r_lane::tiers::set(t.path(), l7r_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    let names = l7r_lane::pool_hold::run::parse("489 T73").unwrap();
    l7r_lane::pool_hold::run::set(&common, &names, ("a set", "t"), (false, 2, 10)).unwrap();
    let reads = super::Reads {
        pick: &Vec::new,
        unheld: &Vec::new,
        waiting: &Vec::new,
        builds: &|| false,
        briefs: &Vec::new,
        heartbeat: None,
    };
    let asked = super::live(&common, &|_| None, &reads, &mut |w| {
        let began = std::time::Instant::now();
        (w.sleep)(0.01);
        let slept = began.elapsed() >= std::time::Duration::from_millis(10);
        let waiting = w.waiting.map(|f| f().len());
        let quiet = w.quiet.as_ref().map(|q| (q.alive)());
        let _ = w.drained.map(|f| f());
        ((w.now)() > 0.0, slept, (w.alive)(), waiting, quiet)
    });
    assert_eq!(asked.unwrap(), (true, true, false, Some(0), Some(false)));
}

// The resident anonymous memory of this process, in MB.
fn resident_mb() -> usize {
    let text = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = text.lines().find(|l| l.starts_with("RssAnon")).unwrap();
    line.split_whitespace()
        .nth(1)
        .unwrap()
        .parse::<usize>()
        .unwrap()
        / 1024
}

// What a poll freed is given back before the wait sleeps, or the watchdog would hold it from one poll to the next.
// It is measured in a process of its own: in this one the other tests' memory counts too, and grew by tens of MB meanwhile (check-3907).
#[test]
fn a_sleep_gives_back_what_the_poll_freed() {
    const ALONE: &str = "L7R_TEST_SLEEP_ALONE";
    if std::env::var_os(ALONE).is_none() {
        let name = "wake::tests::a_sleep_gives_back_what_the_poll_freed";
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([name, "--exact", "--nocapture"])
            .env(ALONE, "1")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success() && said.contains("1 passed"),
            "{said}{}",
            String::from_utf8_lossy(&out.stderr)
        );
        return;
    }
    let held: Vec<Vec<u8>> = (0..100_000).map(|_| vec![1; 1000]).collect();
    // a block above them, so that the freed run is no arena top, which a free gives back itself
    let pin = std::hint::black_box(vec![1_u8; 1000]);
    let before = resident_mb();
    drop(held);
    crate::real::sleep(0.0);
    let after = resident_mb();
    drop(pin);
    assert!(after + 50 < before, "{after} of {before}");
}

// The unread `owed` lines are those past the mark: a line before it is not read again, and an unended one not yet.
#[test]
fn the_owed_lines_are_read_from_the_mark_on() {
    let t = told::dir("lane-wake-from-mark");
    let d = l7r_text::names::lane_dir(t.path());
    assert!(super::unread_owed(t.path()).is_empty());
    std::fs::create_dir_all(&d).unwrap();
    let owed = |n: usize| format!("{}\n", json!({"event": "owed", "line": n}));
    let log = d.join(l7r_text::names::LANE_LOG);
    std::fs::write(
        &log,
        format!("{}{}{}", owed(1), owed(2), owed(3).trim_end()),
    )
    .unwrap();
    let said = || -> Vec<u64> {
        let owed = super::unread_owed(t.path());
        owed.iter().filter_map(|l| l["line"].as_u64()).collect()
    };
    assert_eq!(said(), [1, 2]);
    let mark = d.join(l7r_lane::lane_wake::MARK);
    std::fs::write(&mark, owed(1).len().to_string()).unwrap();
    assert_eq!(said(), [2]);
    // a mark past the log's end reads it from its start
    std::fs::write(&mark, "100000").unwrap();
    assert_eq!(said(), [1, 2]);
}
