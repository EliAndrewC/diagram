// The wakes from outside the lane's log, on a scratch common directory and the wait's own clock. Here it is an owed item come due
// while the lane writes only lines that owe nothing.

use std::cell::Cell;
use std::path::Path;

use l7r_gate_task_tree::told;
use l7r_lane::lane_wake::heartbeat::HEARTBEAT_S;
use l7r_lane::owed_due;
use serde_json::json;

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
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        tick(sleeps.get());
    };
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
        sleep: &sleep,
        alive: &alive,
        waiting: None,
        offer: None,
        drained: None,
        briefs,
        promotion: None,
        quiet: None,
    };
    (wait(&w).unwrap(), sleeps.get())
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
    use l7r_text::builder_pool::{self, Tree, COORDINATOR};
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
