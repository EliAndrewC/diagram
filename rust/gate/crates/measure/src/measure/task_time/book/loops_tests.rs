//! 471 T03: a builder's background wait loop the session's Stop names in flight blocks nothing once its builder has reported, and
//! every wait-loop run that blocked a task, or sat in a wait past its builder's report, is listed with its starter and span.

use std::collections::HashMap;

use serde_json::json;

use super::super::super::events::{fixed, ts, Event};
use super::loops::{table, Loop};
use super::tests::{at, booked_to, line, post, pre};
use super::*;

/// The session dispatches builder B (T1), which starts a background wait loop at 00:21 (to 05:00) and stops at `b_stop`; the session
/// then dispatches builder D (T2) and from 01:00 waits with both the loop and D in flight; D stops at 02:00, the session is woken at
/// 02:05.
fn day(b_stop: &str) -> (Vec<Event>, Vec<Event>, HashMap<String, String>) {
    let none = json!({});
    let t2 = json!({"task": "T2"});
    let mut stream = vec![
        line(&json!({"t": at("00:00"), "sid": "s", "ev": "UserPromptSubmit"})),
        pre("00:10", "Agent", "a1", "", &none),
        post("00:11", "Agent", "a1", "", &json!({"aid": "B"})),
        line(
            &json!({"t": at("00:11"), "sid": "s", "ev": "SubagentStart", "aid": "B", "agent": "general-purpose"}),
        ),
        pre("00:20", "Bash", "b1", "B", &none),
        post("00:21", "Bash", "b1", "B", &json!({"bg": "x1"})),
        line(
            &json!({"t": at(b_stop), "sid": "s", "ev": "SubagentStop", "aid": "B", "agent": "general-purpose"}),
        ),
        pre("00:50", "Agent", "a2", "", &t2),
        post(
            "00:51",
            "Agent",
            "a2",
            "",
            &json!({"aid": "D", "task": "T2"}),
        ),
        line(
            &json!({"t": at("00:51"), "sid": "s", "ev": "SubagentStart", "aid": "D", "agent": "general-purpose", "task": "T2"}),
        ),
        line(
            &json!({"t": at("01:00"), "sid": "s", "ev": "Stop", "inflight": [{"id": "x1", "type": "shell"}, {"id": "D", "type": "subagent"}]}),
        ),
        pre("01:10", "Read", "r1", "D", &t2),
        post("01:11", "Read", "r1", "D", &t2),
        line(
            &json!({"t": at("02:00"), "sid": "s", "ev": "SubagentStop", "aid": "D", "agent": "general-purpose", "task": "T2"}),
        ),
        line(&json!({"t": at("02:05"), "sid": "s", "ev": "UserPromptSubmit", "gm": false})),
        line(&json!({"t": at("02:10"), "sid": "s", "ev": "Stop", "inflight": []})),
    ];
    stream.sort_by(|a, b| {
        ts(a["t"].as_str().unwrap())
            .unwrap()
            .total_cmp(&ts(b["t"].as_str().unwrap()).unwrap())
    });
    let aside = vec![line(
        &json!({"t": at("05:00"), "sid": "s", "ev": "BgEnd", "id": "b1"}),
    )];
    let commands = HashMap::from([(
        "b1".to_owned(),
        "until [ -s /tmp/x ]; do sleep 5; done".to_owned(),
    )]);
    (stream, aside, commands)
}

fn key(t: &str) -> Key {
    ("451-x".to_owned(), t.to_owned())
}

fn wait_block(l: &Ledger, k: &Key) -> f64 {
    l.cells
        .iter()
        .filter(|((x, cat, _), _)| x == k && cat == program::WAIT)
        .map(|(_, c)| c.block)
        .sum()
}

/// B reported at 00:40: its loop, in flight in the session's wait from 01:00, blocks nothing - the old booking gave T1 the wait's 65 s
/// as a wait loop because the loop ended last - and D blocks T2 to its stop.
#[test]
fn a_reported_builders_wait_loop_blocks_nothing_and_is_listed_leftover() {
    let (stream, aside, commands) = day("00:40");
    let l = booked_to(
        &stream,
        &aside,
        &commands,
        &[],
        (&at("00:00"), &at("02:10")),
    );
    assert!(wait_block(&l, &key("T1")).abs() < 1e-9);
    let any_wait: f64 = l
        .cells
        .iter()
        .filter(|((_, cat, _), _)| cat == program::WAIT)
        .map(|(_, c)| c.block)
        .sum();
    assert!(any_wait.abs() < 1e-9);
    let d: f64 = l
        .cells
        .iter()
        .filter(|((k, _, _), _)| *k == key("T2"))
        .map(|(_, c)| c.block)
        .sum();
    assert!(d >= 60.0, "D blocks T2 01:00 to 02:00: {d}");
    let row = &l.loops["b1"];
    assert_eq!(
        *row,
        Loop {
            by: "B".to_owned(),
            // its run from the call to the window's end: its end line is past it
            span: (ts(&at("00:20")).unwrap(), ts(&at("02:10")).unwrap()),
            reported: Some(ts(&at("00:40")).unwrap()),
            blocked: Vec::new(),
            leftover: 65.0,
        }
    );
    let mut out = String::new();
    table(&mut out, &l);
    let row = "| b1 | B | 10:00-10:02 | 10:00 | - | 1.1 | leftover |\n";
    assert!(out.contains(row), "{out}");
}

/// B still working to 03:00: its loop is its own wait in flight, so it blocks the waiter's task as before - listed held.
#[test]
fn a_working_builders_wait_loop_blocks_its_waiters_task_and_is_listed_held() {
    let (stream, aside, commands) = day("03:00");
    let l = booked_to(
        &stream,
        &aside,
        &commands,
        &[],
        (&at("00:00"), &at("02:10")),
    );
    // the session's 65 s wait from 01:00 at least, every second of it listed against T1
    let held = wait_block(&l, &key("T1"));
    assert!(held >= 65.0, "{held}");
    let row = &l.loops["b1"];
    assert_eq!(row.blocked, vec![(key("T1"), held)]);
    assert!(row.leftover.abs() < 1e-9);
    let mut out = String::new();
    table(&mut out, &l);
    let row = format!("| 451-x T1 {} | 0.0 | held |\n", fixed(held / 60.0, 1));
    assert!(out.contains(&row), "{out}");
}

/// No loop: the section says so; a loop that blocked, then sat past its report, reads both.
#[test]
fn the_section_reads_none_and_both() {
    let mut out = String::new();
    table(&mut out, &Ledger::default());
    assert!(out
        .ends_with("No wait loop blocked a task or sat in a wait past its builder's report.\n\n"));
    let mut l = Ledger::default();
    l.loops.insert(
        "b9".to_owned(),
        Loop {
            by: "s:s".to_owned(),
            span: (0.0, 60.0),
            reported: None,
            blocked: vec![(key("T4"), 30.0)],
            leftover: 6.0,
        },
    );
    l.loops.insert("b8".to_owned(), Loop::default());
    // a second listed loop, started first, sorts before it (lane-74's fix-up r118)
    let first = Loop {
        by: "s:s".to_owned(),
        leftover: 60.0,
        ..Loop::default()
    };
    l.loops.insert("b7".to_owned(), first);
    let mut out = String::new();
    table(&mut out, &l);
    let row = "| 451-x T4 0.5 | 0.1 | held, then leftover |\n";
    assert!(out.contains(row), "{out}");
    assert!(!out.contains("| b8 |"));
    let order = out.find("| b7 |") < out.find("| b9 |");
    assert!(order, "{out}");
}
