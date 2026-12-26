use std::cell::Cell;

use l7r_os::tempdir::TempDir;
use serde_json::json;

use super::super::desk::AT_ONCE;
use super::*;

const T0: f64 = 1_800_000_000.0;

fn kinds(found: &[Finding]) -> Vec<&str> {
    found.iter().map(|f| f.kind).collect()
}

fn wake(kind: &str, key: &Value) -> Value {
    json!({"event": "wake", "found": [{"kind": kind, "evidence": {"key": key}}]})
}

// Would catch a run asked for at every check, one that never ends well going unsaid, and one said at every check.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at, COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn the_looks_are_asked_for_every_ten_minutes_and_their_silence_is_said() {
    let dir = TempDir::new("watch-looks");
    let lane = l7r_text::names::lane_dir(dir.path());
    std::fs::create_dir_all(&lane).unwrap();
    let asked = Cell::new(0);
    let start = || asked.set(asked.get() + 1);
    let at = |log: &[Value], t: f64| step(dir.path(), log, T0 + t, 3_600.0, &start);
    assert!(at(&[], 0.0).is_empty() && at(&[], 599.0).is_empty());
    assert_eq!(asked.get(), 1);
    assert!(at(&[], 600.0).is_empty());
    assert_eq!(asked.get(), 2);
    let stale = at(&[], 7_200.0);
    assert_eq!(kinds(&stale), [KIND]);
    let said = [wake(KIND, &stale[0].evidence["key"])];
    assert!(at(&said, 7_300.0).is_empty());
    assert_eq!(kinds(&at(&said, 10_800.0)), [KIND]);
    // a good end starts the wait over
    std::fs::write(lane.join(DONE), json!({"done": T0 + 10_900.0}).to_string()).unwrap();
    assert!(at(&said, 11_500.0).is_empty());
}

// Would catch ongoing damage handed to the desk's helper, whose report may wake nobody, or said twice.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at, COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn ongoing_damage_wakes_the_session_at_once_and_once() {
    let dir = TempDir::new("watch-damage");
    let lane = l7r_text::names::lane_dir(dir.path());
    std::fs::create_dir_all(&lane).unwrap();
    std::fs::write(
        lane.join(DAMAGES),
        "{\"key\":\"k\",\"line\":\"watchdog: worse\"}\n",
    )
    .unwrap();
    let found = step(dir.path(), &[], T0, 3_600.0, &|| ());
    assert_eq!(
        (kinds(&found), found[0].line.as_str()),
        (vec![DAMAGE], "watchdog: worse")
    );
    assert!(AT_ONCE.contains(&DAMAGE));
    let desk = super::super::desk::Desk {
        common: dir.path(),
        proc: dir.path(),
        start: &|_, _| panic!("no helper is asked"),
    };
    let woke = super::super::desk::step(&desk, T0, found).unwrap();
    assert_eq!(kinds(&woke), [DAMAGE]);
    let log = [wake(DAMAGE, &json!("k"))];
    assert!(step(dir.path(), &log, T0, 3_600.0, &|| ()).is_empty());
}

// Would catch a run that cannot start ending the watch: no tree stands here.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at, COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
#[test]
fn a_run_that_cannot_start_ends_nothing() {
    let dir = TempDir::new("watch-looks-live");
    std::fs::create_dir_all(l7r_text::names::lane_dir(dir.path())).unwrap();
    assert!(live(dir.path(), &|_| None, T0, 3_600.0).is_empty());
}
