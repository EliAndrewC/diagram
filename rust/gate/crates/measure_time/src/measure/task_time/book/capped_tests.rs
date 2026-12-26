use std::collections::HashMap;
use std::rc::Rc;

use serde_json::json;

use super::super::super::super::events::{or_s, ts};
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

// The session's run from 00:10 to 00:50 and its turns stay its own, though the cap's stop came at 00:30. Its stop at 01:00 waits on the
// cap until the raise at 03:00, and then on the GM until his prompt at 05:00. Three lines must change nothing: another account's raise at
// 01:30, the cap set again to the same value at 02:00, and another session's stop. Without the cap's lines all four minutes are the GM's.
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
    let commands = HashMap::from([("b1".into(), "cargo test -p x".into())]);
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
        ts(&or_s(a, "t"))
            .unwrap()
            .total_cmp(&ts(&or_s(b, "t")).unwrap())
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

// A stop's window ends at the first raise for its account, where a line that names no account counts for any. Without a raise it ends
// with the week, and a stop later than that has no window.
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

// Inside a window a wait is booked to the cap, and so is a piece of a batch's span, under no task. The session's own run is kept, and
// another actor's segments are not touched.
#[test]
fn a_wait_and_a_tier_piece_inside_the_window_are_booked_to_the_cap_under_no_task() {
    use super::super::{Seg, What};
    let seg = |t0: f64, t1: f64, task: &str, what: What| Seg {
        t0,
        t1,
        key: ("471".to_owned(), task.to_owned()).into(),
        who: "s:s".into(),
        what,
    };
    let windows = vec![("s".to_owned(), 10.0, 20.0)];
    let segs = vec![
        seg(0.0, 15.0, "T1", What::Wait(Rc::default(), "x".into())),
        seg(12.0, 18.0, "second tier: T2", What::Own("idle".into())),
        seg(12.0, 18.0, "T3", What::Run(0)),
    ];
    let got = super::split(segs.clone(), "s:s", &windows);
    let soft = |s: &Seg| matches!(&s.what, What::Wait(_, c) if **c == *SOFT_CAP);
    assert_eq!(got.len(), 4, "{got:?}");
    assert!(!soft(&got[0]) && got[0].t1 <= 10.0, "{got:?}");
    assert!(soft(&got[1]) && got[1].key.1 == "T1");
    assert!(soft(&got[2]) && got[2].key.1 == "-");
    assert_eq!(got[3], segs[2]);
    assert_eq!(super::split(segs.clone(), "a:x", &windows), segs);
    assert_eq!(super::split(segs.clone(), "s:other", &windows), segs);
}

// A cap switched off after the stop ends its window as a raise does; another account's does not.
#[test]
fn a_cap_switched_off_ends_the_stop() {
    let u = json!({"account": "u1"});
    let got = windows(&[
        cap("00:30", "s", "stop", 70, &u),
        cap(
            "01:00",
            "s",
            "cap",
            0,
            &json!({"account": "u2", "cap": "off"}),
        ),
        cap(
            "02:00",
            "s",
            "cap",
            0,
            &json!({"account": "u1", "cap": "off"}),
        ),
    ])
    .unwrap();
    let t = |m: &str| ts(&at(m)).unwrap();
    assert_eq!(got, [("s".to_owned(), t("00:30"), t("02:00"))]);
}
