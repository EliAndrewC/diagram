//! 471 T15: the main session's time from the soft cap's stop to its raise booked as waiting on the soft cap, its own work kept.

use std::collections::HashMap;

use serde_json::json;

use super::super::super::super::events::ts;
use super::super::super::SOFT_CAP;
use super::super::tests::{at, booked_to, by_cat, line, post, pre};
use super::windows;

fn cap(
    t: &str,
    sid: &str,
    step: &str,
    cap: u32,
    extra: &serde_json::Value,
) -> super::super::super::super::events::Event {
    let mut v = json!({"t": at(t), "sid": sid, "ev": "Phase", "src": "soft-cap", "step": step, "t0": at(t), "t1": at(t), "cap": cap});
    for (k, x) in extra.as_object().unwrap() {
        v[k] = x.clone();
    }
    line(&v)
}

/// The session's run at 00:10-00:50 and its turns stay its own though the cap's note came at 00:30; its stop from 01:00 waits on the
/// cap until the raise at 03:00 - not at 02:00, which set the cap again unraised, nor at another account's raise at 01:30, and another
/// session's stop moves nothing - then on the GM until his prompt at 05:00. Without the cap's lines the four minutes are all the GM's.
#[test]
fn the_time_from_the_soft_caps_stop_to_its_raise_is_waiting_on_the_soft_cap() {
    let none = json!({});
    let u = json!({"account": "u1"});
    let mut stream = vec![
        line(&json!({"t": at("00:00"), "sid": "s", "ev": "UserPromptSubmit", "gm": true})),
        pre("00:10", "Bash", "b1", "", &none),
        post("00:50", "Bash", "b1", "", &none),
        line(&json!({"t": at("01:00"), "sid": "s", "ev": "Stop", "inflight": []})),
        line(&json!({"t": at("05:00"), "sid": "s", "ev": "UserPromptSubmit", "gm": true})),
        pre("05:10", "Read", "r1", "", &none),
        post("05:11", "Read", "r1", "", &none),
        line(&json!({"t": at("06:00"), "sid": "s", "ev": "Stop", "inflight": []})),
    ];
    let commands = HashMap::from([("b1".to_owned(), "cargo test -p x".to_owned())]);
    let window = (at("00:00"), at("06:00"));
    let plain = by_cat(&booked_to(
        &stream,
        &[],
        &commands,
        &[],
        (&window.0, &window.1),
    ));
    assert!((plain["the GM"].1 - 240.0).abs() < 1e-9);
    assert!(!plain.contains_key(SOFT_CAP));
    stream.extend([
        cap("00:20", "s", "cap", 70, &u),
        cap("00:30", "s", "stop", 70, &u),
        cap("00:40", "o", "stop", 70, &u),
        cap("01:30", "s", "cap", 90, &json!({"account": "u2"})),
        cap("02:00", "s", "cap", 70, &u),
        cap("03:00", "s", "cap", 80, &u),
    ]);
    stream.sort_by(|a, b| {
        ts(a["t"].as_str().unwrap())
            .unwrap()
            .total_cmp(&ts(b["t"].as_str().unwrap()).unwrap())
    });
    let capped = by_cat(&booked_to(
        &stream,
        &[],
        &commands,
        &[],
        (&window.0, &window.1),
    ));
    assert_eq!(capped[SOFT_CAP], (0.0, 120.0, 0.0));
    assert!((capped["the GM"].1 - 120.0).abs() < 1e-9);
    for (cat, c) in &plain {
        if cat != "the GM" {
            assert_eq!(capped.get(cat), Some(c), "{cat}");
        }
    }
}

/// A stop's window: to the first raise of its account (a line naming no account raises any), else the week's end it names, else open;
/// a stop the week's end already passed is none.
#[test]
fn a_stops_window_ends_at_its_raise_else_its_weeks_end() {
    let end = ts(&at("04:00")).unwrap();
    let got = windows(&[
        cap(
            "00:30",
            "s",
            "stop",
            70,
            &json!({"account": "u1", "resets": end}),
        ),
        cap("00:40", "t", "stop", 70, &json!({})),
        cap("00:50", "s", "cap", 90, &json!({"account": "u2"})),
        cap("02:00", "s", "cap", 75, &json!({})),
        cap(
            "03:00",
            "s",
            "stop",
            75,
            &json!({"account": "u1", "resets": end}),
        ),
        cap("05:00", "s", "stop", 75, &json!({"resets": end})),
    ])
    .unwrap();
    let t = |m: &str| ts(&at(m)).unwrap();
    assert_eq!(
        got,
        [
            ("s".to_owned(), t("00:30"), t("02:00")),
            ("t".to_owned(), t("00:40"), t("00:50")),
            ("s".to_owned(), t("03:00"), end),
        ]
    );
}
