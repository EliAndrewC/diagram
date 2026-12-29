use std::path::PathBuf;

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::*;

// A repository with one feature directory, `specs/open/features/451-x`, and that directory.
fn world(name: &str) -> (TempDir, PathBuf) {
    let root = TempDir::new(&format!("review-record-{name}"));
    let dir = root.join("specs/open/features/451-x");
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
    let other = root.join("b1/specs/open/features/451-x");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(root.join("b1/.git"), format!("gitdir: {}\n", own.display())).unwrap();
    assert_eq!(value(&dir), None);
    let now = json!({"feature": "451-x", "blocks": {"### T1": entry("a", "CLEAR")}});
    store(&dir, &json!({}), &now).unwrap();
    assert_eq!(value(&other), Some(now));
    assert!(!dir.join(FILE).exists());
    assert!(root.join(".git/karo-plan-reviews/451-x.json").is_file());
}

// Catches a checked-in record of before still read, or carried into the first verdict recorded outside git.
#[test]
fn a_checked_in_record_is_not_read() {
    let (_root, dir) = world("seed");
    let was = json!({"tasks": {"T1": {"section_sha256": "a", "verdict": "CLEAR"}}});
    std::fs::write(dir.join(FILE), was.to_string()).unwrap();
    assert_eq!(value(&dir), None);
    let now = json!({"tasks": {"T2": {"section_sha256": "b", "verdict": "BLOCKED"}}});
    store(&dir, &json!({}), &now).unwrap();
    assert_eq!(value(&dir), Some(now));
}

// Catches the later of two builders, each having read the record before the other wrote, writing the other's verdict away.
#[test]
fn two_writers_who_read_the_same_record_both_stand() {
    let (_root, dir) = world("two");
    let read = json!({"blocks": {"gone": entry("g", "CLEAR")}, "plan_text": "x", "block_reviews": [{"n": 0}], "rule_rounds": [{"n": 5}]});
    store(&dir, &json!({}), &read).unwrap();
    let mut one = read.clone();
    one["blocks"]["### T1"] = entry("a", "CLEAR");
    one["block_reviews"] = json!([{"n": 0}, {"n": 1}]);
    one["rule_rounds"] = json!([{"n": 5}, {"n": 6}]);
    let two =
        json!({"blocks": {"### T2": entry("b", "BLOCKED")}, "block_reviews": [{"n": 0}, {"n": 2}]});
    store(&dir, &read, &one).unwrap();
    store(&dir, &read, &two).unwrap();
    let want = json!({
        "blocks": {"### T1": entry("a", "CLEAR"), "### T2": entry("b", "BLOCKED")},
        "block_reviews": [{"n": 0}, {"n": 1}, {"n": 2}],
        "rule_rounds": [{"n": 5}, {"n": 6}],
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

// Catches a verdict its review records again on the same text counted as a second round, and another review of that text, or the same
// one's of an edited text, taking the place of the round before.
#[test]
fn a_round_its_review_records_again_on_the_same_text_replaces_the_one_before() {
    let (_root, dir) = world("again");
    let row = |n: u64, by: &str, text: &str| json!({"n": n, "reviewer": by, "text_sha256": text});
    let mut want = vec![json!({"n": 0})];
    for (new, at) in [
        (row(1, "a", "x"), 1),
        (row(2, "b", "x"), 2),
        (row(3, "a", "x"), 1),
        (row(4, "a", "y"), 3),
        (json!({"n": 0}), 4),
    ] {
        let was = value(&dir).unwrap_or(json!({"block_reviews": []}));
        let mut now = was.clone();
        let rows = now["block_reviews"].as_array_mut().unwrap();
        if rows.is_empty() {
            rows.push(json!({"n": 0}));
        }
        rows.push(new.clone());
        store(&dir, &was, &now).unwrap();
        if at < want.len() {
            want[at] = new;
        } else {
            want.push(new);
        }
        assert_eq!(value(&dir).unwrap()["block_reviews"], json!(want));
    }
}

// Would catch a round of a plan review, or of another task's rule, counted against the review of a rule alone; a verdict recorded twice
// counted twice; and the rounds before the arbiter's accept counted on.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped.
#[test]
fn the_rounds_of_a_rule_judged_alone_count_from_the_arbiter_s_accept() {
    let row = |task: &str, sha: &str, day: &str| json!({"task": task, "by": "spec-fidelity", "answers_sha256": sha, "reviewed": day, "blocked": ["Attempts"], ALONE: true});
    let planned =
        json!({"task": "T1", "by": "spec-fidelity", "answers_sha256": "c", "blocked": []});
    let mut rows = vec![
        row("T1", "a", "1"),
        row("T1", "a", "2"),
        row("T2", "a", "2"),
        planned,
        row("T1", "b", "2"),
    ];
    let count = |rows: &[Value]| alone_rounds(&json!({RULE_ROUNDS: rows}), "T1").len();
    assert_eq!(count(&rows), 2);
    rows.push(json!({"task": "T1", "by": ARBITER}));
    assert_eq!(count(&rows), 0);
    rows.push(row("T1", "b", "3"));
    assert_eq!(count(&rows), 1);
    assert!(alone_rounds(&json!({}), "T1").is_empty());
}
