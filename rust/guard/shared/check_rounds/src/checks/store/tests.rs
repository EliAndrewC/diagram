// What leaves the check state, where it goes, and who still reads it.

use std::path::Path;

use serde_json::{json, Value};

use super::{
    ended_times, holds_path, load_all, save_state, versions_of, versions_path, ENDED, HOLDS,
    KEPT_S, OWED_BY, UNHEARD_S,
};
use crate::checks::{load, save};
use karo_os::tempdir::TempDir;

const NOW: f64 = 1_000_000.0;

fn row(state: &str, subjects: &Value, reply: &str, t: f64) -> Value {
    json!({"check": "quote-check", "state": state, "subjects": subjects, "reply": reply, "t": t})
}

fn keys(state: &Value) -> Vec<&String> {
    let mut all: Vec<&String> = state["dispatches"].as_object().unwrap().keys().collect();
    all.sort();
    all
}

// Would catch an open check's record leaving the state, an ended one staying in it, and a history reader that misses the one that left.
#[test]
fn an_ended_checks_record_leaves_the_state_and_the_history_keeps_it() {
    let held = TempDir::new("store-ended");
    let dir = held.path();
    let path = dir.join("checks-open.json");
    let (old, page, none) = (NOW - KEPT_S - 1.0, json!(["q:0105"]), json!([]));
    let mut state = json!({"dispatches": {
        "answered": row("answered", &page, "r", old),
        "answered-new": row("answered", &page, "r", NOW - KEPT_S),
        "on-none": row("returned", &none, "r", old),
        "on-none-silent": row("returned", &none, "", old),
        "unanswered": row("returned", &page, "r", old),
        "running": row("running", &page, "", old),
        "untimed": {"check": "quote-check", "subjects": ["q:0105"], "state": "answered"},
    }});
    let whole = state.clone();
    save_state(&path, &mut state, NOW).unwrap();
    let left = load(&path);
    assert_eq!(
        keys(&left),
        [
            "answered-new",
            "on-none-silent",
            "running",
            "unanswered",
            "untimed"
        ]
    );
    assert_eq!(left, state);
    assert_eq!(keys(&load_all(&path)), keys(&whole));
    assert_eq!(
        load_all(&path)["dispatches"]["answered"],
        whole["dispatches"]["answered"]
    );
    // a record in both, as a reader may meet it between the log's write and the state's, is the state's; a torn line is passed over
    let log = path.with_file_name(ENDED);
    let mut lines = std::fs::read_to_string(&log).unwrap();
    lines.push_str("{\"tid\": \"running\", \"row\": 1}\n{\"tid");
    std::fs::write(&log, lines).unwrap();
    assert_eq!(load_all(&path)["dispatches"]["running"]["state"], "running");
    assert_eq!(keys(&load_all(&path)).len(), 7);
}

// Would catch a check whose agent was never heard from losing its row before a late return can book on it, a heard one kept as long, and a
// dispatch that the cascade counts forgotten, or counted though it was made before a page, once its row has left.
#[test]
fn an_unheard_check_is_kept_longer_and_an_ended_ones_time_stays() {
    let held = TempDir::new("store-unheard");
    let path = held.path().join("checks-open.json");
    let page = json!(["q:0105"]);
    let (hour, days) = (NOW - KEPT_S - 0.5, NOW - UNHEARD_S - 1.0);
    let mut booked = row("answered", &page, "", hour);
    booked["rounded"] = json!(true);
    let mut before = row("answered", &page, "r", hour);
    before["prewrite"] = json!(true);
    booked["tree"] = json!("/a");
    before["tree"] = json!("/a");
    let mut other = booked.clone();
    other["tree"] = json!("/b");
    let mut unnamed = booked.clone();
    unnamed["tree"] = json!("");
    let ended_in = json!({"/a": [days, NOW - UNHEARD_S], "/gone": [days]});
    let mut state = json!({"ended_at": [NOW], "ended_in": ended_in, "dispatches": {
        "other": other,
        "unnamed": unnamed,
        "unheard": row("answered", &page, "", hour),
        "unheard-old": row("answered", &page, "", days),
        "booked": booked,
        "before-a-page": before,
    }});
    save_state(&path, &mut state, NOW).unwrap();
    let left = load(&path);
    assert_eq!(keys(&left), ["unheard"]);
    // each tree's times are its own, a tree with none left goes, and so does the one list an earlier build kept for every tree
    assert_eq!(ended_times(&left, "/a"), [NOW - UNHEARD_S, hour.floor()]);
    assert_eq!(ended_times(&left, "/b"), [hour.floor()]);
    assert_eq!(left["ended_in"].as_object().unwrap().len(), 2);
    assert!(left.get("ended_at").is_none());
}

// Would catch what a dispatch answered for staying in the state or lost to a round's bundle, for an open check and an ended one, and a
// row of an earlier build stripped where the log cannot be written.
#[test]
fn what_a_dispatch_answered_for_is_kept_in_a_log() {
    let held = TempDir::new("store-owed");
    let path = held.path().join("checks-open.json");
    let mut old = row("answered", &json!(["q:0105"]), "r", 0.0);
    old["owed"] = json!(["quote-check:0105#a - new"]);
    let mut open = row("running", &json!(["q:0105"]), "", NOW);
    open["owed"] = json!(["quote-check:0105#b - new"]);
    let none = json!({"state": "running", "owed": []});
    let whole = json!({"dispatches": {"old": old, "open": open, "none": none}});
    std::fs::create_dir(path.with_file_name(OWED_BY)).unwrap();
    save_state(&path, &mut whole.clone(), NOW).unwrap();
    assert_eq!(load(&path)["dispatches"]["open"], open);
    std::fs::remove_file(path.with_file_name(ENDED)).unwrap();
    std::fs::remove_dir(path.with_file_name(OWED_BY)).unwrap();
    save_state(&path, &mut whole.clone(), NOW).unwrap();
    assert!(load(&path)["dispatches"]["open"].get("owed").is_none());
    assert_eq!(load(&path)["dispatches"]["none"], none);
    assert_eq!(load_all(&path)["dispatches"], whole["dispatches"]);
}

// Would catch a history lost where its log or its file cannot be written.
#[test]
fn what_cannot_be_written_stays_in_the_state() {
    let held = TempDir::new("store-unwritable");
    let dir = held.path();
    let path = dir.join("checks-open.json");
    std::fs::create_dir_all(path.with_file_name(ENDED)).unwrap();
    std::fs::write(
        dir.join("check-versions"),
        "a file where the directory goes",
    )
    .unwrap();
    let mut state = json!({"dispatches": {"a": row("answered", &json!([]), "r", 0.0)}, "versions": {"q:0105": [["x"]]}});
    save_state(&path, &mut state, NOW).unwrap();
    assert_eq!(keys(&load(&path)), ["a"]);
    assert_eq!(load(&path)["versions"], json!({"q:0105": [["x"]]}));
    assert_eq!(load_all(&path), load(&path));
}

// Would catch an earlier build's texts lost, or written over a page's newer ones, as its state is first saved by this build.
#[test]
fn an_earlier_builds_texts_and_holds_leave_the_state() {
    let held = TempDir::new("store-moved");
    let dir = held.path();
    let path = dir.join("checks-open.json");
    let mut state = json!({"feature": "f", "plan_holds": {"h": {}}, "plan_snaps": {}, "versions": {"q:0105": [["old"]], "modal:a/b": [["m"]]}});
    assert_eq!(versions_of(&path, &state, "q:0105"), [json!(["old"])]);
    assert!(versions_of(&path, &state, "q:none").is_empty());
    save(&versions_path(&path, "q:0105"), &json!([["new"]])).unwrap();
    save_state(&path, &mut state, NOW).unwrap();
    assert_eq!(load(&path), json!({"feature": "f", "dispatches": {}}));
    let holds = path.with_file_name(HOLDS);
    assert_eq!(
        load(&holds),
        json!({"plan_holds": {"h": {}}, "plan_snaps": {}})
    );
    assert_eq!(versions_of(&path, &state, "q:0105"), [json!(["new"])]);
    assert_eq!(versions_of(&path, &state, "modal:a/b"), [json!(["m"])]);
}

// Would catch a hold of an earlier build carried twice, over what this build has written since, and one dropped where its file cannot be
// written.
#[test]
fn an_earlier_builds_holds_are_carried_once_or_kept() {
    let held = TempDir::new("store-holds");
    let path = held.path().join("checks-open.json");
    let file = path.with_file_name(HOLDS);
    // no state, nothing carried
    assert_eq!(holds_path(&path), file);
    assert!(!file.exists());
    let old = json!({"plan_holds": {"h": {"t": 1}}, "dispatches": {}});
    save(&path, &old).unwrap();
    std::fs::create_dir(&file).unwrap();
    let mut state = old.clone();
    save_state(&path, &mut state, NOW).unwrap();
    assert_eq!(load(&path), old);
    std::fs::remove_dir(&file).unwrap();
    assert_eq!(
        load(&holds_path(&path)),
        json!({"plan_holds": {"h": {"t": 1}}})
    );
    save(&file, &json!({"plan_holds": {}})).unwrap();
    assert_eq!(load(&holds_path(&path)), json!({"plan_holds": {}}));
    save_state(&path, &mut state, NOW).unwrap();
    assert_eq!(load(&path), json!({"dispatches": {}}));
    assert_eq!(load(&file), json!({"plan_holds": {}}));
}

#[test]
fn no_two_subjects_share_a_file() {
    let name = |s: &str| versions_path(Path::new("/g/checks-open.json"), s);
    assert_eq!(
        name("modal:a/b-c_d.e"),
        Path::new("/g/check-versions/modal%3a;a%2f;b-c_d.e.json")
    );
    assert_ne!(name("a/b"), name("a%2f;b"));
}
