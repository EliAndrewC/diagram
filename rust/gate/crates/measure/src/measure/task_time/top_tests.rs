//! 471 T04: the second tier's lines sum to its total - a batch none of whose attempts is in the window, its time booked inside it
//! from its carries on, and the correctness tier's checks each a line of their own.

use super::super::super::events::ts;
use super::super::book::tier::{Attempt, CHECK_TIER, TIER};
use super::super::book::{Batch, Cell, Key, Ledger};
use super::super::Sides;
use super::second_tier;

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
