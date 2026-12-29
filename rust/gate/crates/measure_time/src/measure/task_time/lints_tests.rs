// The window's red `lint` lines read as one row a clippy lint: the reds, the diagnostics, and the seconds from each red to its
// crate's next lint line in the same tree, shared by its diagnostics.

use serde_json::{json, Value};

use super::super::super::events::Event;
use super::{of, table, Lints, Row, BEFORE, NONE_NAMED};

fn at(hms: &str) -> String {
    format!("2026-11-29T{hms}Z")
}

fn lint(tree: &str, krate: &str, t1: &str, lints: Option<Value>) -> Event {
    let mut e: Event = json!({"t": at(t1), "ev": "Phase", "src": "rust", "step": "lint", "t0": at(t1), "t1": at(t1),
        "code": i32::from(lints.is_some()) * 101, "make": "rust-lint", "clone": format!("/c/{tree}"), "crates": [krate]})
    .as_object()
    .unwrap()
    .clone()
    .into();
    if let Some(l) = lints {
        e.insert("lints", &l);
    }
    e
}

fn red(tree: &str, krate: &str, t1: &str, lints: &Value) -> Event {
    lint(tree, krate, t1, Some(lints.clone()))
}

fn green(tree: &str, krate: &str, t1: &str) -> Event {
    lint(tree, krate, t1, None)
}

fn row(lint: &str, (reds, diagnostics): (usize, usize), (share, whole): (f64, f64)) -> Row {
    Row {
        lint: lint.to_owned(),
        reds,
        diagnostics,
        share,
        whole,
    }
}

// A streak of two reds then a green in one tree, a red of another crate in another tree green after the window, a red naming no
// clippy lint, a red with no `lints` field, a red never followed by a lint line, one followed past the cap, and a red before
// the window. Each red's seconds run to its crate's next lint line in its tree, shared by its diagnostics, and only the
// window's reds are counted.
#[test]
fn a_reds_seconds_to_its_crates_next_lint_are_shared_by_its_lints() {
    let mut before = red("a", "x", "00:59:00", &json!({"similar_names": 1}));
    before.insert("t0", &json!(at("00:58:00")));
    // a lint that a signal stopped is no red, and does not end the red before it
    let mut cut = red("a", "x", "01:00:45", &json!({}));
    cut.insert("cut", &json!(true));
    let mut old = lint("a", "z", "01:00:40", None);
    old.insert("code", &json!(101));
    let aside = vec![
        before,
        // tree a, crate x: 30 s to the next red (2 similar_names, 1 too_many_lines: 20 and 10), 60 s from it to the green
        red("a", "x", "01:00:00", &json!({"similar_names": 2, "too_many_lines": 1})),
        // the same crate in tree b is another streak: its green is not tree a's
        green("b", "x", "01:00:10"),
        red("a", "x", "01:00:30", &json!({"type_complexity": 1})),
        cut,
        green("a", "x", "01:01:30"),
        // tree b, crate y: green after the window's end, 900 s, still booked
        red("b", "y", "01:05:00", &json!({"similar_names": 1})),
        green("b", "y", "01:20:00"),
        // a compile error: no clippy lint, 10 s to its green
        red("a", "w", "01:02:00", &json!({})),
        green("a", "w", "01:02:10"),
        // a line with no `lints` field, as older ones are: 20 s
        old,
        green("a", "z", "01:01:00"),
        // its next line past the cap, 3,660 s: a tree left idle, no seconds booked
        red("c", "u", "01:06:00", &json!({"type_complexity": 2})),
        green("c", "u", "02:07:00"),
        // no later lint line of its crate in its tree
        red("a", "v", "01:09:00", &json!({"too_many_lines": 3})),
        // a green line's code 0 and a test line are no reds
        json!({"ev": "Phase", "src": "rust", "step": "test", "t0": at("01:03:00"), "t1": at("01:03:00"), "code": 101,
            "clone": "/c/a", "crates": ["x"]})
        .as_object()
        .unwrap()
        .clone()
        .into(),
    ];
    let window = (
        super::super::super::events::ts(&at("01:00:00")).unwrap(),
        super::super::super::events::ts(&at("01:10:00")).unwrap(),
    );
    let got = of(&aside, window).unwrap();
    assert_eq!(
        (got.reds, got.unclosed, got.capped, got.seconds),
        (7, 1, 1, 30.0 + 60.0 + 900.0 + 10.0 + 20.0)
    );
    assert_eq!(
        got.rows,
        vec![
            row("similar_names", (2, 3), (920.0, 930.0)),
            row("type_complexity", (2, 3), (60.0, 60.0)),
            row(BEFORE, (1, 0), (20.0, 20.0)),
            row("too_many_lines", (2, 4), (10.0, 30.0)),
            row(NONE_NAMED, (1, 0), (10.0, 10.0)),
        ]
    );
    let mut out = String::new();
    table(&mut out, &got);
    for want in [
        "7 red lint lines in the window, 1 of them with no later lint line of its crate in its tree and 1 whose next came past 3600 s (the seconds of both unbooked); 1020.0 s booked",
        "| lint | reds | diagnostics | seconds, its share | seconds of the reds naming it |\n|---|---|---|---|---|\n",
        "| similar_names | 2 | 3 | 920.0 | 930.0 |",
        &format!("| {BEFORE} | 1 | 0 | 20.0 | 20.0 |"),
    ] {
        assert!(out.contains(want), "{want}\n---\n{out}");
    }
}

// A window with no red lint line says so.
#[test]
fn a_window_with_no_red_lint_says_so() {
    // a line with no crates is read as one of no crate
    let mut bare = green("a", "x", "01:00:00");
    bare.remove("crates");
    let got = of(&[green("a", "x", "01:00:00"), bare], (0.0, f64::MAX)).unwrap();
    assert_eq!(got, Lints::default());
    let mut out = String::new();
    table(&mut out, &got);
    let said = out.ends_with("No red lint line in the window.\n\n");
    assert!(said, "{out}");
}
