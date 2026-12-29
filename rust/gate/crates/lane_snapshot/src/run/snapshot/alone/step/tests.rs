// A batch of develop's own commits decided on lines and readings held in memory: no git, no `make`.

use super::*;
use crate::run::bare::{phase, strings};
use karo_gate_reviews::reviews::tier_review::Class;
use serde_json::json;
use std::collections::BTreeMap;

// Batch `id` formed alone (or not) over `d`, ended with `landed`, or open.
fn batch(id: &str, alone: bool, d: &str, landed: Option<&[&str]>) -> Vec<Value> {
    let mut out = vec![
        json!({"event": "batch", "batch": id, "mode": "snapshot", "snapshot": d, "changes": [], ALONE: alone}),
    ];
    out.extend(landed.map(|l| json!({"event": "landed", "batch": id, "landed": l, "ejected": []})));
    out
}

#[test]
fn the_last_red_is_the_last_batch_formed_alone_where_it_ended_with_nothing_landed() {
    let red = batch("lane-1", true, "d1", Some(&[]));
    let is = |more: Vec<Value>| last_red(&[red.clone(), more].concat()).map(|(id, _)| id);
    assert_eq!(last_red(&red), Some(("lane-1".to_owned(), "d1".to_owned())));
    // a batch of hand-ins after it is not one
    assert_eq!(
        is(batch("lane-2", false, "d2", Some(&["c"]))).unwrap(),
        "lane-1"
    );
    // a later one open, or one that landed
    assert_eq!(is(batch("lane-2", true, "d2", None)), None);
    assert_eq!(is(batch("lane-2", true, "d2", Some(&["c"]))), None);
    assert_eq!(last_red(&[]), None);
}

// A red alone batch with its repair r1 as filed: open, unanswered.
fn red() -> Last {
    Last {
        id: "lane-1".to_owned(),
        landed: false,
        here: false,
        entry: Some("r1".to_owned()),
        open: true,
        reached: false,
    }
}

// A move of develop that does not answer the repair forms no batch over the same code.
#[test]
fn a_red_holds_every_tip_while_its_repair_is_open_or_its_answer_not_on_develop() {
    let why = |b: &Last| unfixed(b).map(|(id, why)| format!("{id}: {why}"));
    assert!(why(&red())
        .unwrap()
        .contains("integrate repair r1 is unanswered"));
    let handed = Last {
        open: false,
        ..red()
    };
    assert!(why(&handed)
        .unwrap()
        .contains("r1 is handed in, its commit not on develop yet"));
    let answered = Last {
        reached: true,
        ..handed
    };
    assert_eq!(why(&answered), None);
    // another batch landed its snapshot
    let landed = Last {
        landed: true,
        ..red()
    };
    assert_eq!(why(&landed), None);
}

#[test]
fn a_red_with_no_repair_entry_holds_only_its_own_snapshot() {
    let none = Last {
        entry: None,
        open: false,
        reached: true,
        ..red()
    };
    assert_eq!(unfixed(&none), None);
    let here = Last { here: true, ..none };
    let (id, why) = unfixed(&here).unwrap();
    assert_eq!(id, "lane-1");
    assert!(why.ends_with("ended red - its integrate repair moves develop"));
}

#[test]
fn an_answer_reaches_develop_by_its_commit_there_or_a_moot_line() {
    let done = |c: &str| json!({"event": "done", "repair_of": "r1", "commit": c});
    let held = |c: &str| c == "on";
    let moot = json!({"event": karo_lane::lane_log::MOOT, "repair_of": "r1"});
    let other = json!({"event": "done", "repair_of": "r2", "commit": "off"});
    assert!(reached(&[other], Some("r1"), &held));
    assert!(!reached(&[done("off")], Some("r1"), &held));
    assert!(reached(&[done("off"), done("on")], Some("r1"), &held));
    assert!(reached(&[done("off"), moot], Some("r1"), &held));
    assert!(reached(&[done("off")], None, &held));
}

#[test]
fn the_review_reads_the_repairs_commits_and_the_engine_s_no_filing_and_no_merge() {
    let files = |c: &str| {
        let f = match c {
            "code" | "merge" => "specs/open/features/464-z/plan.md\nrust/x/src/lib.rs\n",
            _ => "specs/open/features/464-z/plan.md\n",
        };
        f.to_owned()
    };
    let chain = strings(&["filing", "repair", "merge", "code"]);
    let read = own(chain, &strings(&["merge"]), &strings(&["repair"]), &files);
    assert_eq!(read, ["repair", "code"]);
}

#[test]
fn the_gate_runs_under_the_feature_of_the_first_integrate_repair_the_batch_reviews() {
    let lines = [json!({"event": "batch", REVIEW_ONLY: ["c1", "c2"]})];
    let done = |c: &str, of: Value, detail: &str| json!({"event": "done", "commit": c, "repair_of": of, "detail": detail});
    let brief = json!({"event": "brief", "commit": "c1", "repair_of": "r3", "detail": "463 T01"});
    let pool = [
        brief,
        done("c9", json!("r1"), "460 T01"),
        done("c1", Value::Null, "462 T01"),
        done("c2", json!("r2"), "461 T01"),
    ];
    assert_eq!(named(&lines, &pool).as_deref(), Some("461"));
    assert_eq!(named(&lines, &pool[..3]), None);
    assert_eq!(named(&[], &pool), None);
}

#[test]
fn an_attempt_s_candidate_waits_for_its_review_then_is_gated_or_ends_on_a_red() {
    let red = State::Red(vec![("f1".to_owned(), Class::Scope)]);
    assert_eq!(ask(false, Some(red.clone()), false), Ask::Main);
    assert_eq!(ask(true, Some(State::Owed), false), Ask::Owe);
    // said before, it writes no second
    assert_eq!(ask(true, Some(State::Owed), true), Ask::Wait);
    let units = strings(&["review f1 scope"]);
    assert_eq!(ask(true, Some(red), true), Ask::Red(units));
    assert_eq!(ask(true, Some(State::Green), true), Ask::Gate);
    assert_eq!(ask(true, None, false), Ask::Gate);
}

// A red gate whose Phase lines name a crate is read in those units.
#[test]
fn a_red_gate_s_units_are_read_by_its_phase_lines() {
    let place = Place {
        tree: "/nonexistent".into(),
        canon: "/nonexistent".into(),
        clones: BTreeMap::new(),
    };
    let events = [phase("test", "lib/two")];
    let of = |code| units(code, &events, ("1", "9"), &place, "");
    assert!(of(1)[0].contains("lib/two"), "{:?}", of(1));
    assert!(of(0).is_empty() && of(-1).is_empty());
}

#[test]
fn a_gate_killed_stops_one_refused_is_no_red_and_a_red_names_its_units_or_its_exit() {
    let ran = |code: i32, output: &str, red: &[&str]| Ran {
        code,
        at: "at".to_owned(),
        output: output.to_owned(),
        red: strings(red),
    };
    let lock = "GATE REFUSED: a `make done` is already running in this clone (pid 1)";
    let floor = format!("REFUSED: 1 GiB {} 5", crate::run::disk_floor::FLOOR_REFUSED);
    assert_eq!(after(&ran(0, lock, &[])), After::Green);
    assert_eq!(after(&ran(-1, "", &[])), After::Killed);
    assert_eq!(after(&ran(2, lock, &[])), After::Refused(Stop::Lock(lock)));
    assert_eq!(
        after(&ran(2, &floor, &[])),
        After::Refused(Stop::Floor(&floor))
    );
    let units = strings(&["lib/two test"]);
    assert_eq!(after(&ran(2, "x", &["lib/two test"])), After::Red(units));
    let bare = strings(&["make done exit 2"]);
    assert_eq!(after(&ran(2, "x", &[])), After::Red(bare));
}
