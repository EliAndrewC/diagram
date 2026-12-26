// A landed task's counted lines listed.

use std::collections::HashMap;

use super::super::super::where_time::columns::ran::{Kind, Ran};
use super::super::super::where_time::columns::Runs;
use super::super::book::{book, World};
use super::listing;

fn ran(kind: Kind, step: &str, (t0, t1): (f64, f64), task: &str) -> Ran {
    Ran {
        kind,
        step: step.into(),
        t0,
        t1,
        tree: "pool-a".into(),
        make: "builder-checks".into(),
        crates: "rust/guard".into(),
        key: ("451-x".into(), task.into()),
        said: None,
        waited: 0.0,
    }
}

// The listing names each kind in start order.
// Asserts GATE_TIME_ATTRIBUTED.compile_by_crate.
#[test]
fn a_tasks_counted_lines_are_listed_by_start() {
    let runs = Runs::default();
    let world = World {
        stream: (&[]).into(),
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
    let booked = l.ran.entry(key.clone()).or_default();
    booked.push(ran(Kind::Compile, "lint", (5.0, 5.5), "T1").into());
    booked.push(ran(Kind::Coverage, "cover-run", (2.0, 3.0), "T1").into());
    booked.push(ran(Kind::UnitTest, "test", (1.0, 2.0), "T1").into());
    // cargo's word stands over the span: a slow build that compiled nothing, a fast one that compiled
    let said = |t0: f64, t1: f64, n: bool| Ran {
        said: Some(n),
        ..ran(Kind::Compile, "build", (t0, t1), "T1")
    };
    // two of its nine seconds waited on a build slot
    let waited = Ran {
        waited: 2.0,
        ..said(6.0, 15.0, false)
    };
    booked.push(waited.into());
    booked.push(said(7.0, 7.2, true).into());
    let mut out = String::new();
    listing(&mut out, &l, &key);
    let rows: Vec<&str> = out.lines().filter(|r| r.starts_with("| 01-01")).collect();
    let want = [
        "| 01-01T00:00:01 | pool-a | builder-checks | test | rust/guard | 1.0 | unit-test run |",
        "| 01-01T00:00:02 | pool-a | builder-checks | cover-run | rust/guard | 1.0 | coverage run |",
        "| 01-01T00:00:05 | pool-a | builder-checks | lint | rust/guard | 0.5 | compile, under 1.0 s |",
        "| 01-01T00:00:06 | pool-a | builder-checks | build | rust/guard | 7.0 | compile, nothing compiled (cargo's count) |",
        "| 01-01T00:00:07 | pool-a | builder-checks | build | rust/guard | 0.2 | compile |",
    ];
    assert_eq!(rows, want);
    // a task with none lists nothing
    let mut none = String::new();
    listing(&mut none, &l, &("451-x".to_owned(), "T2".to_owned()));
    assert_eq!(none, "");
}
