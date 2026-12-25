use std::path::PathBuf;

use l7r_base::tempdir::TempDir;
use serde_json::{json, Value};

use super::*;

// A repository with one feature directory, `specs/451-x`, and that directory.
fn world(name: &str) -> (TempDir, PathBuf) {
    let root = TempDir::new(&format!("review-record-{name}"));
    let dir = root.join("specs/451-x");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::create_dir_all(root.join(".git")).unwrap();
    (root, dir)
}

fn entry(sha: &str, verdict: &str) -> Value {
    json!({"sha256": sha, "verdict": verdict})
}

// Catches a verdict written into the tree, or one tree's record another tree cannot see.
#[test]
fn a_verdict_is_written_in_the_common_directory_and_read_from_every_tree() {
    let (root, dir) = world("shared");
    let own = root.join(".git/worktrees/b1");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(own.join("commondir"), "../..\n").unwrap();
    let other = root.join("b1/specs/451-x");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(root.join("b1/.git"), format!("gitdir: {}\n", own.display())).unwrap();
    assert_eq!(value(&dir), None);
    let now = json!({"feature": "451-x", "blocks": {"### T1": entry("a", "CLEAR")}});
    store(&dir, &json!({}), &now).unwrap();
    assert_eq!(value(&other), Some(now));
    assert!(!dir.join(FILE).exists());
    assert!(root.join(".git/l7r-plan-reviews/451-x.json").is_file());
}

// Catches a checked-in verdict lost at the first one recorded outside, or the checked-in file rewritten.
#[test]
fn the_first_verdict_starts_from_the_checked_in_record_and_leaves_it() {
    let (_root, dir) = world("seed");
    let was =
        json!({"feature": "451-x", "tasks": {"T1": {"section_sha256": "a", "verdict": "CLEAR"}}});
    std::fs::write(dir.join(FILE), was.to_string()).unwrap();
    assert_eq!(value(&dir), Some(was.clone()));
    let mut now = was.clone();
    now["tasks"]["T2"] = json!({"section_sha256": "b", "verdict": "BLOCKED"});
    store(&dir, &was, &now).unwrap();
    assert_eq!(value(&dir), Some(now));
    let checked_in = std::fs::read_to_string(dir.join(FILE)).unwrap();
    assert_eq!(checked_in, was.to_string());
}

// Catches the later of two builders, each having read the record before the other wrote, writing the other's verdict away.
#[test]
fn two_writers_who_read_the_same_record_both_stand() {
    let (_root, dir) = world("two");
    let read = json!({"blocks": {"gone": entry("g", "CLEAR")}, "plan_text": "x", "block_reviews": [{"n": 0}]});
    store(&dir, &json!({}), &read).unwrap();
    let mut one = read.clone();
    one["blocks"]["### T1"] = entry("a", "CLEAR");
    one["block_reviews"] = json!([{"n": 0}, {"n": 1}]);
    let two =
        json!({"blocks": {"### T2": entry("b", "BLOCKED")}, "block_reviews": [{"n": 0}, {"n": 2}]});
    store(&dir, &read, &one).unwrap();
    store(&dir, &read, &two).unwrap();
    let want = json!({
        "blocks": {"### T1": entry("a", "CLEAR"), "### T2": entry("b", "BLOCKED")},
        "block_reviews": [{"n": 0}, {"n": 1}, {"n": 2}],
        "earlier": {"blocks": {"gone": [entry("g", "CLEAR")]}},
    });
    assert_eq!(value(&dir), Some(want));
}

// Catches one tree's verdict on its own text of a block taking away the verdict on the text the other trees hold, and an old verdict on
// the same text standing beside the new.
#[test]
fn a_replaced_verdict_is_kept_where_it_is_on_another_text() {
    let (_root, dir) = world("earlier");
    let mut was = json!({});
    for (sha, verdict) in [
        ("a", "BLOCKED"),
        ("a", "CLEAR"),
        ("b", "BLOCKED"),
        ("b", "CLEAR"),
    ] {
        let now = json!({"blocks": {"D1": entry(sha, verdict)}});
        store(&dir, &was, &now).unwrap();
        was = now;
    }
    let record = value(&dir).unwrap();
    assert_eq!(record["blocks"]["D1"], entry("b", "CLEAR"));
    assert_eq!(earlier(&record, "blocks", "D1"), [entry("a", "CLEAR")]);
    store(
        &dir,
        &was,
        &json!({"blocks": {"D1": entry("a", "BLOCKED")}}),
    )
    .unwrap();
    let record = value(&dir).unwrap();
    assert_eq!(earlier(&record, "blocks", "D1"), [entry("b", "CLEAR")]);
    assert!(earlier(&record, "tasks", "D1").is_empty());
}

// Catches a damaged record overwritten by the next verdict, every other one in it lost.
#[test]
fn a_record_that_is_no_json_is_refused_and_left() {
    let (_root, dir) = world("damaged");
    store(&dir, &json!({}), &json!({"feature": "451-x"})).unwrap();
    std::fs::write(path(&dir), "{").unwrap();
    let why = store(&dir, &json!({}), &json!({"tasks": {}})).unwrap_err();
    assert!(why.contains("not a JSON object"), "{why}");
    assert_eq!(text(&dir).as_deref(), Some("{"));
}

// Catches a verdict that could not be written passing as recorded.
#[test]
fn a_record_that_cannot_be_written_says_so() {
    let (root, dir) = world("unwritten");
    std::fs::write(root.join(".git").join(DIR), "a file").unwrap();
    assert!(store(&dir, &json!({}), &json!({})).is_err());
    std::fs::remove_file(root.join(".git").join(DIR)).unwrap();
    std::fs::create_dir_all(path(&dir).with_extension("tmp")).unwrap();
    assert!(store(&dir, &json!({}), &json!({})).is_err());
}

// Catches a scratch directory of no repository refused its record.
#[test]
fn outside_a_repository_the_file_beside_the_plan_is_the_record() {
    let (root, dir) = world("bare");
    std::fs::remove_dir_all(root.join(".git")).unwrap();
    store(&dir, &json!({}), &json!({"feature": "451-x"})).unwrap();
    assert!(dir.join(FILE).is_file());
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(store(&dir, &json!({}), &json!({})).is_err());
}
