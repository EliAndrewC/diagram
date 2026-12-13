//! RED FIRST (477 T446): at `run-dispatch=runner` with a run list standing, `make lane-wait` still ended on every waking `owed` line
//! (a batch red, a fix-up's appended reds, the 60-minute heartbeat while the runner worked) and on the lane drained. These run the
//! quiet wait on a scratch common directory and a clock of its own: only what the session owes, the list's landing and a stall
//! with nothing alive end it.

use std::cell::Cell;
use std::path::Path;

use l7r_shared::lane_wake::heartbeat::HEARTBEAT_S;
use l7r_shared::tempdir::TempDir;
use l7r_shared::tiers::{set, By, RUN_DISPATCH};
use serde_json::{json, Value};

use super::super::tests::{tick, HOLD_S};
use super::super::{wait, Wait, FIXUP_STALL_S, SETTLE_S, STALL_S, STOPPED};
use super::{alive, on, owes, wakes, Quiet};
use crate::log;

const RED: &str = "lane: batch lane-437 red again in what one pass fixes (rust/guard lint) - appended to its one fix-up (repair r483) while the runner's builder works on it";
const BEAT: &str = "lane: origin/main (abc) has not moved for 60 minutes while the lane has work";
const LANDED: &str =
    "lane: the run list set 2026-12-12T19:45:13Z is ticked whole on develop (3 tasks)";

/// The lane at work at every sleep, and nothing done at a sleep: named, not closures, so a test that never sleeps or never asks
/// leaves no line unreached.
fn works(_: usize) -> bool {
    true
}

fn nothing(_: usize) {}

fn yes() -> bool {
    true
}

fn no() -> bool {
    false
}

fn owed(common: &Path, fields: &Value) {
    log::append(common, "2026-12-13T03:00:00Z", "owed", fields).unwrap();
}

/// A quiet wait on `common`, its clock 5 s a sleep, the lane worked while `working` says so, `drained` as given; `at_sleep` run at
/// each sleep. The lines it returned and the sleeps it took.
fn run(
    common: &Path,
    working: &dyn Fn(usize) -> bool,
    drained: Option<&dyn Fn() -> Option<String>>,
    at_sleep: &dyn Fn(usize),
) -> (Vec<String>, usize) {
    let clock = Cell::new(1000.0);
    let sleeps = Cell::new(0);
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        tick(sleeps.get());
        at_sleep(sleeps.get());
    };
    let runner = || true;
    let alive = || working(sleeps.get());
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
        alive: &runner,
        waiting: None,
        pool_idle: None,
        offer: None,
        drained,
        promotion: None,
        quiet: Some(Quiet { alive: &alive }),
    };
    (wait(&w).unwrap(), sleeps.get())
}

/// The incident: a red, a heartbeat and the correctness tier's red while the lane works wake nothing; the run list landed on
/// develop ends the wait, the held lines printed ahead of it in the log's order.
#[test]
fn a_quiet_wait_holds_the_lane_s_reds_and_a_worked_stall_and_wakes_on_the_run_list_landed() {
    let t = TempDir::new("lane-wake-quiet");
    let c = t.path();
    owed(
        c,
        &json!({"batch": "lane-437", "repair": "r483", "appended": ["rust/guard lint"], "line": RED}),
    );
    owed(c, &json!({"why": "heartbeat", "line": BEAT}));
    owed(
        c,
        &json!({"why": "check-red", "tier": "check", "repair": "r479", "line": "lane: the correctness tier's snapshot is red"}),
    );
    let (lines, sleeps) = run(c, &works, None, &|n| {
        if n == 3 {
            owed(c, &json!({"why": "run", "on": "develop", "line": LANDED}));
        }
    });
    assert_eq!(
        lines,
        [
            RED,
            BEAT,
            "lane: the correctness tier's snapshot is red",
            LANDED
        ]
    );
    assert_eq!(sleeps, 3);
}

/// (d): a stall line held while the lane works wakes the poll at which nothing alive works it any more.
#[test]
fn a_held_stall_wakes_the_quiet_wait_once_nothing_alive_works_the_lane() {
    let t = TempDir::new("lane-wake-quiet-still");
    let c = t.path();
    owed(c, &json!({"why": "heartbeat", "line": BEAT}));
    let (lines, sleeps) = run(c, &|n| n < 4, None, &nothing);
    assert_eq!(lines, [BEAT]);
    assert_eq!(sleeps, 4);
}

/// (a): a line owed the session wakes at once, the lane at work: a tick the lane could not make (the review's check of the first
/// draft: 2026-12-13T04:30:21Z's `owed-tick` was the session's, and that draft held it).
#[test]
fn a_tick_the_lane_could_not_make_wakes_the_quiet_wait_at_once() {
    let t = TempDir::new("lane-wake-quiet-tick");
    let c = t.path();
    let said = "lane: 477 T402 is owed its tick, but the lane could not make it";
    owed(
        c,
        &json!({"why": "owed-tick", "task": "477 T402", "line": said}),
    );
    let (lines, sleeps) = run(c, &works, None, &nothing);
    assert_eq!(lines, [said]);
    assert_eq!(sleeps, 0);
}

/// (a): a line the runner wrote as it stopped with its batch open wakes at once, the lane alive or not.
#[test]
fn the_runner_s_stopped_line_wakes_the_quiet_wait_at_once() {
    let t = TempDir::new("lane-wake-quiet-stopped");
    let c = t.path();
    let said = "lane: batch lane-9 stopped: make land's first pass refused";
    owed(c, &json!({"batch": "lane-9", STOPPED: true, "line": said}));
    let (lines, sleeps) = run(c, &works, None, &nothing);
    assert_eq!(lines, [said]);
    assert_eq!(sleeps, 0);
}

/// The lane drained wakes no quiet wait: the run list's landing says it.
#[test]
fn the_lane_drained_wakes_no_quiet_wait() {
    let t = TempDir::new("lane-wake-quiet-drained");
    let c = t.path();
    let polls = Cell::new(0);
    let drained = || {
        polls.set(polls.get() + 1);
        (polls.get() > 2).then_some("tip".to_owned())
    };
    let (lines, sleeps) = run(c, &works, Some(&drained), &|n| {
        if n == 5 {
            owed(
                c,
                &json!({"why": "unheld", "line": "lane: 1 repair(s) owed with no builder holding them"}),
            );
        }
    });
    assert_eq!(
        lines,
        ["lane: 1 repair(s) owed with no builder holding them"]
    );
    assert_eq!(sleeps, 5);
}

#[test]
fn each_why_is_read_as_the_quiet_wait_reads_it() {
    // a batch silent past its bound wakes whether a runner lives or not (the plan review of T446)
    for why in [
        "run",
        "runner",
        "hold",
        "unheld",
        "arbiter",
        "stalled",
        "owed-tick",
        "promotion-tick",
        "fixup-unbuilt",
        "declines",
    ] {
        assert!(wakes(&json!({"why": why}), &yes), "{why}");
    }
    assert!(wakes(&json!({}), &yes));
    for why in ["heartbeat", "frozen"] {
        assert!(!wakes(&json!({"why": why}), &yes), "{why}");
        assert!(wakes(&json!({"why": why}), &no), "{why}");
    }
    // work a builder takes: held, whatever the lane does
    for l in [
        json!({"why": "check-red", "repair": "r479"}),
        json!({"batch": "lane-426", "repair": "r465"}),
        json!({"appended": ["rust/guard lint"]}),
    ] {
        assert!(!wakes(&l, &no), "{l}");
    }
    assert!(wakes(&json!({STOPPED: true, "repair": "r1"}), &yes));
    // the lane's liveness asked only where a stall is held
    let asked = Cell::new(0);
    let working = || {
        asked.set(asked.get() + 1);
        true
    };
    let q = Quiet { alive: &working };
    assert!(!owes(
        &[json!({"repair": "r1"}), json!({"appended": []})],
        &q
    ));
    assert_eq!(asked.get(), 0);
    assert!(!owes(
        &[json!({"why": "heartbeat"}), json!({"why": "frozen"})],
        &q
    ));
    assert_eq!(asked.get(), 1);
}

#[test]
fn the_wait_is_quiet_at_run_dispatch_runner_with_a_run_list_standing() {
    let t = TempDir::new("lane-wake-quiet-on");
    let common = t.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    assert!(!on(&common));
    let by = By {
        why: "the trial of 477 T446",
        who: "test",
        utc: "2026-12-13T00:00:00Z",
    };
    set(t.path(), RUN_DISPATCH, "runner", by).unwrap();
    assert!(!on(&common));
    let names = vec![("477 T446".to_owned(), None)];
    l7r_shared::pool_hold::run::set(
        &common,
        &names,
        ("the GM's run", "2026-12-13T00:00:00Z"),
        (false, 2, 10),
    )
    .unwrap();
    assert!(on(&common));
    // `make lane-wait` itself quiet: a held stall asks the lane's real liveness (`/proc`), and with nothing alive it wakes
    owed(&common, &json!({"why": "heartbeat", "line": BEAT}));
    let got = super::super::wait_cli(&common, &|k| {
        (k == "LANE_WAIT_POLL_S").then(|| "0.01".to_owned())
    });
    assert_eq!((got.code, got.stdout.lines().last()), (0, Some(BEAT)));
}

#[test]
fn the_lane_is_alive_while_a_run_list_builder_is_in_flight() {
    let t = TempDir::new("lane-wake-quiet-alive");
    let common = t.path().join(".git");
    let proc = t.path().join("proc");
    std::fs::create_dir_all(&common).unwrap();
    assert!(!alive(&common, &proc));
    let pid = proc.join("4242");
    std::fs::create_dir_all(&pid).unwrap();
    std::fs::write(pid.join("stat"), "4242 (claude) S 1").unwrap();
    std::fs::write(pid.join("environ"), "L7R_LANE_AGENT=run-477-T446\0").unwrap();
    let mv = json!({"move": "run-dispatch", "task": "477 T446", "pid": 4242, "agent_log": "/a/1.log", "marker": "run-477-T446"});
    log::append(&common, "2026-12-13T00:00:00Z", crate::moves::MOVE, &mv).unwrap();
    assert!(alive(&common, &proc));
}

/// RED FIRST (477 T486): a repair's builder the runner started - a batch's fix-up, the correctness tier's repair - is the lane at
/// work while its process lives (its pid and marker under `proc`), so a stall line is held; once it is gone, not.
#[test]
fn a_repair_builder_the_runner_started_is_the_lane_at_work_while_it_lives() {
    let t = TempDir::new("lane-wake-quiet-repair");
    let common = t.path().join(".git");
    let proc = t.path().join("proc");
    std::fs::create_dir_all(&common).unwrap();
    let live = |pid: u32, marker: &str| {
        let d = proc.join(pid.to_string());
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("stat"), format!("{pid} (claude) S 1")).unwrap();
        std::fs::write(d.join("environ"), format!("L7R_LANE_AGENT={marker}\0")).unwrap();
    };
    let at = |event: &str, fields: Value| {
        log::append(&common, "2026-12-13T10:00:00Z", event, &fields).unwrap();
    };
    // a batch awaiting its fix-up, its builder started
    at("batch", json!({"batch": "lane-9", "changes": ["a"]}));
    at(
        "fixup",
        json!({"batch": "lane-9", "n": 1, "repair": "r7", "base": "b", "ref": "refs/l7r/batch/lane-9"}),
    );
    at(
        "owed",
        json!({"batch": "lane-9", "repair": "r7", "line": "brief it", "moved": true, "pid": 4242, "agent_log": "/a/9.log", "builder": "/pool/b1"}),
    );
    assert!(!alive(&common, &proc));
    live(4242, "lane-9");
    assert!(alive(&common, &proc));
    std::fs::remove_dir_all(proc.join("4242")).unwrap();
    // the correctness tier's repair builder, by its own marker
    at(
        "owed",
        json!({"tier": "check", "id": "check-9", "repair": "r8", "line": "red", "moved": true, "pid": 4343, "agent": "check-9-r8", "builder": "/pool/b2"}),
    );
    assert!(!alive(&common, &proc));
    live(4343, "check-9-r8");
    assert!(alive(&common, &proc));
}
