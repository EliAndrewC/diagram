//! Feature 451 T522 (c): a landed task's counted lines listed, a pool tree's pre-warm booked by its own task.

use std::collections::HashMap;

use super::super::super::where_time::columns::ran::{Kind, Ran};
use super::super::super::where_time::columns::Runs;
use super::super::book::{book, World, PREWARM};
use super::listing;

fn ran(kind: Kind, step: &str, (t0, t1): (f64, f64), task: &str) -> Ran {
    Ran {
        kind,
        step: step.to_owned(),
        t0,
        t1,
        tree: "pool-a".to_owned(),
        make: "builder-checks".to_owned(),
        crates: "rust/guard".to_owned(),
        key: ("451-x".to_owned(), task.to_owned()),
        said: None,
    }
}

/// A pre-warm in the window is booked under its line's task, one outside it under none; the listing names each kind in start order.
#[test]
fn a_tasks_counted_lines_are_listed_by_start() {
    let runs = Runs {
        prewarm: vec![
            ran(Kind::Compile, "prewarm", (5.0, 5.5), "T1"),
            ran(Kind::Compile, "prewarm", (50.0, 60.0), "T1"),
        ],
        ..Runs::default()
    };
    let world = World {
        stream: &[],
        runs: &runs,
        commands: &HashMap::new(),
        agents: &[],
        pages: &[],
        window: (0.0, 20.0),
        batches: &[],
        carried: &HashMap::new(),
        lanes: &[],
    };
    let mut l = book(&world).unwrap();
    let key = ("451-x".to_owned(), "T1".to_owned());
    let booked = l.ran.get_mut(&key).unwrap();
    assert_eq!(booked.len(), 1);
    booked.push(ran(Kind::Coverage, "cover-run", (2.0, 3.0), "T1"));
    booked.push(ran(Kind::UnitTest, "test", (1.0, 2.0), "T1"));
    // cargo's word stands over the span (471 T12): a slow build that compiled nothing, a fast one that compiled
    let said = |t0: f64, t1: f64, n: bool| Ran {
        said: Some(n),
        ..ran(Kind::Compile, "build", (t0, t1), "T1")
    };
    booked.push(said(6.0, 15.0, false));
    booked.push(said(7.0, 7.2, true));
    let mut out = String::new();
    listing(&mut out, &l, &key);
    let rows: Vec<&str> = out.lines().filter(|r| r.starts_with("| 01-01")).collect();
    let want = [
        "| 01-01T00:00:01 | pool-a | builder-checks | test | rust/guard | 1.0 | unit-test run |",
        "| 01-01T00:00:02 | pool-a | builder-checks | cover-run | rust/guard | 1.0 | coverage run |",
        "| 01-01T00:00:05 | pool-a | builder-checks | prewarm | rust/guard | 0.5 | compile, under 1.0 s |",
        "| 01-01T00:00:06 | pool-a | builder-checks | build | rust/guard | 9.0 | compile, nothing compiled (cargo's count) |",
        "| 01-01T00:00:07 | pool-a | builder-checks | build | rust/guard | 0.2 | compile |",
    ];
    assert_eq!(rows, want);
    // a task with none lists nothing
    let mut none = String::new();
    listing(&mut none, &l, &("451-x".to_owned(), "T2".to_owned()));
    assert_eq!(none, "");
}

/// 471 T05: a pool tree's pre-warm seconds are a category of their own under the task that held the tree (its line's task, which
/// `held::retask` set from the pool's log), clipped to the window, as a page session's phases are - minutes, never blocking.
#[test]
fn a_pre_warm_is_booked_minutes_under_its_holder() {
    let runs = Runs {
        prewarm: vec![
            ran(Kind::Compile, "prewarm", (5.0, 7.5), "T1"),
            ran(Kind::Compile, "prewarm", (8.0, 30.0), "T1"),
            ran(Kind::Compile, "prewarm", (2.0, 4.0), "T2"),
            ran(Kind::Compile, "prewarm", (40.0, 50.0), "T3"),
        ],
        ..Runs::default()
    };
    let world = World {
        stream: &[],
        runs: &runs,
        commands: &HashMap::new(),
        agents: &[],
        pages: &[],
        window: (3.0, 20.0),
        batches: &[],
        carried: &HashMap::new(),
        lanes: &[],
    };
    let l = book(&world).unwrap();
    let cell = |task: &str| {
        let key = (
            ("451-x".to_owned(), task.to_owned()),
            PREWARM.to_owned(),
            String::new(),
        );
        l.cells.get(&key).map(|c| (c.min, c.block, c.fg))
    };
    // T1: 2.5 s and 12 s of its second clipped at 20; T2: 1 s inside the window; T3: none, after it
    assert_eq!(cell("T1"), Some((14.5, 0.0, 0.0)));
    assert_eq!(cell("T2"), Some((1.0, 0.0, 0.0)));
    assert_eq!(cell("T3"), None);
}
