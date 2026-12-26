// A warm builder's calls split among its briefs by the pool log's brief-to-hand-in spans: its first brief its own task, each later warm
// brief the reported builder's that wakes first after it, a landed task of a bundle preferred.

use std::collections::{HashMap, HashSet};

use serde_json::json;

use super::super::book::Key;
use super::super::turns::{self, Turns};
use super::{any, key_at, segments, Timed, Warm};
use crate::measure::events::{ts, Event, Word};
use crate::measure::where_time::columns::spent::Tok;
use crate::measure::where_time::columns::Agent;

const POOL: &str = r#"{"utc":"2026-11-29T01:00:00Z","event":"brief","tree":"/c/a","detail":"471 T1","reuse":"fresh"}
{"utc":"2026-11-29T01:05:00Z","event":"brief","tree":"/c/b","detail":"471 T9"}
{"utc":"2026-11-29T01:20:00Z","event":"done","tree":"/c/a","detail":"471 T1","commit":"a","handed_in":true}
{"utc":"2026-11-29T01:25:00Z","event":"done","tree":"/c/b","detail":"471 T9","commit":"b","handed_in":true}
{"utc":"2026-11-29T01:30:00Z","event":"brief","tree":"/c/a","detail":"471 T2,T3","reuse":"warm"}
{"utc":"2026-11-29T01:45:00Z","event":"done","tree":"/c/a","detail":"471 T2,T3","commit":"c","handed_in":false}
{"utc":"2026-11-29T01:50:00Z","event":"done","tree":"/c/a","detail":"471 T2,T3","commit":"c","handed_in":true}
{"utc":"2026-11-29T02:00:00Z","event":"brief","tree":"/c/c","detail":"471 T4","reuse":"warm"}
{"utc":"2026-11-29T02:10:00Z","event":"brief","tree":"/c/b","detail":"472 T7","reuse":"warm"}
not a line
"#;

fn at(utc: &str) -> f64 {
    ts(&format!("2026-11-29T{utc}Z")).unwrap()
}

fn tok(out: f64) -> Tok {
    Tok {
        out,
        ..Tok::default()
    }
}

fn key(f: &str, t: &str) -> Key {
    (f.to_owned(), t.to_owned())
}

fn agent(aid: &str, kind: &str, task: &str) -> Agent {
    Agent {
        aid: aid.to_owned(),
        kind: kind.to_owned(),
        task: task.to_owned(),
        ..Agent::default()
    }
}

// Builder A: T1, then (warm) the bundle T2,T3, then (warm) another feature's T7; builder B: T9, reported, and still calling at
// 01:40 but after A woke for the 01:30 brief; T4's warm brief no reported builder calls after; R a review agent, never split.
fn timed() -> Timed {
    let calls = |xs: &[(&str, f64)]| -> Vec<(f64, Tok, Word)> {
        xs.iter()
            .map(|(u, o)| (at(u), tok(*o), "m".into()))
            .collect()
    };
    HashMap::from([
        (
            "A".to_owned(),
            calls(&[
                ("01:01:00", 1.0),
                ("01:21:00", 2.0),
                ("01:30:10", 4.0),
                ("01:49:00", 8.0),
                ("02:15:00", 16.0),
            ]),
        ),
        (
            "B".to_owned(),
            calls(&[("01:06:00", 32.0), ("01:40:00", 64.0)]),
        ),
        ("R".to_owned(), calls(&[("01:35:00", 128.0)])),
    ])
}

fn agents() -> [Agent; 3] {
    [
        agent("A", "general-purpose", "T1"),
        agent("B", "general-purpose", "T9"),
        agent("R", "spec-fidelity", "T2"),
    ]
}

fn feature() -> HashMap<String, String> {
    ["A", "B", "R"]
        .iter()
        .map(|a| ((*a).to_owned(), "471-x".to_owned()))
        .collect()
}

#[test]
fn a_warm_builder_is_split_at_each_brief_it_woke_for() {
    let pools = [POOL.to_owned()];
    let landed = [key("471-x", "T1"), key("471-x", "T3")];
    let t = timed();
    let w = Warm {
        pools: &pools,
        timed: &t,
        landed: &landed,
    };
    let segs = segments(&w, &agents(), &feature());
    assert_eq!(
        segs,
        HashMap::from([(
            "A".to_owned(),
            vec![
                // the bundle under its landed task; the other feature's, not landed, under its number and first task
                (at("01:30:00"), key("471-x", "T3")),
                (at("02:10:00"), key("472", "T7")),
            ]
        )])
    );
    let base = key("471-x", "T1");
    assert_eq!(key_at(&segs["A"], at("01:21:00"), &base), base);
    assert_eq!(
        key_at(&segs["A"], at("01:49:00"), &base),
        key("471-x", "T3")
    );
}

#[test]
fn turns_books_each_warm_call_to_its_brief_and_the_window_keeps_them_all() {
    let pools = [POOL.to_owned()];
    let landed = [key("471-x", "T1"), key("471-x", "T3")];
    let t = timed();
    let stream: Vec<Event> = ["A", "B", "R"]
        .iter()
        .map(|a| {
            json!({"t": "x", "aid": a, "feature": "471-x"})
                .as_object()
                .unwrap()
                .clone()
                .into()
        })
        .collect();
    let calls: HashMap<String, usize> = t.iter().map(|(a, c)| (a.clone(), c.len())).collect();
    let tokens: HashMap<String, Tok> = t
        .iter()
        .map(|(a, c)| (a.clone(), c.iter().fold(Tok::default(), |s, x| s.plus(x.1))))
        .collect();
    let read = turns::Read {
        calls: &calls,
        tokens: &tokens,
        session: &HashMap::new(),
        models: &HashMap::new(),
        paged: &HashSet::new(),
        warm: Some(Warm {
            pools: &pools,
            timed: &t,
            landed: &landed,
        }),
    };
    let (got, _, (split, window)) = turns::of(&stream, &agents(), &read, (&HashMap::new(), 0.0));
    let b = |n: usize, out: f64| Turns {
        builders: n,
        builders_tok: tok(out),
        ..Turns::default()
    };
    assert_eq!(got[&key("471-x", "T1")], b(2, 3.0));
    assert_eq!(got[&key("471-x", "T3")], b(2, 12.0));
    assert_eq!(got[&key("472", "T7")], b(1, 16.0));
    assert_eq!(got[&key("471-x", "T9")], b(2, 96.0));
    assert_eq!(
        got[&key("471-x", "T2")],
        Turns {
            agents: 1,
            agents_tok: tok(128.0),
            ..Turns::default()
        }
    );
    assert_eq!(split[&key("471-x", "T3")].builders["m"], (2, tok(12.0)));
    assert_eq!(window.builders["m"], (5, tok(31.0)));
}

// No warm brief in the logs: nothing split, every builder under its own task.
#[test]
fn a_pool_log_with_no_warm_brief_splits_nothing() {
    let pools = [POOL.replace("warm", "fresh")];
    let t = timed();
    let w = Warm {
        pools: &pools,
        timed: &t,
        landed: &[],
    };
    assert!(segments(&w, &agents(), &feature()).is_empty());
    // so the report asks no agent's calls one by one, where a warm brief has it ask for them
    assert!(!any(&[POOL.replace("warm", "fresh")]) && any(&[POOL.to_owned()]));
}

// A builder with no call, no feature or no brief naming its task is no chain's root; a bundle brief none of whose tasks landed
// is booked under its first task.
#[test]
fn a_builder_with_no_first_brief_is_never_given_a_warm_one() {
    let pools = [POOL.to_owned()];
    let mut t = timed();
    t.remove("B");
    let mut f = feature();
    f.insert("C".to_owned(), "471-x".to_owned());
    let mut a = agents().to_vec();
    // no calls: B; no feature: D; no brief names its task: C
    a.push(agent("C", "general-purpose", "T99"));
    t.insert("C".to_owned(), vec![(at("01:31:00"), tok(1.0), "m".into())]);
    t.insert("D".to_owned(), vec![(at("01:31:00"), tok(1.0), "m".into())]);
    a.push(agent("D", "general-purpose", "T1"));
    let w = Warm {
        pools: &pools,
        timed: &t,
        landed: &[],
    };
    let segs = segments(&w, &a, &f);
    assert_eq!(
        segs["A"],
        vec![
            (at("01:30:00"), key("471-x", "T2")),
            (at("02:10:00"), key("472", "T7")),
        ]
    );
    assert_eq!(segs.len(), 1);
}

// A warm brief whose detail names no task is booked under its feature's number and `-`.
#[test]
fn a_warm_brief_naming_no_task_is_booked_under_a_dash() {
    let pool = r#"{"utc":"2026-11-29T01:00:00Z","event":"brief","tree":"/c/a","detail":"471 T1","reuse":"fresh"}
{"utc":"2026-11-29T01:20:00Z","event":"done","tree":"/c/a","detail":"471 T1","commit":"a","handed_in":true}
{"utc":"2026-11-29T01:30:00Z","event":"brief","tree":"/c/a","detail":"473","reuse":"warm"}
"#;
    let pools = [pool.to_owned()];
    let t = timed();
    let w = Warm {
        pools: &pools,
        timed: &t,
        landed: &[],
    };
    let segs = segments(&w, &agents(), &feature());
    assert_eq!(segs["A"], vec![(at("01:30:00"), key("473", "-"))]);
}
