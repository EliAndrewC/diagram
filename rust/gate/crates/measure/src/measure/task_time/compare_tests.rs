//! `make measure-compare` (461 T210): the window's two ends, the side-by-side table, and the command over two clones' logs.

use super::super::events::ts;
use super::book::Cell;
use super::compare::{cli, render, window_of, Figures};
use super::cross::Cross;
use super::tests::{args, world};
use super::Sides;

fn cell(min: f64, block: f64) -> Cell {
    Cell {
        min,
        block,
        ..Cell::default()
    }
}

#[test]
fn a_window_is_two_ends_each_as_task_time_reads_it() {
    let now = ts("2026-11-29T12:00:00Z").unwrap();
    assert_eq!(
        window_of("48h..24h", now).unwrap(),
        (
            "2026-11-27T12:00:00Z".to_owned(),
            "2026-11-28T12:00:00Z".to_owned()
        )
    );
    assert_eq!(
        window_of("2026-11-29T01:00:00Z", now).unwrap(),
        ("2026-11-29T01:00:00Z".to_owned(), String::new())
    );
    assert_eq!(window_of("6h..", now).unwrap().1, "");
    assert!(window_of("..6h", now)
        .unwrap_err()
        .contains("names no start"));
    assert!(window_of("xh", now)
        .unwrap_err()
        .contains("<N>h or an ISO time"));
    assert!(window_of("6h..yh", now).is_err());
}

#[test]
fn the_table_sets_each_figure_beside_the_other_and_each_share_of_its_side() {
    let a = Figures {
        window: (0.0, 7200.0),
        landed: 4,
        sides: Sides {
            tasks: cell(6000.0, 1200.0),
            landings: cell(600.0, 300.0),
            ..Sides::default()
        },
        gm_block: 60.0,
        tasks: vec![
            ("tests".to_owned(), cell(3000.0, 600.0)),
            ("plan review: agents".to_owned(), cell(600.0, 300.0)),
        ],
        landings: vec![("a batch landing".to_owned(), cell(600.0, 300.0))],
        cross: Cross {
            both: 300.0,
            idle: 240.0,
            refused: 60.0,
            held: 14400.0,
            ran: vec![(4, true, 7200.0)],
            ..Cross::default()
        },
    };
    let b = Figures {
        window: (7200.0, 10800.0),
        landed: 1,
        sides: Sides {
            tasks: cell(600.0, 600.0),
            ..Sides::default()
        },
        tasks: vec![("tests".to_owned(), cell(600.0, 600.0))],
        ..Figures::default()
    };
    let out = render(&a, &b);
    for want in [
        "A: 1970-01-01T00:00:00Z to 1970-01-01T02:00:00Z UTC; B: 1970-01-01T02:00:00Z to 1970-01-01T03:00:00Z UTC",
        "| hours | 2.0 | 1.0 | -1.0 |",
        "| tasks landed | 4 | 1 | -3 |",
        "| pool trees held (time-weighted) | 2.00 | 0.00 | -2.00 |",
        "| pool tree-hours | 4.0 | 0.0 | -4.0 |",
        // no tree held in B: no rate, no difference
        "| tasks landed per pool tree-hour | 1.00 | - | - |",
        "| the tasks' side: blocking minutes | 20.0 | 10.0 | -10.0 |",
        "| a task waited on a landing (cross-blocking) minutes | 5.0 | 0.0 | -5.0 |",
        "| - of it a free tree during a landing | 4.0 | 0.0 | -4.0 |",
        "| - of it a handout refused uncarried | 1.0 | 0.0 | -1.0 |",
        "| the landings' side: blocking minutes | 5.0 | 0.0 | -5.0 |",
        "| waiting on the GM or the soft cap: blocking minutes | 1.0 | 0.0 | -1.0 |",
        "Builder places: A 4 for 120.0 min; B none read.",
        // B's tests are the whole of its side: the largest share leads, its change in points signed
        "| tests | 10.0 | 50.0% | 10.0 | 100.0% | +50.0 |\n| a task waited on a landing (cross-blocking) | 5.0 | 25.0% | 0.0 | 0.0% | -25.0 |\n| plan review: agents | 5.0 | 25.0% | 0.0 | 0.0% | -25.0 |",
        // B's landings' side booked nothing: its share is no number
        "| a batch landing | 5.0 | 100.0% | 0.0 | - | - |",
    ] {
        assert!(out.contains(want), "{want}\n---\n{out}");
    }
    let none = render(&Figures::default(), &Figures::default());
    let empty = none
        .matches("| (no blocking booked in either window) |")
        .count();
    assert_eq!(empty, 2, "{none}");
    assert!(none.contains("| tasks landed | 0 | 0 | 0 |"), "{none}");
    // a change that rounds to nothing carries no sign, either way
    let near = |x: f64| Figures {
        window: (0.0, x),
        ..Figures::default()
    };
    let flat = render(&near(3600.0), &near(3601.0));
    assert!(flat.contains("| hours | 1.0 | 1.0 | 0.0 |"), "{flat}");
    let flat = render(&near(3601.0), &near(3600.0));
    assert!(flat.contains("| hours | 1.0 | 1.0 | 0.0 |"), "{flat}");
}

#[test]
fn the_command_reads_each_window_as_task_time_does() {
    let (d, root) = world();
    let (projects, clones) = (d.join("home"), d.join("clones"));
    let now = ts("2026-11-25T10:30:00Z").unwrap();
    let ask = |a: &[&str]| cli(&args(a), &projects, &clones, now);
    let whole = "2026-11-25T10:00:00Z..2026-11-25T10:06:50Z";
    let r = ask(&[
        "--root",
        &root,
        "--a",
        whole,
        "--b",
        "2026-11-25T10:00:00Z..2026-11-25T10:03:00Z",
    ]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let out = &r.stdout;
    assert!(out.contains("| tasks landed | 2 | 1 | -1 |"), "{out}");
    let cats = out.contains("## Blocking by category, the tasks' side");
    assert!(cats, "{out}");
    // one feature's tasks alone, as task-time's F=
    let only = ask(&[
        "--root",
        &root,
        "--feature",
        "449",
        "--a",
        whole,
        "--b",
        "2026-11-25T10:00:00Z..2026-11-25T10:01:00Z",
    ]);
    let out = &only.stdout;
    assert!(out.contains("| tasks landed | 1 | 0 | -1 |"), "{out}");
    // what it refuses, each with its usage or its why
    assert_eq!(ask(&["--nope"]).code, 2);
    let half = ask(&["--a", "24h"]);
    assert_eq!(half.code, 2);
    assert!(half.stderr.contains("both A= and B= are needed"));
    let back = ask(&["--a", "24h", "--b", "1h", "--back", "2d"]);
    let said = (back.code, back.stderr.as_str());
    assert_eq!(said, (1, "measure-compare: BACK=2d: <N>h\n"));
    let bad = ask(&["--root", &root, "--a", "24h", "--b", "zh"]);
    assert_eq!(bad.code, 1);
    assert!(bad.stderr.contains("SINCE=zh"), "{}", bad.stderr);
}
