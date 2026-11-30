//! A task of ANOTHER feature landed in a develop-to-main batch (461 T196): the landing's line lists it `<f>:T<n>` under the tier's own
//! feature (`464-develop-to-main-tier`), and the report's row reads its own feature from that, so its size, turns and tokens and its
//! minutes are found under the key every other line of it is booked to. Over 2026-11-29T08:46Z-16:46Z 13 of the T512 table's 41 rows
//! read +0 -0 and 0.0k though their commits stand on main (`dev/measurements/2026-11-29/461-t31-after/task-time-0846-1646.txt`).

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
    }];
    let sizes = of_commits(
        &commits,
        std::slice::from_ref(&own),
        std::path::Path::new("/nonexistent"),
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
