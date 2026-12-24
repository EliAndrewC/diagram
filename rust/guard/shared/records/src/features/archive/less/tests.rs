use std::collections::BTreeMap;

use super::super::{INDEX, NOTE, PLAN_DONE, REVIEW, TASKS_DONE};
use super::less;

type Files = BTreeMap<String, String>;

fn files(of: &[(&str, &str)]) -> Files {
    of.iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

fn read(files: &Files) -> impl Fn(&str) -> Option<String> + '_ {
    |path| files.get(path).cloned()
}

const HEAD: &str = "# x - the ticked tasks\n\n";
const T04: &str = "- [x] T04 a\n\n";
const T06: &str = "- [x] T06 b\n      verify: DONE.\n";

#[test]
fn a_ticked_task_is_taken_out_and_the_rest_stands() {
    let gone = ["T06".to_owned()];
    let before = files(&[(TASKS_DONE, &format!("{HEAD}{T04}"))]);
    let after = files(&[
        (TASKS_DONE, &format!("{HEAD}{T04}{T06}")),
        (PLAN_DONE, "# p\n\n### T06 (b)\n\nsix\n"),
    ]);
    let got = less(&read(&before), &read(&after), &gone);
    assert_eq!(
        (got.tasks[0].block.as_str(), got.tasks[0].section.as_str()),
        (T06, "### T06 (b)\n\nsix\n")
    );
    let want = BTreeMap::from([
        (TASKS_DONE.to_owned(), before.get(TASKS_DONE).cloned()),
        (PLAN_DONE.to_owned(), None),
    ]);
    assert_eq!(got.files, want);
    // nothing ticked, nothing changed
    assert!(less(&read(&after), &read(&after), &[]).files.is_empty());
}

#[test]
fn an_amended_piece_and_one_not_ticked_here_stay() {
    let before = files(&[(TASKS_DONE, &format!("{HEAD}{T04}"))]);
    let after = files(&[(TASKS_DONE, &format!("{HEAD}- [x] T04 amended\n\n{T06}"))]);
    let got = less(&read(&before), &read(&after), &["T06".to_owned()]);
    assert_eq!(
        got.files[TASKS_DONE],
        Some(format!("{HEAD}- [x] T04 amended\n\n"))
    );
}

#[test]
fn a_new_part_goes_back_to_the_record_it_came_from() {
    let review = |tasks: &str, rows: &str| {
        format!("{{\n \"tasks\": {{{tasks}}},\n \"block_reviews\": [{rows}]\n}}\n")
    };
    let before = files(&[
        (TASKS_DONE, &format!("{HEAD}{T04}")),
        (REVIEW, &review("\"T04\": 1", "1")),
    ]);
    let index = r#"{"parts": {"tasks-done.md": ["tasks-done/001.md"], "plan-review.json": ["plan-review/001.json"]}}"#;
    let mut after = files(&[
        (INDEX, index),
        (NOTE, "note"),
        (
            "archive/tasks-done/001.md",
            &format!("# part\n\n{T04}{T06}"),
        ),
        (
            "archive/plan-review/001.json",
            r#"{"part": "x", "tasks": {"T04": 1}, "block_reviews": [1], "more": 2}"#,
        ),
        (
            REVIEW,
            "{\"tasks\": {}, \"block_reviews\": [], \"more\": 2}",
        ),
    ]);
    let got = less(&read(&before), &read(&after), &["T06".to_owned()]);
    assert_eq!(got.files[TASKS_DONE], before.get(TASKS_DONE).cloned());
    for gone in [
        INDEX,
        NOTE,
        "archive/tasks-done/001.md",
        "archive/plan-review/001.json",
    ] {
        assert_eq!(got.files[gone], None, "{gone}");
    }
    let live = got.files[REVIEW].clone().unwrap();
    let value: serde_json::Value = serde_json::from_str(&live).unwrap();
    assert_eq!(
        value,
        serde_json::json!({"tasks": {"T04": 1}, "block_reviews": [1], "more": 2})
    );
    // the cut put back says what the record said, so it keeps its bytes
    after.insert(REVIEW.to_owned(), "{\"block_reviews\": []}".to_owned());
    after.insert(
        "archive/plan-review/001.json".to_owned(),
        "{\"tasks\": {\"T04\": 1}, \"block_reviews\": [1]}".to_owned(),
    );
    let got = less(&read(&before), &read(&after), &["T06".to_owned()]);
    assert_eq!(got.files[REVIEW], before.get(REVIEW).cloned());
}
