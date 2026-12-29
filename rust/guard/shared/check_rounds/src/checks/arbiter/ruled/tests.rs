// The tasks a ruling is about, by its trigger, else its question, a moved task by its new id.

use serde_json::{json, Value};

use super::ruled_tasks;
use karo_records::features::moved::MAP;

// What `trigger`, its row in feature 490 given `more`, is about.
fn about(trigger: &str, more: &Value) -> Vec<String> {
    let root = karo_os::tempdir::TempDir::new("ruled-tasks");
    let map = root.path().join(MAP);
    std::fs::create_dir_all(map.parent().unwrap()).unwrap();
    std::fs::write(
        &map,
        "485 T24\t490 T7\t2026-12-18\n485 T9\t495 T1\t2026-12-18\n",
    )
    .unwrap();
    let mut row = json!({"trigger": trigger, "fix": "open", "tooling_fix": "x"});
    for (k, v) in more.as_object().into_iter().flatten() {
        row[k] = v.clone();
    }
    let done = json!({"fix_of": "ask:other", "status": "done"});
    let rows = format!("{row}\nnot json\n{done}\n");
    ruled_tasks(root.path(), "490", &rows, trigger)
}

#[test]
fn a_ruling_is_about_the_tasks_its_trigger_names_else_its_question_s_first() {
    let none = json!({});
    assert_eq!(about("ask:t92-baseline-row", &none), ["T92"]);
    assert_eq!(about("ask:490-lane-T082-T94b", &none), ["T82", "T94b"]);
    assert_eq!(
        about("round:spec-fidelity|plan:490-x#T24@3", &none),
        ["T24"]
    );
    assert_eq!(about("ask:s2-its-review", &none), ["S2"]);
    let asked = |q: &str| about("ask:report-over-size-bar", &json!({"asked": q}));
    assert_eq!(asked("490 T28's report is over, as 490 T8's was"), ["T28"]);
    assert_eq!(asked("T28's report is over"), ["T28"]);
    assert_eq!(asked("F490.T28's report is over"), ["T28"]);
    assert!(asked("F480.T28's report is over").is_empty());
    assert_eq!(asked("485 T24's report is over"), ["T7"]);
    // another feature's task, and none at all
    assert!(asked("485 T9's report is over").is_empty());
    assert!(asked("480 T28's report is over").is_empty());
    assert!(asked("the lane stands still").is_empty());
    assert!(about("ask:lane-551-dead-attempt", &none).is_empty());
}

#[test]
fn a_ruling_moved_with_its_task_is_about_the_task_s_new_id() {
    let moved = json!({"moved_from": {"feature": "485-procedures", "tasks": ["485 T24"]}});
    assert_eq!(about("ask:t24-procedure-close", &moved), ["T7"]);
    assert!(about("ask:t9-x", &moved).is_empty());
}

// A feature that moved is the active one still, by the name or the old path a tree or a session holds, and an ask finds it by its number.
#[test]
fn a_moved_feature_is_found_by_its_old_path_its_name_and_an_ask() {
    let d = karo_os::tempdir::TempDir::new("arbiter-moved");
    let now = d.join("specs/open/features/414-a");
    std::fs::create_dir_all(&now).unwrap();
    let pointer = karo_os::tooling_home::pointer(&d);
    std::fs::create_dir_all(pointer.parent().unwrap()).unwrap();
    std::fs::write(
        &pointer,
        r#"{"feature_directory": "specs/open/features/414-a"}"#,
    )
    .unwrap();
    let found =
        |trigger, own, named| crate::checks::arbiter::feature_dir_from(&d, trigger, own, named);
    assert_eq!(found("ask:414-q", "", ""), Some(now.clone()));
    assert_eq!(
        found("", "specs/open/features/414-a/", ""),
        Some(now.clone())
    );
    assert_eq!(found("", "", "414-a"), Some(now.clone()));
    assert_eq!(found("", "", ""), Some(now));
}
