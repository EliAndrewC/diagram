// The second tier's lines sum to its total: a batch none of whose attempts is in the window, its time booked inside it from its carries
// on, and the correctness tier's checks each have a line of their own.

use super::super::super::events::ts;
use super::super::book::tier::{Attempt, CHECK_TIER, TIER};
use super::super::book::{Batch, Cell, Key, Ledger, Pick};
use super::super::Sides;
use super::{errors, second_tier, side_table};

fn at(hm: &str) -> f64 {
    ts(&format!("2026-11-26T{hm}:00Z")).unwrap()
}

fn batch(tasks: &[&str], t0: &str, t1: &str) -> Batch {
    Batch {
        feature: "451-x".to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        attempts: vec![Attempt {
            t0: at(t0),
            t1: at(t1),
            landed: true,
            gate: 60.0,
            open: false,
            gates: Vec::new(),
            tree: String::new(),
        }],
        carried: Vec::new(),
    }
}

fn put(l: &mut Ledger, k: &Key, min: f64, block: f64) {
    l.cells.insert(
        (k.clone(), "tests".to_owned(), String::new()),
        Cell {
            min,
            block,
            fg: 0.0,
        },
    );
}

#[test]
fn every_key_of_the_tier_with_time_in_the_window_has_a_line() {
    // the window 17:00 to 18:58; T1 landed inside it, T104 T159 carried inside it and landed at 19:17
    let inside = batch(&["T1"], "17:30", "17:40");
    let after = batch(&["T104", "T159"], "19:10", "19:17");
    let mut l = Ledger::default();
    put(&mut l, &inside.key(), 600.0, 300.0);
    put(&mut l, &after.key(), 210.0, 192.0);
    put(&mut l, &("-".to_owned(), CHECK_TIER.to_owned()), 120.0, 0.0);
    // another feature's batch the window's batches do not hold
    put(
        &mut l,
        &("462-y".to_owned(), format!("{TIER}T7")),
        60.0,
        6.0,
    );
    let mut out = String::new();
    second_tier(
        &mut out,
        &l,
        &[inside, after],
        (at("17:00"), at("18:58")),
        &Sides::default(),
    );
    for row in [
        "| 451-x T1 | 17:40 | 1 | 0 | 1.0 | ",
        "| 451-x T104 T159 (no attempt in the window: its carries, or its repairs, inside it) | 19:17 | - | - | - | - | 3.5 | 3.2 |\n",
        &format!("| {CHECK_TIER} | - | - | - | - | - | 2.0 | 0.0 |\n"),
        "| 462-y T7 | - | - | - | - | - | 1.0 | 0.1 |\n",
    ] {
        assert!(out.contains(row), "{row} in {out}");
    }
}

// What holds the work up comes first, however many minutes ran beside it.
#[test]
fn rows_go_by_blocking_and_then_by_minutes() {
    let mut l = Ledger::default();
    let k = ("451".to_owned(), "T1".to_owned());
    for (cat, min, block) in [
        ("beside", 900.0, 0.0),
        ("idle", 950.0, 0.0),
        ("held", 60.0, 30.0),
    ] {
        let cell = Cell {
            min,
            block,
            fg: 0.0,
        };
        l.cells
            .insert((k.clone(), cat.to_owned(), format!("make {cat}")), cell);
    }
    let names =
        |rows: Vec<(String, Cell)>| -> Vec<String> { rows.into_iter().map(|r| r.0).collect() };
    let want = ["held", "idle", "beside"];
    assert_eq!(names(super::folded(&l, &|_, _| true)), want);
    let (cats, targets) = super::super::sums(&l, Pick::Where(&|_| true));
    assert_eq!(names(cats), want);
    let targets: Vec<String> = targets.into_iter().map(|t| t.0).collect();
    assert_eq!(targets, want.map(|c| format!("make {c}")));
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
// Would catch an error taken over cells and not over tasks, and a task with none of the category left out of it.
#[test]
fn a_category_s_share_has_its_error_over_the_tasks() {
    let mut l = Ledger::default();
    let key = |t: &str| ("451-x".to_owned(), t.to_owned());
    // of 100 s each: T1 has 20 of tests, T2 none
    put(&mut l, &key("T1"), 20.0, 0.0);
    for (task, target, min) in [("T1", "a", 50.0), ("T1", "b", 30.0), ("T2", "a", 100.0)] {
        let cell = Cell {
            min,
            block: 0.0,
            fg: 0.0,
        };
        l.cells
            .insert((key(task), "git".to_owned(), target.to_owned()), cell);
    }
    let of = Cell {
        min: 200.0,
        block: 0.0,
        fg: 0.0,
    };
    let row = |min: f64| Cell {
        min,
        block: 0.0,
        fg: 0.0,
    };
    let rows = [
        ("git".to_owned(), row(180.0)),
        ("tests".to_owned(), row(20.0)),
    ];
    let mut out = String::new();
    let error = errors(&l, &|_, _| true);
    side_table(&mut out, "x", (&rows, of, &*error), "x");
    let want =
        "| git | 3.0 | 90.0% ± 10.00 | 0.0 | - |\n| tests | 0.3 | 10.0% ± 10.00 | 0.0 | - |\n";
    assert!(out.ends_with(want), "{out}");
}
