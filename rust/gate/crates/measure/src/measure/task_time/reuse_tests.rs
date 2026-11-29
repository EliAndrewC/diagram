//! Feature 462 T588: each landed task's builder brief counted under the builder-reuse its brief's line of the pool's log names -
//! minutes brief to hand-in, the builders' tokens and cache reads - a line with none read as fresh, a bundle one brief.

use std::collections::HashMap;

use super::super::book::Key;
use super::super::turns::Turns;
use super::{of, table, Column};
use crate::measure::where_time::columns::spent::Tok;

fn key(t: &str) -> Key {
    ("462-x".to_owned(), t.to_owned())
}

fn tok(cached: f64) -> Tok {
    Tok {
        fresh: 10.0,
        cached,
        created: 5.0,
        out: 5.0,
        adv: None,
    }
}

fn turns(cached: f64) -> Turns {
    Turns {
        builders: 3,
        builders_tok: tok(cached),
        ..Turns::default()
    }
}

const POOL: &str = r#"{"utc":"2026-11-29T01:00:00Z","event":"take","tree":"/c/b1","detail":"462 T1"}
{"utc":"2026-11-29T01:00:00Z","event":"brief","tree":"/c/b1","detail":"462 T1","kind":"fix"}
{"utc":"2026-11-29T01:20:00Z","event":"done","tree":"/c/b1","detail":"462 T1","commit":"a","handed_in":true}
{"utc":"2026-11-29T01:30:00Z","event":"brief","tree":"/c/b2","detail":"462 T2,T3","kind":"fix","reuse":"warm"}
{"utc":"2026-11-29T01:40:00Z","event":"done","tree":"/c/b2","detail":"462 T2,T3","commit":"b","handed_in":false}
{"utc":"2026-11-29T01:50:00Z","event":"done","tree":"/c/b2","detail":"462 T2,T3","commit":"b","handed_in":true}
{"utc":"2026-11-29T02:00:00Z","event":"brief","tree":"/c/b1","detail":"462 T4","kind":"fix","reuse":"warm"}
{"utc":"2026-11-29T02:00:00Z","event":"brief","tree":"/c/b3","detail":"462 T5","kind":"fix","reuse":"fresh"}
{"utc":"2026-11-29T02:30:00Z","event":"done","tree":"/c/b3","detail":"462 T5","commit":"c","handed_in":true}
not a line
"#;

fn col(word: &str, briefs: usize, minutes: Vec<f64>, open: usize, t: Tok) -> Column {
    Column {
        word: word.to_owned(),
        briefs,
        minutes,
        open,
        tok: t,
    }
}

/// Five landed tasks, one with no brief: T1 a line before the field (fresh), T5 fresh, T2 and T3 one warm bundle (handed in at
/// its second done line, the first refused), T4 warm with no hand-in yet (open); T9 no builder's.
#[test]
fn each_brief_is_counted_under_the_reuse_its_line_names() {
    let landed: Vec<(f64, Key)> = ["T1", "T2", "T3", "T4", "T5", "T9"]
        .iter()
        .map(|t| (1.0e10, key(t)))
        .collect();
    let mut by: HashMap<Key, Turns> = HashMap::new();
    by.insert(key("T1"), turns(100.0));
    by.insert(key("T2"), turns(300.0));
    by.insert(key("T4"), turns(500.0));
    by.insert(key("T5"), turns(200.0));
    let (cols, none) = of(&[POOL.to_owned()], &landed, &by);
    assert_eq!(none, 1);
    let both = |a: f64, b: f64| tok(a).plus(tok(b));
    assert_eq!(
        cols,
        [
            col("fresh", 2, vec![20.0, 30.0], 0, both(100.0, 200.0)),
            col("warm", 2, vec![20.0], 1, both(300.0, 500.0)),
        ]
    );
    let mut out = String::new();
    table(&mut out, &(cols, none), 3.25);
    assert!(out.starts_with("## Builder reuse, by the `builder-reuse` knob (462 T588)\n\n"),);
    assert!(out.contains("over 3.25 pool trees held, time-weighted"),);
    assert!(out.contains("1 landed task had no builder's brief"),);
    assert!(out.contains("| fresh | 2 | 0 | 25.0 | 50.0 | 170 | 150 | 91% |\n"),);
    assert!(out.contains("| warm | 2 | 1 | 20.0 | 20.0 | 420 | 400 | 96% |\n"),);
}

/// No landed task with a brief: one line, no table; a column with no hand-in prints a dash for its minutes.
#[test]
fn a_window_with_no_brief_says_so_and_an_open_column_prints_dashes() {
    let mut out = String::new();
    table(&mut out, &(Vec::new(), 0), 1.0);
    assert!(out.ends_with("No landed task in the window had a builder's brief.\n\n"),);
    let mut out = String::new();
    let empty = Tok {
        fresh: 0.0,
        cached: 0.0,
        created: 0.0,
        out: 0.0,
        adv: None,
    };
    table(
        &mut out,
        &(vec![col("warm", 1, Vec::new(), 1, empty)], 2),
        1.0,
    );
    assert!(out.contains("2 landed tasks had no builder's brief"),);
    assert!(out.contains("| warm | 1 | 1 | - | - | 0 | 0 | - |\n"),);
}
