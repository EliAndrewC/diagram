// Which prioritized names go first at every wait, whether a pool tree is held by one, and the names a hand-in's ticks take off.

use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use serde_json::json;

use super::*;

fn common(tag: &str) -> (TempDir, PathBuf) {
    let d = TempDir::new(tag);
    let common = d.path().to_path_buf();
    (d, common)
}

// `477 T1` to `477 T<n>`.
fn many(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("477 T{i}")).collect()
}

fn done(id: &str) -> Vec<(String, String)> {
    vec![("477-x".to_owned(), id.to_owned())]
}

// Asserts BUILDER_SCHEDULING_POLICY.first_at_every_wait.
#[test]
fn the_first_eight_open_names_are_first_and_a_ticked_one_is_none() {
    let (_d, common) = common("first-eight");
    assert!(names(&common).is_empty() && !holds(&common, "477", "T1"));
    run::write_priority(&common, &many(12), "u").unwrap();
    assert_eq!(names(&common), many(8));
    assert!(holds(&common, "477", "T8") && !holds(&common, "477", "T9"));
    // the ticked one gives its place to the ninth
    landed(&common, &done("T2"), "u").unwrap();
    assert!(!holds(&common, "477-the-slug", "T2") && holds(&common, "477-the-slug", "T9"));
}

// Asserts BUILDER_SCHEDULING_POLICY.first_at_every_wait.
#[test]
fn a_run_list_s_own_priority_is_read_in_place_of_the_standing_one() {
    let (_d, common) = common("first-run");
    run::write_priority(&common, &many(1), "u").unwrap();
    let mut r = run::Run {
        tasks: many(3),
        priority: vec!["477 T3".to_owned(), "r224".to_owned()],
        ..run::Run::default()
    };
    super::super::write_run(&common, Some(&r)).unwrap();
    assert!(holds(&common, "477", "T3") && !holds(&common, "477", "T1"));
    // a repair by its id alone, whatever feature its tree is held under
    assert!(holds(&common, "main", "r224"));
    // a landed name leaves both lists; the run's tasks stand
    landed(&common, &done("T3"), "u").unwrap();
    r.priority.remove(0);
    assert_eq!(run::read(&common), Some(r));
    landed(&common, &done("T1"), "u").unwrap();
    assert!(run::standing_priority(&common).is_empty());
}

// Asserts BUILDER_SCHEDULING_POLICY.first_at_every_wait.
#[test]
fn a_tree_is_first_only_while_a_first_task_holds_it() {
    let (_d, common) = common("first-held");
    let held_by = |feature: &str, tasks: &[&str]| {
        let t = json!({"trees": [
            {"tree": "/w/b1", "feature": feature, "tasks": tasks, "since": "u"},
            {"tree": "/w/b2", "feature": "477", "tasks": ["T9"], "since": "u"},
        ]});
        std::fs::write(common.join(builder_pool::FILE), t.to_string()).unwrap();
        (
            held(&common, Path::new("/w/b1")),
            held(&common, Path::new("/w/b2")),
        )
    };
    // no priority
    assert_eq!(held_by("477", &["T1"]), (false, false));
    run::write_priority(&common, &many(8), "u").unwrap();
    assert_eq!(held_by("477", &["T5", "T1"]), (true, false));
    // a bundle's other feature, and a free tree
    assert_eq!(held_by("460", &["T9", "477:T1"]), (true, false));
    assert_eq!(held_by("477", &[]), (false, false));
}

// Asserts BUILDER_SCHEDULING_POLICY.first_at_every_wait.
#[test]
fn a_list_that_cannot_be_written_says_so() {
    let (_d, common) = common("first-unwritten");
    run::write_priority(&common, &many(2), "u").unwrap();
    let scratch = format!("{}.{}.tmp", run::PRIORITY_FILE, std::process::id());
    std::fs::create_dir(common.join(scratch)).unwrap();
    let why = landed(&common, &done("T1"), "u").unwrap_err();
    assert!(why.contains(run::PRIORITY_FILE), "{why}");
}

// A name turned to another takes its place, once, on the standing list and on a run list, whose own order and records follow it; one
// turned to none leaves the priority, and the run list keeps it.
// Asserts BUILDER_SCHEDULING_POLICY.first_at_every_wait.
#[test]
fn a_name_turned_keeps_its_place_and_one_taken_off_stays_on_the_run_list() {
    let (_d, common) = common("first-turned");
    let turn = |n: &str| match n {
        "477 T1" => Some("standalone S1".to_owned()),
        "477 T2" => None,
        n => Some(n.to_owned()),
    };
    let names = ["477 T1", "standalone S1", "477 T2", "477 T3"].map(str::to_owned);
    run::write_priority(&common, &names, "u").unwrap();
    assert_eq!(run::turned(&common, &turn, "u"), Ok(true));
    assert_eq!(run::standing_priority(&common), ["standalone S1", "477 T3"]);
    assert_eq!(run::turned(&common, &turn, "u"), Ok(false));
    let list = json!({"run": {
        "tasks": ["477 T1", "477 T2", "477 T4"], "priority": ["477 T1", "477 T2"], "joined": ["477 T1"],
        "depth": {"477 T1": 2}, "kind": {"477 T1": "local"}, "counted": {"477 T1": ""}, "reason": "w", "utc": "u"}});
    std::fs::write(common.join(super::super::FILE), list.to_string()).unwrap();
    assert_eq!(run::turned(&common, &turn, "u"), Ok(true));
    let r = run::read(&common).unwrap();
    assert_eq!(r.tasks, ["standalone S1", "477 T2", "477 T4"]);
    assert_eq!(r.priority, ["standalone S1"]);
    assert_eq!(r.joined, ["standalone S1"]);
    assert_eq!(r.depth["standalone S1"], 2);
    assert_eq!(r.kind["standalone S1"], "local");
    assert_eq!(r.counted["standalone S1"], "");
}
