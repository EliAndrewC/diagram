use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{notes_of, read_reply, refused, returned, sent, STORE};
use karo_check_rounds::checks::{arbiter, load, rounds, save};
use karo_os::tempdir::Held;
use karo_os::testkit::memory_clone_at as clone_at;

// [`super::hold`] with the check state's counts, which it only reads, in the one value.
fn hold(state: &mut Value, root: &Path, manifest: &str, now: f64) -> String {
    let checks = state.clone();
    super::hold(state, &checks, root, manifest, now)
}

#[test]
fn a_reply_names_its_footnotes_whole() {
    let manifest = "unit: quote-check:0105.drawing#bath f1\nunit: quote-check:0105#deed f2\nunit: quote-check:0105#deed-4 f3\nunit: quote-check:0105#unfootnoted f4\nunit: other:0105#x f5\n";
    let notes = notes_of(manifest);
    assert_eq!(notes.len(), 3);
    assert_eq!(notes["0105.drawing#bath"], "f1");
    let names: Vec<String> = notes.keys().cloned().collect();
    let reply = "1 of 2\n\nbath: PARTIAL, one thing\ndeed passes\n3 NOT-READABLE (deed-4)\nOUTSIDE THE CHANGE\n\ndeed: DIFFERS\n";
    let (flagged, passed) = read_reply(reply, &names);
    assert_eq!(flagged["0105.drawing#bath"], "bath: PARTIAL, one thing");
    assert!(!flagged.contains_key("0105#deed-4"));
    assert!(passed.contains("0105#deed") && passed.contains("0105#deed-4"));
    let (none_flagged, none_passed) = read_reply("", &names);
    assert!(none_flagged.is_empty() && none_passed.is_empty());
}

fn d(notes: &Value) -> Value {
    json!({ "notes": notes })
}

#[test]
fn a_flag_counts_only_a_failed_fix() {
    let mut state = json!({});
    let notes = json!({"0105#bath": "f1", "0105#ok": "g1"});
    returned(&mut state, &d(&notes), "   ");
    assert_eq!(state, json!({}));
    returned(
        &mut state,
        &d(&notes),
        "head\nbath PARTIAL first\nok fine\n",
    );
    assert_eq!(state["flags"]["0105#bath"]["n"], json!(1));
    returned(&mut state, &d(&notes), "head\nbath PARTIAL second\n");
    assert_eq!(
        state["flags"]["0105#bath"]["lines"],
        json!(["bath PARTIAL second"])
    );
    assert_eq!(state["flags"]["0105#bath"]["n"], json!(1));
    let moved = json!({"0105#bath": "f2"});
    returned(&mut state, &d(&moved), "head\nbath PARTIAL third\n");
    assert_eq!(state["flags"]["0105#bath"]["n"], json!(2));
    assert_eq!(
        state["flags"]["0105#bath"]["lines"],
        json!(["bath PARTIAL second", "bath PARTIAL third"])
    );
    returned(&mut state, &d(&moved), "head\nbath is fine\n");
    assert!(state["flags"].get("0105#bath").is_none());
}

fn flagged(n: u64) -> Value {
    json!({"rounds": {}, "flags": {"0105#bath": {"n": n, "fp": "old", "lines": ["L1", "L2"]}}})
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.quote_fix_held.
#[test]
fn a_footnote_whose_fix_keeps_failing_is_held() {
    let root = clone_at("fixloop-hold");
    let manifest = "unit: quote-check:0105#bath newfp\n";
    let mut state = flagged(2);
    assert_eq!(hold(&mut flagged(1), &root, manifest, 1.0), "");
    assert_eq!(
        hold(
            &mut json!({"flags": {"0105#bath": {"n": 2, "fp": "newfp"}}}),
            &root,
            manifest,
            1.0
        ),
        ""
    );
    assert_eq!(hold(&mut json!({}), &root, manifest, 1.0), "");
    let msg = hold(&mut state, &root, manifest, 1.0);
    assert!(msg.contains("round:quote-check|q:0105@3"));
    assert_eq!(
        state["flag_trips"]["0105#bath"],
        json!("round:quote-check|q:0105@3")
    );
    let again = hold(&mut state, &root, manifest, 1.0);
    assert!(again.contains("round:quote-check|q:0105@3"));
    std::fs::write(
        root.join("specs/open/features/999-x/arbiter.jsonl"),
        "{\"trigger\": \"round:quote-check|q:0105@3\", \"ruling\": \"continue\"}\n",
    )
    .unwrap();
    assert_eq!(hold(&mut state, &root, manifest, 1.0), "");
    assert_eq!(state["flags"]["0105#bath"]["n"], json!(1));
    assert!(state["flag_trips"].get("0105#bath").is_none());
    state["flags"]["0105#bath"]["n"] = json!(2);
    state["flag_trips"]["0105#bath"] = json!("round:quote-check|q:0105@3");
    std::fs::write(
        root.join("specs/open/features/999-x/arbiter.jsonl"),
        "{\"trigger\": \"round:quote-check|q:0105@3\", \"ruling\": \"accept\"}\n",
    )
    .unwrap();
    assert_eq!(hold(&mut state, &root, manifest, 1.0), "");
    assert_eq!(state["flags"]["0105#bath"]["n"], json!(0));
    state["flag_trips"]["0105#bath"] = json!("round:quote-check|q:0105@3");
    state["flags"].as_object_mut().unwrap().remove("0105#bath");
    assert_eq!(hold(&mut state, &root, manifest, 1.0), "");
    let mut used = json!({"rounds": {"quote-check|q:0105": 9}, "flags": {"0105.drawing#bath": {"n": 2, "fp": "old"}}});
    let msg = hold(
        &mut used,
        &root,
        "unit: quote-check:0105.drawing#bath z\n",
        1.0,
    );
    assert!(msg.contains("@10"));
    let d2 = clone_at("fixloop-used");
    std::fs::write(
        d2.join("specs/open/features/999-x/arbiter.jsonl"),
        "{\"trigger\": \"round:quote-check|q:0105@6\", \"ruling\": \"accept\"}\n",
    )
    .unwrap();
    let mut s = flagged(2);
    let m = hold(&mut s, &d2, manifest, 1.0);
    assert!(m.contains("@7"));
}

// A page whose count began under one feature is held and ruled there while another is active. Read in the active feature alone, the
// ruled round is refused again, and the next hold takes a number already ruled.
#[test]
fn a_continue_in_the_unit_s_home_feature_lifts_the_hold_whatever_feature_is_active() {
    let root = clone_at("fixloop-home");
    let home = root.join("specs/open/features/451-home");
    std::fs::create_dir_all(&home).unwrap();
    let manifest = "unit: quote-check:0105#bath newfp\n";
    let mut state = flagged(2);
    state["round_home"] = json!({"quote-check|q:0105": "451-home"});
    let msg = hold(&mut state, &root, manifest, 1.0);
    assert!(msg.contains("round:quote-check|q:0105@3"));
    let owed = arbiter::owed(&root);
    assert_eq!(
        owed["round:quote-check|q:0105@3"]["feature"],
        json!("451-home")
    );
    std::fs::write(
        home.join("arbiter.jsonl"),
        "{\"trigger\": \"round:quote-check|q:0105@3\", \"ruling\": \"continue\"}\n{\"trigger\": \"round:quote-check|q:0105@7\", \"ruling\": \"accept\"}\n",
    )
    .unwrap();
    assert_eq!(hold(&mut state, &root, manifest, 1.0), "");
    assert_eq!(state["flags"]["0105#bath"]["n"], json!(1));
    state["flags"]["0105#bath"]["n"] = json!(2);
    let next = hold(&mut state, &root, manifest, 1.0);
    assert!(next.contains("round:quote-check|q:0105@8"));
    // a ruling filed under the active feature before the hold was filed at home still counts
    std::fs::write(
        root.join("specs/open/features/999-x/arbiter.jsonl"),
        "{\"trigger\": \"round:quote-check|q:0105@8\", \"ruling\": \"continue\"}\n",
    )
    .unwrap();
    assert_eq!(hold(&mut state, &root, manifest, 1.0), "");
}

// What `round:quote-check|q:0486@3` and `@4` were in feature 514 on 2026-12-23: two footnotes of one page flagged in one round, the
// second opening a trigger of its own once the first was ruled, so the round just allowed was held again.
#[test]
fn one_ruling_clears_every_footnote_of_the_page_flagged_that_round() {
    let root = clone_at("fixloop-one-ruling");
    let flag = |n: u64, line: &str| json!({"n": n, "fp": "old", "lines": [line]});
    let mut state = json!({"rounds": {}, "flags": {
        "0105#bath": flag(2, "bath line"),
        "0105.drawing#deed": flag(3, "deed line"),
        "0105#other-bundle": flag(2, "other line"),
        "0105#same": flag(2, "same line"),
        "0105#once": flag(1, "once line"),
        "0106#far": flag(2, "far line"),
    }});
    let manifest = "unit: quote-check:0105#bath new\nunit: quote-check:0105.drawing#deed new\nunit: quote-check:0105#same old\nunit: quote-check:0105#once new\n";
    let trig = "round:quote-check|q:0105@3";
    assert!(hold(&mut state, &root, manifest, 1.0).contains(trig));
    let owed = arbiter::owed(&root);
    assert_eq!(owed.len(), 1);
    let detail = owed[trig]["detail"].as_str().unwrap();
    assert!(detail.starts_with("3 footnote(s) flagged"), "{detail}");
    assert!(detail.contains("0105#bath in 2 rounds: bath line"));
    assert!(detail.contains("0105.drawing#deed in 3 rounds: deed line"));
    assert!(detail.contains("0105#other-bundle in 2 rounds: other line"));
    // a footnote flagged while that trigger is open waits on it, and opens no second one
    state["flags"]["0105#late"] = flag(2, "late line");
    let late = "unit: quote-check:0105#late new\n";
    let said = hold(&mut state, &root, late, 2.0);
    assert!(said.contains(trig) && !said.contains("@4"));
    state["flags"].as_object_mut().unwrap().remove("0105#late");
    std::fs::write(
        root.join("specs/open/features/999-x/arbiter.jsonl"),
        format!("{{\"trigger\": \"{trig}\", \"ruling\": \"continue\"}}\n"),
    )
    .unwrap();
    assert_eq!(hold(&mut state, &root, manifest, 3.0), "");
    assert_eq!(state["flag_trips"], json!({}));
    for n in ["0105#bath", "0105.drawing#deed", "0105#other-bundle"] {
        assert_eq!(state["flags"][n]["n"], json!(1), "{n}");
    }
    assert_eq!(state["flags"]["0106#far"]["n"], json!(2));
    let other = "unit: quote-check:0105#other-bundle new\n";
    assert_eq!(hold(&mut state, &root, other, 4.0), "");
}

// A bundle of several pages is refused once with every page's trigger, never once a page.
#[test]
fn a_bundle_of_two_pages_opens_both_their_triggers_at_once() {
    let root = clone_at("fixloop-two-pages");
    let flag = json!({"n": 2, "fp": "old", "lines": ["L"]});
    let mut state = json!({"flags": {"0105#bath": flag, "0106#far": flag}});
    let manifest = "unit: quote-check:0105#bath new\nunit: quote-check:0106#far new\n";
    let said = hold(&mut state, &root, manifest, 1.0);
    for t in ["round:quote-check|q:0105@3", "round:quote-check|q:0106@3"] {
        assert!(said.contains(t), "{said}");
        assert!(arbiter::owed(&root).contains_key(t));
    }
}

struct World {
    root: Held<PathBuf>,
    path: PathBuf,
    prompt: String,
}

impl World {
    fn new(name: &str) -> Self {
        karo_os::log::quiet();
        let root = clone_at(name);
        let manifest = root.join("MANIFEST.md");
        std::fs::write(&manifest, "unit: quote-check:0105#bath newfp\n").unwrap();
        let prompt = format!("Read {}", manifest.display());
        let path = root.join(".git/checks-open.json");
        Self { root, path, prompt }
    }
    fn call(&self, tid: &str) -> Value {
        json!({"cwd": *self.root, "tool_name": "Agent", "tool_use_id": tid})
    }
    fn ask(&self, tid: &str) -> String {
        refused(&self.call(tid), &self.prompt, 1.0)
    }
    fn counts(&self) -> Value {
        load(&self.path.with_file_name(STORE))
    }
    fn reply(&self, tid: &str, text: &str) {
        let replies = rounds::replies(&self.path);
        std::fs::create_dir_all(&replies).unwrap();
        std::fs::write(rounds::reply_kept(&replies, tid), text).unwrap();
    }
}

// Would catch a hold or a flag lost as this takes over from the check state, a refusal that forgets the trigger it opened, and a second
// trigger opened for a footnote already held.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.quote_fix_held.
#[test]
fn the_counts_the_check_state_kept_are_taken_over_and_a_refusal_keeps_its_trigger() {
    let w = World::new("fixloop-carried");
    let old = json!({"feature": "999-x", "flag_trips": {"0106#far": "round:quote-check|q:0106@3"}});
    save(&w.path, &old).unwrap();
    let lists = json!({"edits": {}, "flags": {"0105#bath": {"n": 2, "fp": "old", "lines": ["L"]}}});
    let page = w.path.with_file_name(super::OLD_LISTS).join("q.json");
    save(&page, &lists).unwrap();
    let trigger = "round:quote-check|q:0105@3";
    assert!(w.ask("q1").contains(trigger));
    let trips = json!({"0105#bath": trigger, "0106#far": "round:quote-check|q:0106@3"});
    assert_eq!(w.counts()["flag_trips"], trips);
    // the counts are this file's own from then on
    std::fs::remove_file(&page).unwrap();
    let ruled = w.root.join("specs/open/features/999-x/arbiter.jsonl");
    let row = json!({"trigger": trigger, "ruling": "continue"});
    std::fs::write(ruled, format!("{row}\n")).unwrap();
    assert_eq!(w.ask("q2"), "");
    assert_eq!(w.counts()["flags"]["0105#bath"]["n"], json!(1));
    assert_eq!(load(&w.path), old);
}

// Would catch a reply that is never counted or counted twice, a dispatch forgotten before its reply came, and one never answered kept for
// good.
#[test]
fn a_reply_is_counted_once_at_the_next_dispatch() {
    let w = World::new("fixloop-replies");
    sent(&w.call("t1"), &w.prompt, 1.0);
    sent(&w.call(""), &w.prompt, 1.0);
    sent(&w.call("t0"), "no bundle", 1.0);
    let waits = json!({"t1": {"t": 1.0, "notes": {"0105#bath": "newfp"}}});
    assert_eq!(w.counts()["sent"], waits);
    assert_eq!(w.ask("t2"), "");
    assert_eq!(w.counts()["sent"], waits);
    w.reply("t1", "head\nbath DIFFERS\n");
    for _ in 0..2 {
        assert_eq!(w.ask("t2"), "");
        let counts = w.counts();
        assert_eq!(counts["flags"]["0105#bath"]["n"], json!(1));
        assert_eq!(counts["sent"], json!({}));
    }
    sent(&w.call("t3"), &w.prompt, 1.0);
    let late = super::UNHEARD_S + 2.0;
    assert_eq!(refused(&w.call("t4"), &w.prompt, late), "");
    assert_eq!(w.counts()["sent"], json!({}));
}

// Would catch the hold's trigger opened under another one that already refuses the dispatch, or under the escape.
#[test]
fn a_dispatch_held_by_another_trigger_or_escaped_opens_none() {
    let w = World::new("fixloop-left");
    let flags = json!({"flags": {"0105#bath": {"n": 2, "fp": "old", "lines": ["L"]}}});
    save(&w.path.with_file_name(STORE), &flags).unwrap();
    let escaped = format!("{} ARBITER_OK=\"the arbiter ruled it\"", w.prompt);
    assert_eq!(refused(&w.call("q"), &escaped, 1.0), "");
    let other = "reversal:q:0200@3";
    let now = json!(karo_os::iso::now());
    assert!(arbiter::trip(
        &w.root, other, "reversal", "q:0200", "d", &now, ""
    ));
    assert_eq!(w.ask("q"), "");
    assert_eq!(w.counts(), flags);
}
