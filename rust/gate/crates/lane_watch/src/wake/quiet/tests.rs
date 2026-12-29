// The quiet wait, at `run-dispatch` `runner` with a run list standing, on a scratch common directory and a clock of its own: only
// what the session owes, the list's landing and a stall with nothing alive end it.

use std::cell::Cell;
use std::path::Path;

use crate::real::described;
use karo_gate_task_tree::told;
use karo_lane::lane_wake::heartbeat::HEARTBEAT_S;
use karo_lane::tiers::{set, By, RUN_DISPATCH, VALIDATION};
use serde_json::{json, Value};

use super::super::tests::{tick, HOLD_S};
use super::super::{wait, Wait, FIXUP_STALL_S, SETTLE_S, STALL_S, STOPPED};
use super::{alive, builds, on, owes, searched, searches, unvalidated, wakes, Quiet};
use crate::log;

const RED: &str = "lane: batch lane-437 red again in what one pass fixes (rust/guard lint) - appended to its one fix-up (repair r483) while the runner's builder works on it";
const BEAT: &str = "lane: work has waited 60 minutes to reach develop (abc)";
const LANDED: &str =
    "lane: the run list set 2026-12-12T19:45:13Z is ticked whole on develop (3 tasks)";

// The lane at work at every sleep, and nothing done at a sleep: named, not closures, so a test that never sleeps or never asks
// leaves no line unreached.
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

// The lane at work, its search going on and validation stopped: every line the quiet wait may hold is held.
const QUIET: Quiet<'static> = Quiet {
    alive: &yes,
    searches: &yes,
    unvalidated: &yes,
};

fn owed(common: &Path, fields: &Value) {
    log::append(common, "2026-12-13T03:00:00Z", "owed", fields).unwrap();
}

// A quiet wait on `common`, its clock 5 s a sleep, the lane worked while `working` says so, `drained` as given; `at_sleep` run at
// each sleep. The lines it returned and the sleeps it took.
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
        heartbeat: None,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &runner,
        waiting: &Vec::new,
        offer: None,
        drained,
        briefs: &Vec::new,
        promotion: None,
        quiet: Some(Quiet {
            alive: &alive,
            ..QUIET
        }),
    };
    (wait(&w).unwrap(), sleeps.get())
}

// A red, a heartbeat and the correctness tier's red wake nothing while the lane works. The run list landing on `develop` ends the
// wait, the held lines printed ahead of it in the log's order.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_quiet_wait_holds_the_lane_s_reds_and_a_worked_stall_and_wakes_on_the_run_list_landed() {
    let t = told::dir("lane-wake-quiet");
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

// A stall line held while the lane works wakes at the first poll that finds nothing alive working it.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_held_stall_wakes_the_quiet_wait_once_nothing_alive_works_the_lane() {
    let t = told::dir("lane-wake-quiet-still");
    let c = t.path();
    owed(c, &json!({"why": "heartbeat", "line": BEAT}));
    let (lines, sleeps) = run(c, &|n| n < 4, None, &nothing);
    assert_eq!(lines, [BEAT]);
    assert_eq!(sleeps, 4);
}

// A line owed the session wakes at once, though the lane is at work: a tick the lane could not make is the session's to settle.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_tick_the_lane_could_not_make_wakes_the_quiet_wait_at_once() {
    let t = told::dir("lane-wake-quiet-tick");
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

// A line the runner wrote as it stopped with its batch open wakes at once, the lane alive or not.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn the_runner_s_stopped_line_wakes_the_quiet_wait_at_once() {
    let t = told::dir("lane-wake-quiet-stopped");
    let c = t.path();
    let said = "lane: batch lane-9 stopped: make land's first pass refused";
    owed(c, &json!({"batch": "lane-9", STOPPED: true, "line": said}));
    let (lines, sleeps) = run(c, &works, None, &nothing);
    assert_eq!(lines, [said]);
    assert_eq!(sleeps, 0);
}

// The lane drained wakes no quiet wait: the run list's landing says it.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn the_lane_drained_wakes_no_quiet_wait() {
    let t = told::dir("lane-wake-quiet-drained");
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

// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn each_why_is_read_as_the_quiet_wait_reads_it() {
    fn q(alive: &dyn Fn() -> bool) -> Quiet<'_> {
        Quiet { alive, ..QUIET }
    }
    // a batch silent past its bound wakes whether a runner lives or not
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
        assert!(wakes(&json!({"why": why}), &q(&yes)), "{why}");
    }
    assert!(wakes(&json!({}), &q(&yes)));
    assert!(!wakes(&json!({"why": "heartbeat"}), &q(&yes)));
    assert!(wakes(&json!({"why": "heartbeat"}), &q(&no)));
    // work a builder takes: held, whatever the lane does
    for l in [
        json!({"why": "check-red", "repair": "r479"}),
        json!({"batch": "lane-426", "repair": "r465"}),
        json!({"appended": ["rust/guard lint"]}),
    ] {
        assert!(!wakes(&l, &q(&no)), "{l}");
    }
    assert!(wakes(&json!({STOPPED: true, "repair": "r1"}), &q(&yes)));
    // the lane's liveness asked only where a stall is held
    let asked = Cell::new(0);
    let working = || {
        asked.set(asked.get() + 1);
        true
    };
    let working = q(&working);
    assert!(!owes(
        &[json!({"repair": "r1"}), json!({"appended": []})],
        &working
    ));
    assert_eq!(asked.get(), 0);
    assert!(!owes(
        &[json!({"why": "heartbeat"}), json!({"why": "heartbeat"})],
        &working
    ));
    assert_eq!(asked.get(), 1);
}

// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn the_wait_is_quiet_at_run_dispatch_runner_with_a_run_list_or_none() {
    let t = told::dir("lane-wake-quiet-on");
    let common = t.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    assert!(!on(&common));
    let by = By {
        why: "the trial of 477 T446",
        who: "test",
        utc: "2026-12-13T00:00:00Z",
    };
    set(t.path(), RUN_DISPATCH, "runner", by).unwrap();
    // no list: the runner works the ranking
    assert!(on(&common));
    let names = vec![("477 T446".to_owned(), None)];
    karo_lane::pool_hold::run::set(
        &common,
        &names,
        ("the GM's run", "2026-12-13T00:00:00Z"),
        (false, 2, 10),
    )
    .unwrap();
    assert!(on(&common));
    // a list alone makes no wait quiet
    set(t.path(), RUN_DISPATCH, "session", by).unwrap();
    assert!(!on(&common));
    set(t.path(), RUN_DISPATCH, "runner", by).unwrap();
    // `make lane-wait` itself quiet: a held stall asks the lane's real liveness (`/proc`), and with nothing alive it wakes
    owed(&common, &json!({"why": "heartbeat", "line": BEAT}));
    let _host = described::host(nothing);
    let got = super::super::wait_cli(&common, &|_| None);
    assert_eq!((got.code, got.stdout.lines().last()), (0, Some(BEAT)));
}

// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn the_lane_is_alive_while_a_run_list_builder_is_in_flight() {
    let t = told::dir("lane-wake-quiet-alive");
    let common = t.path().join(".git");
    let proc = t.path().join("proc");
    std::fs::create_dir_all(&common).unwrap();
    assert!(!alive(&common, &|| builds(&common, &proc)));
    let pid = proc.join("4242");
    std::fs::create_dir_all(&pid).unwrap();
    std::fs::write(pid.join("stat"), "4242 (claude) S 1").unwrap();
    std::fs::write(pid.join("environ"), "KARO_LANE_AGENT=run-477-T446\0").unwrap();
    let mv = json!({"move": "run-dispatch", "task": "477 T446", "pid": 4242, "agent_log": "/a/1.log", "marker": "run-477-T446"});
    log::append(&common, "2026-12-13T00:00:00Z", crate::moves::MOVE, &mv).unwrap();
    assert!(alive(&common, &|| builds(&common, &proc)));
}

// A repair's builder that the runner started, for a batch's fix-up or for the correctness tier's repair, is the lane at work
// while its process lives (its pid and marker under `proc`), so a stall line is held; once it is gone, not.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_repair_builder_the_runner_started_is_the_lane_at_work_while_it_lives() {
    let t = told::dir("lane-wake-quiet-repair");
    let common = t.path().join(".git");
    let proc = t.path().join("proc");
    std::fs::create_dir_all(&common).unwrap();
    let live = |pid: u32, marker: &str| {
        let d = proc.join(pid.to_string());
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("stat"), format!("{pid} (claude) S 1")).unwrap();
        std::fs::write(d.join("environ"), format!("KARO_LANE_AGENT={marker}\0")).unwrap();
    };
    let at = |event: &str, fields: Value| {
        log::append(&common, "2026-12-13T10:00:00Z", event, &fields).unwrap();
    };
    // a batch awaiting its fix-up, its builder started
    at("batch", json!({"batch": "lane-9", "changes": ["a"]}));
    at(
        "fixup",
        json!({"batch": "lane-9", "n": 1, "repair": "r7", "base": "b", "ref": "refs/karo/batch/lane-9"}),
    );
    at(
        "owed",
        json!({"batch": "lane-9", "repair": "r7", "line": "brief it", "moved": true, "pid": 4242, "agent_log": "/a/9.log", "builder": "/pool/b1"}),
    );
    assert!(!alive(&common, &|| builds(&common, &proc)));
    live(4242, "lane-9");
    assert!(alive(&common, &|| builds(&common, &proc)));
    std::fs::remove_dir_all(proc.join("4242")).unwrap();
    // the correctness tier's repair builder, by its own marker
    at(
        "owed",
        json!({"tier": "check", "id": "check-9", "repair": "r8", "line": "red", "moved": true, "pid": 4343, "agent": "check-9-r8", "builder": "/pool/b2"}),
    );
    assert!(!alive(&common, &|| builds(&common, &proc)));
    live(4343, "check-9-r8");
    assert!(alive(&common, &|| builds(&common, &proc)));
}

// The line said as the search for a red's cause starts, `id` its snapshot's.
fn unnamed(id: &str) -> Value {
    json!({"event": "owed", "tier": "check", "id": id, "why": "check-red", "unnamed": true, "line": "searching"})
}

// Catches a red said while the runner still searches for its cause, and one left unsaid once no runner is left to search.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_red_being_searched_wakes_only_with_no_runner_left_to_search() {
    let l = unnamed("check-1");
    assert!(!wakes(&l, &QUIET));
    let gone = Quiet {
        searches: &no,
        ..QUIET
    };
    assert!(wakes(&l, &gone));
    // the runner's own error is said whatever the line
    let mut stopped = l;
    stopped[STOPPED] = json!(true);
    assert!(wakes(&stopped, &QUIET));
}

// Catches a wake for a search already over, whose end has a line of its own.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_search_is_over_at_its_end_and_not_at_its_steps_or_another_s() {
    let l = unnamed("check-1");
    let line = |event: &str, id: &str| json!({"event": event, "tier": "check", "id": id});
    for event in ["snapshot", "moved", "kept", "stop", "owed"] {
        assert!(searched(&l, &[line(event, "check-1")]), "{event}");
    }
    let mains = json!({"event": "stop"});
    let going = [
        line("run", "check-1"),
        line("owed", "check-0"),
        mains.clone(),
    ];
    assert!(!searched(&l, &going));
    assert!(!searched(&mains, &[line("stop", "check-1")]));
}

// The same through the wait: with no runner alive the line of a search going on ends it at once, and one whose search ended is
// passed over, so that the next line is what wakes.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_dead_runner_s_search_ends_the_wait_and_an_ended_one_does_not() {
    let t = told::dir("lane-wake-quiet-search");
    let common = t.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    owed(&common, &unnamed("check-1"));
    let unread = super::super::unread_owed(&common);
    assert_eq!(unread.len(), 1);
    assert!(!searches(&common));
    let mended = json!({"tier": "check", "id": "check-1", "info": true, "line": "mended"});
    owed(&common, &mended);
    assert!(super::super::unread_owed(&common).is_empty());
}

// Catches a claims check asked of the session while validation is stopped and nothing waits for it, and one left unsaid once it is on.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn owed_claims_wake_only_while_validation_is_on() {
    let l = json!({"handed_in": "abc", "claims": ["a.rs::b#c"], "line": "owing a claims check"});
    assert!(!wakes(&l, &QUIET));
    let on = Quiet {
        unvalidated: &no,
        ..QUIET
    };
    assert!(wakes(&l, &on));
    let t = told::dir("lane-wake-quiet-claims");
    t.real_locks();
    let common = t.path().join("repo/.git");
    std::fs::create_dir_all(&common).unwrap();
    assert!(!unvalidated(&common));
    // by the switch
    let turn = |to: &str| {
        let by = By {
            why: "main can wait",
            who: "test",
            utc: "2026-12-25T00:00:00Z",
        };
        set(&t.path().join("repo"), VALIDATION, to, by).unwrap();
    };
    turn("off");
    assert!(unvalidated(&common));
    turn("on");
    assert!(!unvalidated(&common));
    // by a hold of the lane, while no runner is left finishing its batch
    let hold = karo_lane::lane_hold::path(&common);
    std::fs::create_dir_all(hold.parent().unwrap()).unwrap();
    let held = json!({"utc": "2026-12-22T19:24:04Z", "reason": "the GM", "who": "t"});
    std::fs::write(&hold, held.to_string()).unwrap();
    assert!(unvalidated(&common));
    let runner = karo_os::tool::flock_within(&crate::locks::lock_path(&common), 5.0);
    assert!(!unvalidated(&common));
    karo_os::tool::flock_released(&runner.unwrap().unwrap());
}
