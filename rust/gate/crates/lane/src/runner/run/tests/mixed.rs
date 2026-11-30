//! A BATCH OF SEVERAL FEATURES (feature 461 T101, FR-004 as amended 2026-11-28): everything waiting is one batch, landed by ONE
//! `make land` - one gate, one push - each task named to it with its feature, and a red or a hold read by that name, so two
//! features' tasks of one id are two tasks and an ejected change's repair entry names its own feature.

use super::*;

/// The interleaved queue's shape: 461, 462, 461 - one batch, one run, one push, each feature's tasks ticked in its own tasks.md.
#[test]
fn hand_ins_of_two_features_land_as_one_batch_by_one_landing_and_one_push() {
    let w = world("lane-run-mixed");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("462", "T01", "b.txt", "b\n");
    let three = w.hand_in("461", "T02", "c.txt", "c\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.events(),
        ["batch", "carry", "run", "push", "landed", "owed"]
    );
    let lines = w.lane();
    assert_eq!(lines[0]["batch"], "lane-1");
    assert_eq!(lines[0]["changes"], json!([one, two, three]));
    assert_eq!(lines[4]["landed"], json!([one, two, three]));
    assert_eq!(lines[4]["runs"], 1);
    assert_eq!(
        lines[5]["line"],
        "lane: batch lane-1 landed - 461 T01 T02, 462 T01 (3 change(s), 1 run(s), 0 minutes)"
    );
    let attempt = std::fs::read_to_string(lines[2]["attempt"].as_str().unwrap()).unwrap();
    assert!(attempt.contains("land F=461 462 T=461:T01 462:T01 461:T02 NOTE="));
    assert!(attempt.contains("batch=lane-1 spec=461-x alone=1"));
    assert!(w
        .origin_holds("specs/461-x/tasks.md")
        .starts_with("- [x] T01 one\n- [x] T02 two\n- [ ] T03"));
    assert_eq!(
        w.origin_holds("specs/462-y/tasks.md"),
        "- [x] T01 one\n- [ ] T02 two"
    );
    assert!(w.refs().is_empty());
}

/// A red the record places on the second feature's change ejects it as a repair of ITS feature, and the rest - the first
/// feature's task of the same id among them - lands on the next run, a set of one feature named as before.
#[test]
fn a_placed_red_in_a_mixed_batch_files_its_repair_under_the_change_s_own_feature() {
    let w = world("lane-run-mixed-red");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("462", "T01", "lib/two/x.rs", "x\n");
    std::fs::write(w.common.join("phase-462:T01"), PHASE).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["feature"], "462-y");
    assert_eq!(entries[0]["tasks"], json!(["T01"]));
    assert_eq!(entries[0]["ejected"], json!([two]));
    let lines = w.lane();
    let landed = lines.iter().find(|x| x["event"] == "landed").unwrap();
    assert_eq!(landed["landed"], json!([one]));
    assert_eq!(landed["ejected"], json!([two]));
    let second = std::fs::read_to_string(lines[7]["attempt"].as_str().unwrap()).unwrap();
    assert!(second.contains("land F=461 T=T01 NOTE="));
    assert!(w
        .origin_holds("specs/461-x/tasks.md")
        .starts_with("- [x] T01"));
    assert!(w
        .origin_holds("specs/462-y/tasks.md")
        .starts_with("- [ ] T01"));
}

/// A HOLD NAMES ITS TASKS AS THE LANDING WAS GIVEN THEM: 462's T01 held leaves 462's change waiting and 461's T01 lands - the
/// same id, another task. T123's case with it: the held change, the oldest waiting, no longer stops the other feature's behind it.
#[test]
fn a_hold_on_one_feature_s_task_leaves_the_other_feature_s_task_of_the_same_id_to_land() {
    let w = world("lane-run-mixed-hold");
    let held = w.hand_in("462", "T01", "f/y.txt", "y\n");
    let free = w.hand_in("461", "T01", "f/x.txt", "x\n");
    let row = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  held by T09 [bugfix] a test  <- started (make task-start), its edit of f/y.txt in this push: land it with make land F=462 T=T09 - and 462:T01 cannot land beside it (451 T101): f/y.txt in the delta holds T09's edit, not theirs - land them together (make land F=462 T=\"T01 T09\")
make: *** [Makefile:662: land] Error 2
";
    std::fs::write(w.common.join("refuse-462:T01"), row).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let said: Vec<Value> = w
        .lane()
        .into_iter()
        .filter(|x| x["event"] == "owed")
        .collect();
    assert!(said.last().unwrap()["line"]
        .as_str()
        .unwrap()
        .contains("lane-1: 462 T01 left waiting on a hold"));
    let lines = w.lane();
    let landed = lines.iter().find(|x| x["event"] == "landed").unwrap();
    assert_eq!(landed["landed"], json!([free]));
    assert_eq!(landed["ejected"], json!([]));
    assert!(repairs::read(&w.common).is_empty());
    assert_eq!(w.refs(), "refs/l7r/done/462-T01");
    assert_eq!(git(&w.clone, &["rev-parse", "refs/l7r/done/462-T01"]), held);
}

/// A set naming a feature with no spec directory in the lane's tree is the step's error before anything runs, whichever of its
/// features it is.
#[test]
fn a_mixed_batch_naming_a_feature_with_no_spec_directory_is_an_error() {
    let w = world("lane-run-mixed-nospec");
    w.hand_in("461", "T01", "a.txt", "a\n");
    w.hand_in("499", "T01", "b.txt", "b\n");
    let err = step(&lane_of(&w)).unwrap_err();
    assert!(err.contains("no single specs/499-* directory"));
}

/// THE TRIPWIRE'S HOLD IS THE HELD TASK'S FEATURE'S: 462's T02, pinned a second time in a batch filed under 461, is asked of the
/// round arbiter under 462, its `stop` line names 462's spec, and the ruling recorded there files its repair in 462's queue.
#[test]
fn a_second_pin_in_a_mixed_batch_asks_the_arbiter_under_the_held_task_s_own_feature() {
    let w = world("lane-run-mixed-trip");
    w.hand_in("462", "T02", "lib/two/x.rs", "x\n");
    std::fs::write(w.common.join("phase-T02"), PHASE).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(repairs::read(&w.common)[0]["feature"], "462-y");
    w.hand_in("461", "T01", "a.txt", "a\n");
    let again = w.hand_in("462", "T02", "lib/two/y.rs", "y\n");
    std::fs::write(w.common.join("phase-462:T02"), PHASE).unwrap();
    let err = step(&l).unwrap_err();
    assert!(err.contains("462 T02 red again"));
    let lines = w.lane();
    let stop = lines.iter().rfind(|x| x["event"] == "stop").unwrap();
    assert_eq!(stop["spec"], "462-y");
    assert_eq!(stop["held"], json!([again]));
    let asked = std::fs::read_to_string(w.common.join("asked")).unwrap();
    assert!(asked.contains(" spec=462-y dir=specs/462-y\n"));
    // 461 T128: its subject names 462, so a 461 T02 held in the same batch asks under a subject of its own
    assert!(asked.contains("SUBJECT=lane-462-T02 "), "{asked}");
    // the ruling, recorded in 462's own log in the clone, files the repair under 462
    let row = json!({"trigger": "ask:lane-462-T02", "kind": "ask", "unit": "", "asked": "q", "ruling": "continue", "why": "w", "what": "mend it"});
    std::fs::write(
        w.clone.join("specs/462-y/arbiter.jsonl"),
        format!("{row}\n"),
    )
    .unwrap();
    std::fs::remove_file(w.common.join("phase-462:T02")).unwrap();
    let _ = step(&l);
    let entries = repairs::read(&w.common);
    let ruled = entries.iter().find(|e| e["why"] == "arbiter").unwrap();
    assert_eq!(ruled["feature"], "462-y");
    assert_eq!(ruled["ejected"], json!([again]));
}

/// A GREEN MIXED SET WHOSE PUSH FAILED TWICE is an `integrate` entry a feature, each naming its own changes, and one owed line.
#[test]
fn a_mixed_batch_whose_push_fails_twice_files_an_integrate_entry_for_each_feature() {
    let w = world("lane-run-mixed-push");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("462", "T01", "b.txt", "b\n");
    std::fs::write(w.common.join("push-fail"), "").unwrap();
    assert_eq!(step(&lane_of(&w)), Ok(true));
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 2);
    for (e, feature, sha) in [(&entries[0], "461-x", &one), (&entries[1], "462-y", &two)] {
        assert_eq!(e["feature"], feature);
        assert_eq!(e["kind"], "integrate");
        assert_eq!(e["tasks"], json!(["T01"]));
        assert_eq!(e["ejected"], json!([sha]));
    }
    let lines = w.lane();
    let owed: Vec<&Value> = lines.iter().filter(|x| x["event"] == "owed").collect();
    assert_eq!(owed.len(), 1);
    let line = owed[0]["line"].as_str().unwrap();
    assert!(line
        .contains(" - 461 T01 filed as repair r1, 462 T01 filed as repair r2 (integrate, push: "));
}

/// 464 T129: a repair spanning features is handed in under its first change's feature, the other feature's task named
/// `<feature>:<task>` (464 T111) - the landing is told both features, each task by its own (never `461:462:T02`), each ticked in its
/// own tasks.md, and the status line names each under its feature.
#[test]
fn a_hand_in_s_task_of_another_feature_lands_and_ticks_as_that_feature_s() {
    let w = world("lane-run-spanning");
    let one = w.hand_in("461", "T01,462:T02", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let lines = w.lane();
    assert_eq!(lines[4]["landed"], json!([one]));
    assert_eq!(
        lines[5]["line"],
        "lane: batch lane-1 landed - 461 T01, 462 T02 (1 change(s), 1 run(s), 0 minutes)"
    );
    let attempt = std::fs::read_to_string(lines[2]["attempt"].as_str().unwrap()).unwrap();
    assert!(
        attempt.contains("land F=461 462 T=461:T01 462:T02 NOTE="),
        "{attempt}"
    );
    assert!(w
        .origin_holds("specs/461-x/tasks.md")
        .starts_with("- [x] T01 one\n- [ ] T02 two\n"));
    assert_eq!(
        w.origin_holds("specs/462-y/tasks.md"),
        "- [ ] T01 one\n- [x] T02 two"
    );
    assert!(w.refs().is_empty());
}

/// 464 T129: such a hand-in whose every task `origin/main` already ticks, each in its own feature, reads as landed with no run.
#[test]
fn a_hand_in_s_task_of_another_feature_is_read_landed_by_its_own_feature_s_tick() {
    let w = world("lane-run-spanning-ticked");
    let one = w.hand_in("461", "T01,462:T02", "a.txt", "a\n");
    for (spec, text) in [
        ("specs/461-x/tasks.md", "- [x] T01 one\n- [ ] T02 two\n- [ ] T03 three\n- [ ] T04 four\n- [ ] T05 five\n- [ ] T06 six\n- [ ] T07 seven\n"),
        ("specs/462-y/tasks.md", "- [ ] T01 one\n- [x] T02 two\n"),
    ] {
        put(&w.clone, spec, text);
    }
    git(&w.clone, &["commit", "-qam", "ticked by hand"]);
    git(&w.clone, &["push", "-q", "origin", "HEAD:main"]);
    let hand_ins = l7r_shared::lane_log::hand_ins(&l7r_shared::lane_log::lines_of(
        &w.common.join(l7r_shared::builder_queue::LOG),
    ));
    git(&w.clone, &["fetch", "-q", "origin"]);
    let landed = log::landed_on(&w.clone, "origin/main", &hand_ins, &[]);
    assert!(landed.contains(&one), "{landed:?}");
}
