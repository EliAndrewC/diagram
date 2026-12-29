// A stall that ends by itself and an item closed by another hand start no helper; what still stands gets one, once.

use serde_json::{json, Value};

use super::super::tests::World;
use super::super::{lay, told, MOST, WAIT_S};
use super::{idle, owed, stood, EVENT, SETTLE_S};
use crate::watchdog::{find, lines, Finding};

fn found(kind: &'static str, line: &str, evidence: Value) -> Vec<Finding> {
    vec![Finding {
        kind,
        line: line.to_owned(),
        evidence,
    }]
}

// Promotion idle since `since`, said the `n`th time, its line one that changes with the minutes.
fn idle_since(since: &str, n: usize) -> Vec<Finding> {
    let line = format!("idle since {since}, {n}");
    found(idle::IDLE, &line, json!({"key": format!("{since}#{n}")}))
}

fn lapses(w: &World) -> Vec<Value> {
    let log = lines(w.dir.path()).into_iter();
    log.filter(|l| l["event"] == EVENT)
        .map(|l| l["asks"].clone())
        .collect()
}

// The owed list with one item for each of `states`.
fn list(w: &World, states: &[&str]) {
    let rows: Vec<String> = states
        .iter()
        .map(|s| json!({"note": "a thing", "when": "2026-01-01", "state": s}).to_string())
        .collect();
    std::fs::write(
        w.dir.path().join(karo_lane::owed_due::FILE),
        rows.join("\n"),
    )
    .unwrap();
}

// Would catch a helper started on promotion idle at the first finding, as on 2026-12-26T18:38Z, 19 seconds before it went on by itself.
// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn a_stall_goes_to_a_helper_only_once_it_has_stood_its_time() {
    let w = World::new("settle-stall");
    // one that ended is found no more, and a later one counts from its own start
    assert!(w.step(0.0, idle_since("A", 0)).is_empty());
    let _ = w.step(SETTLE_S, idle_since("B", 0));
    let _ = w.step(SETTLE_S * 2.0 - 1.0, idle_since("B", 0));
    assert!(w.prompts.borrow().is_empty());
    // nothing is logged as said till then, or the finding would not be made again
    assert!(lines(w.dir.path()).is_empty());
    let _ = w.step(SETTLE_S * 2.0, idle_since("B", 0));
    assert!(w.prompts.borrow()[0].ends_with("\n\nidle since B, 0"));
    // said again of the same stall, it has stood its time already
    let _ = w.step(SETTLE_S * 3.0, idle_since("B", 1));
    assert_eq!(w.prompts.borrow().len(), 2);
    // the one that ended is counted, once
    let _ = w.step(SETTLE_S * 30.0, Vec::new());
    let _ = w.step(SETTLE_S * 31.0, Vec::new());
    assert_eq!(lapses(&w), ["idle since A, 0"]);
}

// Would catch a stall that ended while every helper was busy still given to the next, or one that waits past the time an ask may.
// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn a_stall_that_finds_no_place_is_asked_again_as_one_comes_free() {
    let w = World::new("settle-full");
    for n in 0..MOST {
        let _ = w.step(0.0, found("pick", &format!("ask {n}"), json!({})));
    }
    let _ = w.step(1.0, idle_since("A", 0));
    let _ = w.step(1.0 + SETTLE_S, idle_since("A", 0));
    w.end(0, "Done.");
    // it is found no more, and the free place goes to nobody
    let _ = w.step(2.0 + SETTLE_S, Vec::new());
    assert_eq!(w.prompts.borrow().len(), MOST);
    let _ = w.step(2.0 + SETTLE_S, found("pick", "one more", json!({})));
    // one that still stands wakes the session once it has waited as long as any ask
    let _ = w.step(400.0, idle_since("B", 0));
    assert!(w.step(399.0 + WAIT_S, idle_since("B", 0)).is_empty());
    let woke = w.step(400.0 + WAIT_S, idle_since("B", 0));
    assert!(woke[0].ends_with("\nidle since B, 0"), "{woke:?}");
    told(w.dir.path());
    // and said again it waits anew
    let again = w.step(401.0 + WAIT_S, idle_since("B", 1));
    assert!(again.is_empty(), "{again:?}");
}

// Would catch a stall lost, or given to two helpers, where the watchdog ends between the stall's note and the log's line of it.
// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn a_step_cut_off_partway_gives_the_stall_to_one_helper_all_the_same() {
    let w = World::new("settle-cut");
    let _ = w.step(0.0, idle_since("A", 0));
    // cut off once the stall is noted as given, before it is laid
    let due = stood(w.dir.path(), SETTLE_S, SETTLE_S, idle_since("A", 0)).unwrap();
    assert_eq!(due.1.len(), 1);
    let _ = w.step(SETTLE_S + 60.0, idle_since("A", 0));
    assert_eq!(w.prompts.borrow().len(), 1);
    // and once it is laid, before the log says so: both copies go to the one helper
    let _ = w.step(1000.0, idle_since("B", 0));
    let _ = stood(
        w.dir.path(),
        1000.0 + SETTLE_S,
        SETTLE_S,
        idle_since("B", 0),
    )
    .unwrap();
    lay(w.dir.path(), 1000.0, "idle since B, 0").unwrap();
    let _ = w.step(1060.0 + SETTLE_S, idle_since("B", 0));
    let _ = w.step(1120.0 + SETTLE_S, idle_since("B", 0));
    assert_eq!(w.prompts.borrow().len(), 2);
}

// Would catch a helper started on an item closed while its ask waited for a place, or one made to wait with a place free.
// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn an_owed_item_closed_before_its_helper_starts_gets_none() {
    let w = World::new("settle-owed");
    list(&w, &["open", "open"]);
    let due = |id: usize| crate::wake::due_line(id, &format!("#{id} a thing"));
    let both = format!("lane: T1 ended\n{}\n{}", due(1), due(2));
    for n in 0..MOST {
        let _ = w.step(0.0, found("pick", &format!("ask {n}"), json!({})));
    }
    let _ = w.step(1.0, found(find::LANE, &both, json!({})));
    list(&w, &["done", "open"]);
    w.end(0, "Done.");
    let _ = w.step(60.0, Vec::new());
    let prompts = w.prompts.borrow().clone();
    assert_eq!(prompts.len(), MOST + 1);
    let last = &prompts[MOST];
    assert!(last.contains("lane: T1 ended") && last.contains(&due(2)) && !last.contains(&due(1)));
    assert_eq!(lapses(&w), [due(1)]);
    // with a place free an open item goes at once, and with no list to ask it stands
    w.end(1, "Done.");
    let _ = w.step(120.0, found(find::LANE, &due(2), json!({})));
    assert_eq!(w.prompts.borrow().len(), MOST + 2);
    std::fs::remove_file(w.dir.path().join(karo_lane::owed_due::FILE)).unwrap();
    w.end(2, "Done.");
    let _ = w.step(180.0, found(find::LANE, &due(1), json!({})));
    assert_eq!(w.prompts.borrow().len(), MOST + 3);
}

// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
#[test]
fn an_owed_item_is_known_by_either_line_that_says_it_due() {
    assert_eq!(owed("owed: #12 a thing is due"), Some(12));
    assert_eq!(owed("watchdog: owed item due - #7 it"), Some(7));
    for ask in ["asked by hand: Owed #630: do it", "owed: #x", "lane: red"] {
        assert_eq!(owed(ask), None, "{ask}");
    }
}
