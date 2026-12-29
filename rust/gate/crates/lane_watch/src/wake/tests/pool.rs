// The wakes from outside the lane's log, on a scratch common directory and the wait's own clock. Here it is an owed item come due
// while the lane writes only lines that owe nothing.

use std::cell::Cell;
use std::path::Path;

use karo_gate_task_tree::told;
use karo_lane::lane_wake::heartbeat::HEARTBEAT_S;
use karo_lane::owed_due;
use serde_json::json;

use super::super::step::Waiter;
use super::super::{wait, Wait, FIXUP_STALL_S, SETTLE_S, STALL_S};
use super::{line, tick, HOLD_S};

// The lane's landed lines (`info`) past the mark; the owed list's rows as given.
fn landed(common: &Path, owed: &[serde_json::Value]) {
    for b in ["lane-163", "lane-164", "lane-165"] {
        let said = format!("lane: batch {b} landed - 468 T1 (1 change(s), 1 run(s), 3.0 minutes)");
        line(
            common,
            "owed",
            &json!({"batch": b, "info": true, "line": said}),
        );
    }
    let rows: Vec<String> = owed.iter().map(ToString::to_string).collect();
    std::fs::write(common.join(owed_due::FILE), rows.join("\n") + "\n").unwrap();
}

// A wait on `common` whose clock starts at 1000 s and moves 5 s a sleep, the runner dead and the lane quiet. The lines it
// returned and the sleeps it took.
fn run(common: &Path) -> (Vec<String>, usize) {
    run_beside(common, &Vec::new)
}

// [`run`] beside the session's agents of these `briefs`.
fn run_beside(common: &Path, briefs: &dyn Fn() -> Vec<String>) -> (Vec<String>, usize) {
    let clock = Cell::new(1000.0);
    let sleeps = Cell::new(0);
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        tick(sleeps.get());
    };
    let lines = waiting(common, briefs, &clock, &sleep, &|w| wait(w).unwrap());
    (lines, sleeps.get())
}

// What `run` gives on that wait, its time read from `clock` and its sleeps made by `sleep`.
fn waiting<T>(
    common: &Path,
    briefs: &dyn Fn() -> Vec<String>,
    clock: &Cell<f64>,
    sleep: &dyn Fn(f64),
    run: &dyn Fn(&Wait) -> T,
) -> T {
    let now = || clock.get();
    let alive = || false;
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
        sleep,
        alive: &alive,
        waiting: &Vec::new,
        offer: None,
        drained: None,
        briefs,
        promotion: None,
        quiet: None,
    };
    run(&w)
}

// What each of the steps at `times` says, `before` run ahead of each, of one wait begun at 1000 s: the watchdog's use of it.
fn steps(common: &Path, times: &[f64], before: &dyn Fn(f64)) -> Vec<Vec<String>> {
    let clock = Cell::new(1000.0);
    waiting(common, &Vec::new, &clock, &|_| (), &|w| {
        let mut waiter = Waiter::start(w);
        let one = |t: &f64| {
            clock.set(*t);
            before(*t);
            waiter.step(w).unwrap().unwrap_or_default()
        };
        times.iter().map(one).collect()
    })
}

fn item(note: &str, when: &str) -> serde_json::Value {
    json!({"utc": "1970-01-01T00:00:00Z", "at": 0, "note": note, "when": when, "state": "open", "reminded": 0})
}

// An owed item coming due wakes the wait, with nothing else owed. An item already due when the wait started does not, since the
// session has seen it and the Stop rule names it hourly, nor does one dated later.
#[test]
fn an_owed_item_coming_due_wakes_the_wait_once() {
    let t = told::dir("lane-wake-owed-due");
    let c = t.path();
    // 1000 s is 00:16:40; the second item is due at 00:20, the 40th sleep (1200 s)
    let rows = [
        item("already due", "1970-01-01T00:10"),
        item("#158 the trial's check", "1970-01-01T00:20"),
        item("later", "1970-01-02T00:00"),
        item("an event", "when T12 lands"),
    ];
    landed(c, &rows);
    let (lines, sleeps) = run(c);
    assert_eq!(sleeps, 40, "{lines:?}");
    assert_eq!(
        lines.last().unwrap(),
        "owed: #2 #158 the trial's check (when: 1970-01-01T00:20) is due - make owed lists it, make owed-done ID=2 closes it"
    );
    assert_eq!(lines.len(), 1, "{lines:?}");
}

// Would catch an item laid on the desk at each step of a watch that goes on, as #585 was four times in 15 s on 2026-12-26: three helpers
// did one piece of work, and the session was woken with it as a fourth.
// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn an_item_is_said_once_by_a_wait_that_goes_on_and_again_where_its_words_or_its_time_change() {
    let t = told::dir("lane-wake-owed-again");
    let c = t.path();
    let first = item("judge it", "1970-01-01T00:20");
    let other = item("the next", "1970-01-01T00:21");
    landed(c, &[first, other.clone()]);
    let said = steps(
        c,
        &[
            1195.0, 1200.0, 1205.0, 1260.0, 1265.0, 1270.0, 1275.0, 1380.0, 1385.0,
        ],
        &|t| {
            if t == 1265.0 {
                landed(c, &[item("judge both", "1970-01-01T00:20"), other.clone()]);
            }
            if t == 1275.0 {
                landed(c, &[item("judge both", "1970-01-01T00:23"), other.clone()]);
            }
        },
    );
    let owed: Vec<Vec<&str>> = said
        .iter()
        .map(|s| {
            let owed = s.iter().filter_map(|l| l.strip_prefix("owed: "));
            owed.map(|l| l.split_once(" is due").unwrap().0).collect()
        })
        .collect();
    let none = Vec::<&str>::new;
    let want = [
        none(),
        vec!["#1 judge it (when: 1970-01-01T00:20)"],
        none(),
        vec!["#2 the next (when: 1970-01-01T00:21)"],
        vec!["#1 judge both (when: 1970-01-01T00:20)"],
        none(),
        none(),
        vec!["#1 judge both (when: 1970-01-01T00:23)"],
        none(),
    ];
    assert_eq!(owed, want);
}

// Would catch a runner's error stop said at each step for as long as no runner is started again.
// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn an_error_stop_is_said_once_by_a_wait_that_goes_on_and_the_next_one_too() {
    let t = told::dir("lane-wake-stop-again");
    let c = t.path();
    let said = steps(c, &[1000.0, 1005.0, 1010.0, 1015.0, 1020.0], &|t| {
        if t == 1005.0 || t == 1015.0 {
            line(
                c,
                "stop",
                &json!({"pid": 8, "why": format!("error: at {t}")}),
            );
        }
    });
    let counts: Vec<usize> = said.iter().map(Vec::len).collect();
    assert_eq!(counts, [0, 1, 0, 1, 0], "{said:?}");
    assert!(said[1][0].contains("error: at 1005") && said[3][0].contains("error: at 1015"));
}

// Would catch an item that wakes the session at its hour while an agent it started for it is at work, as #580 would have on 2026-12-26.
// Asserts COORDINATOR_KEPT_AWAKE.reminder_taken_on.
#[test]
fn an_item_an_agent_works_on_wakes_no_wait() {
    let t = told::dir("lane-wake-owed-taken");
    let c = t.path();
    landed(
        c,
        &[
            item("the figures", "1970-01-01T00:20"),
            item("the next", "1970-01-01T00:25"),
        ],
    );
    let (lines, _) = run_beside(c, &|| vec!["(#1) gather the figures".to_owned()]);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("owed: #2 the next"), "{lines:?}");
}

// The wait's offer reads the coordinator's tree that the registry names, not the parent of the common directory: that is the main
// checkout, whose tasks lag the coordinator's filings.
#[test]
fn the_wait_reads_the_coordinator_s_tree() {
    use karo_text::builder_pool::{self, Tree, COORDINATOR};
    let t = told::dir("lane-wake-pool-tree");
    let common = t.path().join("repo").join(".git");
    std::fs::create_dir_all(&common).unwrap();
    assert_eq!(crate::git::pool_tree(&common), t.path().join("repo"));
    let coordinator = t.path().join("repo").join(".worktrees").join(COORDINATOR);
    std::fs::create_dir_all(&coordinator).unwrap();
    let entry = Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: "2026-12-04T00:00:00Z".to_owned(),
    };
    builder_pool::write(&common, &[entry]).unwrap();
    assert_eq!(crate::git::pool_tree(&common), coordinator);
}

// a pick offered with no builder in flight
mod offer;
// a lane drained while the wait runs
mod drained;
