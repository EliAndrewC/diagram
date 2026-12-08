//! A task of ANOTHER feature landed in a develop-to-main batch (461 T196): the landing's line lists it `<f>:T<n>` under the tier's own
//! feature (`464-develop-to-main-tier`), and the report's row reads its own feature from that, so its size, turns and tokens and its
//! minutes are found under the key every other line of it is booked to. Over 2026-11-29T08:46Z-16:46Z 13 of the T512 table's 41 rows
//! read +0 -0 and 0.0k though their commits stand on main (`docs/records/measurements/2026-11-29/461-t31-after/task-time-0846-1646.txt`).

use std::collections::HashMap;

use serde_json::{json, Value};

use super::super::events::{ts, Event};
use super::book::Batch;
use super::sized::{of_commits, Commit};
use super::{landed, top};

fn ev(v: &Value) -> Event {
    v.as_object().unwrap().clone()
}

/// The tier's landing at 12:14, listing a task of 462, one of its own and one of a feature no line of the window names.
fn aside(with_462: bool) -> Vec<Event> {
    let mut out = vec![ev(&json!({
        "t": "2026-11-29T12:14:00Z", "ev": "Phase", "src": "land", "step": "end", "landed": true,
        "feature": "464-develop-to-main-tier", "tasks": ["462:T581", "464:T05", "999:T1"]
    }))];
    if with_462 {
        out.push(ev(&json!({"t": "2026-11-29T11:00:00Z", "ev": "Phase", "src": "x", "step": "y", "feature": "462-claims-rewrite"})));
    }
    out
}

fn key(f: &str, t: &str) -> (String, String) {
    (f.to_owned(), t.to_owned())
}

#[test]
fn a_task_listed_by_its_own_feature_is_keyed_under_that_feature() {
    let window = (
        ts("2026-11-29T08:46:00Z").unwrap(),
        ts("2026-11-29T16:46:00Z").unwrap(),
    );
    let got: Vec<(String, String)> = landed(&aside(true), window, "")
        .unwrap()
        .into_iter()
        .map(|(_, k)| k)
        .collect();
    assert_eq!(
        got,
        [
            key("462-claims-rewrite", "T581"),
            key("464-develop-to-main-tier", "T05"),
            key("999", "T1")
        ]
    );
    // `--feature 462` keeps the task of 462 the tier landed, not the tier's own
    let only: Vec<(String, String)> = landed(&aside(true), window, "462")
        .unwrap()
        .into_iter()
        .map(|(_, k)| k)
        .collect();
    assert_eq!(only, [key("462-claims-rewrite", "T581")]);
    // no line of 462 in the window: its number alone
    let bare: Vec<(String, String)> = landed(&aside(false), window, "")
        .unwrap()
        .into_iter()
        .map(|(_, k)| k)
        .collect();
    assert_eq!(bare[0], key("462", "T581"));
}

#[test]
fn its_size_and_its_table_s_end_are_found_under_its_own_key() {
    let own = key("462-claims-rewrite", "T581");
    let commits = [Commit {
        subject: "462 T581: a fix".to_owned(),
        files: vec![("rust/a.rs".to_owned(), 7, 2)],
        ..Commit::default()
    }];
    let sizes = of_commits(
        &commits,
        std::slice::from_ref(&own),
        std::path::Path::new("/nonexistent"),
        &HashMap::new(),
    );
    assert_eq!((sizes[&own].code.add, sizes[&own].code.del), (7, 2));
    let b = Batch {
        feature: "464-develop-to-main-tier".to_owned(),
        tasks: vec!["462:T581".to_owned(), "T05".to_owned()],
        carried: vec![("462:T581".to_owned(), 100.0)],
        ..Batch::default()
    };
    assert_eq!(b.listed("462", "T581"), Some("462:T581"));
    assert_eq!(b.listed("464", "T05"), Some("T05"));
    assert_eq!(b.listed("464", "T581"), None);
    assert_eq!(
        top::end_of(std::slice::from_ref(&b), &own, 500.0).to_bits(),
        100.0_f64.to_bits()
    );
}

/// 461 T238: a hand-in's done commit whose subject names no task is read under its pool `done` row's feature and tasks - the five
/// rows of 464 that read +0 -0 over 2026-11-29T08:46Z-16:46Z after T196: T36 (`T36: ...`, 22ba0bc26a) and T34, T39, T47, T49 of the
/// close-out bundle (`464 close-out: ...`, 34dce83ba7). A fix-up's row (`repair_of`) and a commit no row names stay unread.
#[test]
fn a_done_commit_with_no_feature_in_its_subject_is_read_under_its_hand_in() {
    let f = "464-develop-to-main-tier";
    let rows: Vec<(String, String)> = ["T36", "T18", "T34", "T39", "T47", "T49"]
        .iter()
        .map(|t| key(f, t))
        .chain([key("461-landing-lane", "T189")])
        .collect();
    let (t36, close, fixup) = (
        "22ba0bc26a2ee895ce2d56bafd9f7017b37542f2",
        "34dce83ba7dd1d9662c2ca1ae89d505226c1a494",
        "223e5eb10a",
    );
    let pool = [
        json!({"utc": "2026-11-29T08:43:44Z", "event": "done", "tree": "/c/t269", "detail": "464 T36", "commit": t36}),
        json!({"utc": "2026-11-29T14:30:59Z", "event": "done", "tree": "/c/t269", "detail": "464 T18,T23,T26,T34,T39,T47,T49", "commit": close}),
        json!({"utc": "2026-11-29T15:13:38Z", "event": "done", "tree": "/c/t270", "detail": "464 464:T48,464:T18,461:T189", "commit": fixup, "repair_of": "r41"}),
        json!({"utc": "2026-11-29T15:14:00Z", "event": "release", "tree": "/c/t270", "detail": "464 T48"}),
    ]
    .iter()
    .map(Value::to_string)
    .collect::<Vec<_>>()
    .join("\n");
    let done = super::sized::handed_in(&[pool, "464 461:T189 no json".to_owned()]);
    assert_eq!(done.len(), 2, "{done:?}");
    let text = format!(
        "\u{1e}T36: the cross_tests figure test's bindings renamed\n{t36}\n\n9\t5\trust/x/cross_tests.rs\n\
         \u{1e}464 close-out: record that T18, T23, T26, T34, T39, T47 and T49 stand on main\n{close}\n\n13\t0\tdev/m/results.md\n\
         \u{1e}repair r41: lane-20's fix-up\n{fixup}\n\n4\t0\trust/y.rs\n\
         \u{1e}T7: no row names it\n{}\n\n1\t0\trust/z.rs\n",
        "0".repeat(40)
    );
    let commits = super::sized::parse(&text);
    assert_eq!(commits[0].sha, t36);
    let sizes = of_commits(&commits, &rows, std::path::Path::new("/nonexistent"), &done);
    let t = &sizes[&key(f, "T36")];
    assert_eq!((t.commits, t.test.add, t.test.del), (1, 9, 5));
    for id in ["T18", "T34", "T39", "T47", "T49"] {
        let s = &sizes[&key(f, id)];
        assert_eq!((s.commits, s.prose.add, s.shared.len()), (1, 13, 6), "{id}");
    }
    assert!(!sizes.contains_key(&key("461-landing-lane", "T189")));
    // a feature-prefixed task of a plain hand-in's row is read under its own feature
    let cross = super::sized::handed_in(&[
        json!({"event": "done", "detail": "464 461:T189,x", "commit": "ab"}).to_string(),
    ]);
    assert_eq!(cross["ab"], vec![("461".to_owned(), "T189".to_owned())]);
}
