//! Feature 470 T77: the window's `coordinator-wake` lines read as one line of wakes by kind, each with median and mean turns and
//! calls a wake.

use serde_json::json;

use super::super::super::events::{ts, Event};
use super::{line, of, Kind};

fn wake(hms: &str, src: &str, kind: &str, turns: u64, calls: u64) -> Event {
    let t = format!("2026-12-02T{hms}Z");
    json!({"t": t, "ev": "Phase", "src": src, "step": kind, "t0": t, "turns": turns, "calls": calls})
        .as_object()
        .unwrap()
        .clone()
}

fn window() -> (f64, f64) {
    (
        ts("2026-12-02T10:00:00Z").unwrap(),
        ts("2026-12-02T11:00:00Z").unwrap(),
    )
}

#[test]
fn wakes_are_grouped_by_kind_most_first_and_held_to_the_window() {
    let aside = vec![
        wake("10:05:00", "coordinator-wake", "gm", 3, 4),
        wake("10:10:00", "coordinator-wake", "task-notification", 1, 1),
        wake("10:20:00", "coordinator-wake", "task-notification", 2, 3),
        wake("10:30:00", "coordinator-wake", "compact", 5, 5),
        wake("10:40:00", "soft-cap", "stop", 9, 9),
        wake("09:59:59", "coordinator-wake", "gm", 9, 9),
        wake("11:00:01", "coordinator-wake", "gm", 9, 9),
    ];
    let w = of(&aside, window()).unwrap();
    let kinds: Vec<&str> = w.iter().map(|k| k.kind.as_str()).collect();
    assert_eq!(kinds, ["task-notification", "compact", "gm"]);
    assert_eq!(w[0].turns, [1.0, 2.0]);
    assert_eq!(w[0].calls, [1.0, 3.0]);
}

#[test]
fn a_line_with_no_counts_reads_zero_and_a_bad_stamp_is_raised() {
    let mut e = wake("10:05:00", "coordinator-wake", "stop", 0, 0);
    e.remove("turns");
    e.remove("calls");
    let w = of(&[e], window()).unwrap();
    assert_eq!(
        w,
        [Kind {
            kind: "stop".into(),
            turns: vec![0.0],
            calls: vec![0.0]
        }]
    );
    let mut bad = wake("10:05:00", "coordinator-wake", "gm", 1, 1);
    bad.insert("t".into(), json!("not a time"));
    assert!(of(&[bad], window()).is_err());
}

#[test]
fn the_line_says_each_kind_and_all_and_nothing_for_an_empty_window() {
    let mut out = String::new();
    line(&mut out, &Vec::new());
    assert_eq!(out, "");
    let w = of(
        &[wake("10:05:00", "coordinator-wake", "gm", 3, 4)],
        window(),
    )
    .unwrap();
    line(&mut out, &w);
    assert_eq!(
        out,
        "\nThe coordinator's calls per wake (470 T77, from 470 T60's lines): 1 wake - gm 1 (turns median 3.0, mean 3.0; calls \
         median 4.0, mean 4.0); all (turns median 3.0, mean 3.0; calls median 4.0, mean 4.0).\n"
    );
}
