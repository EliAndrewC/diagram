// A hand-in's `Phase` lines read as one table row a step: the median, range and sum over the window's hand-ins.

use serde_json::json;

use super::super::super::events::{ts, Event};
use super::{of, table, HandIns, Row, BETWEEN};

fn at(hms: &str) -> String {
    format!("2026-11-29T{hms}Z")
}

fn line(task: &str, step: &str, (t0, t1): (&str, &str), code: i32) -> Event {
    json!({"t": at(t1), "ev": "Phase", "src": "hand-in", "step": step, "t0": at(t0), "t1": at(t1), "code": code,
        "make": "builder-done", "task": task, "feature": "462-x", "sid": "s"})
    .as_object()
    .unwrap()
    .clone()
    .into()
}

// A row of one line, or of two, whose median errs by half the way between them.
fn r(step: &str, n: usize, (median, lo, hi, sum): (f64, f64, f64, f64)) -> Row {
    Row {
        step: step.to_owned(),
        n,
        median,
        error: (n > 1).then_some((hi - lo) / 2.0),
        lo,
        hi,
        sum,
    }
}

// Two hand-ins in the window - one with its first pass's checks, one refused - and one ended before it: the steps in the
// writer's order, a `pass:<name>` after `first-pass` and out of the time no step covers, which is each hand-in less its steps.
#[test]
fn a_hand_ins_lines_are_one_row_a_step() {
    let mut aside = vec![
        // the first, 10 s whole: found 1, apply 2, first-pass 4 (its two checks 1 and 3), keep 1; 2 s no line covers
        line("T1", "found", ("01:00:00", "01:00:01"), 0),
        line("T1", "apply", ("01:00:02", "01:00:04"), 0),
        line("T1", "first-pass", ("01:00:04", "01:00:08"), 0),
        line("T1", "pass:records", ("01:00:04", "01:00:05"), 0),
        line("T1", "pass:push-checks", ("01:00:05", "01:00:08"), 0),
        line("T1", "keep", ("01:00:08", "01:00:09"), 0),
        line("T1", "end", ("01:00:00", "01:00:10"), 0),
        // the same hand-in's line outside its end's span is another run's, never this one's step
        line("T1", "found", ("01:00:20", "01:00:21"), 0),
        // the second, refused at once: found 3 s of 4
        line("T2", "found", ("02:00:00", "02:00:03"), 2),
        line("T2", "end", ("02:00:00", "02:00:04"), 2),
        // before the window, and its found line with it
        line("T3", "found", ("00:00:00", "00:00:05"), 0),
        line("T3", "end", ("00:00:00", "00:00:09"), 0),
    ];
    // a landing's line is no hand-in's
    let mut land = line("T1", "end", ("01:00:00", "01:00:30"), 0);
    land.insert("src", &json!("land"));
    aside.push(land);
    let window = (ts(&at("00:30:00")).unwrap(), ts(&at("03:00:00")).unwrap());
    let h = of(&aside, window).unwrap();
    assert_eq!((h.runs, h.refused), (2, 1));
    let want = [
        r("found", 2, (2.0, 1.0, 3.0, 4.0)),
        r("apply", 1, (2.0, 2.0, 2.0, 2.0)),
        r("first-pass", 1, (4.0, 4.0, 4.0, 4.0)),
        r("pass:records", 1, (1.0, 1.0, 1.0, 1.0)),
        r("pass:push-checks", 1, (3.0, 3.0, 3.0, 3.0)),
        r("keep", 1, (1.0, 1.0, 1.0, 1.0)),
        r(BETWEEN, 2, (1.5, 1.0, 2.0, 3.0)),
        r("end", 2, (7.0, 4.0, 10.0, 14.0)),
    ];
    assert_eq!(h.rows, want);
    let mut out = String::new();
    table(&mut out, &h);
    for want in [
        "2 hand-ins ended in the window, 1 of them refused or stopped (a nonzero code).",
        "| step | lines | median s | fewest s | most s | sum s |",
        "| found | 2 | 2.0 ± 1.00 | 1.0 | 3.0 | 4.0 |",
        "| between the steps (no line) | 2 | 1.5 ± 0.50 | 1.0 | 2.0 | 3.0 |",
        "| end | 2 | 7.0 ± 3.00 | 4.0 | 10.0 | 14.0 |",
    ] {
        assert!(out.contains(want), "{want}\n---\n{out}");
    }
}

// A window with no hand-in says so in one line; a step the writer's order does not name follows `lane-start`, before `end`.
#[test]
fn no_hand_in_is_one_line_and_an_unnamed_step_comes_last() {
    let mut out = String::new();
    table(&mut out, &HandIns::default());
    let said = out.ends_with("No hand-in ended in the window.\n\n");
    assert!(said, "{out}");
    let aside = [
        line("T1", "later", ("01:00:00", "01:00:01"), 0),
        line("T1", "lane-start", ("01:00:01", "01:00:02"), 0),
        line("T1", "end", ("01:00:00", "01:00:02"), 0),
    ];
    let h = of(&aside, (0.0, f64::MAX)).unwrap();
    let steps: Vec<&str> = h.rows.iter().map(|r| r.step.as_str()).collect();
    assert_eq!(steps, ["lane-start", "later", BETWEEN, "end"]);
    // a line whose span is no time is refused, as the report's other readers refuse one
    let mut bad = line("T1", "found", ("01:00:00", "01:00:01"), 0);
    bad.insert("t0", &json!("no time"));
    let aside = [bad, line("T1", "end", ("01:00:00", "01:00:02"), 0)];
    assert!(of(&aside, (0.0, f64::MAX)).is_err());
    let mut bad_end = line("T1", "end", ("01:00:00", "01:00:02"), 0);
    bad_end.insert("t", &json!(1));
    assert!(of(&[bad_end], (0.0, f64::MAX)).is_err());
}

// The steps a hand-in takes past its `end` have their rows and are no part of it, known by their run: another run's is not taken, nor
// is a line with no run. Would catch the 9 s a hand-in spent there read by nobody (S2403).
// Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
#[test]
fn a_step_past_the_end_is_its_own_run_s_and_outside_the_hand_in() {
    let of_run = |step: &str, at: (&str, &str), run: i64| {
        let mut e = line("T1", step, at, 0);
        e.insert("run", &json!(run));
        e
    };
    let aside = [
        of_run("keep", ("01:00:00", "01:00:02"), 7),
        of_run("end", ("01:00:00", "01:00:02"), 7),
        of_run("usage", ("01:00:02", "01:00:11"), 7),
        of_run("usage", ("01:00:20", "01:00:50"), 8),
        line("T1", "lane-start", ("01:00:11", "01:00:12"), 0),
    ];
    let h = of(&aside, (0.0, f64::MAX)).unwrap();
    let rows: Vec<(&str, f64)> = h.rows.iter().map(|r| (r.step.as_str(), r.sum)).collect();
    let want = [("keep", 2.0), ("usage", 9.0), (BETWEEN, 0.0), ("end", 2.0)];
    assert_eq!(rows, want);
}

// Every step the writer names (`phase.rs`'s `HAND_IN` doc) ranks in the writer's order, wherever its line falls in the log,
// with a `pass:<name>` after `first-pass`. Were a step missing from the order, it would be placed as an unnamed one.
#[test]
fn every_step_the_writer_names_is_in_its_order() {
    let writer = [
        "found",
        "ready",
        "fetch",
        "base",
        "resume",
        "apply",
        "settle",
        "first-pass",
        "pass:records",
        "compile",
        "commit",
        "swap",
        "carry",
        "keep",
        "usage",
        "lane-start",
        "later",
    ];
    // the log's order reversed, so only the rank can put them back
    let mut aside: Vec<Event> = writer
        .iter()
        .rev()
        .map(|s| line("T1", s, ("01:00:00", "01:00:01"), 0))
        .collect();
    aside.push(line("T1", "end", ("01:00:00", "01:00:02"), 0));
    let h = of(&aside, (0.0, f64::MAX)).unwrap();
    let steps: Vec<&str> = h.rows.iter().map(|r| r.step.as_str()).collect();
    let mut want = writer.to_vec();
    want.extend([BETWEEN, "end"]);
    assert_eq!(steps, want);
}

// A step's own parts (`apply:<part>`, `keep:<part>`), like a first pass's checks, nest in their step: each just after it, in
// the order written, and out of the time no step covers. So a long `apply` or `keep` says which part of it ran long.
#[test]
fn a_steps_parts_nest_in_it_as_the_first_pass_s_checks_do() {
    let aside = [
        // 10 s whole: apply 4 (its pick 3), keep 4 (its next 3); 2 s no line covers
        line("T1", "apply:sweep", ("01:00:00", "01:00:01"), 0),
        line("T1", "apply:pick", ("01:00:01", "01:00:04"), 0),
        line("T1", "apply", ("01:00:00", "01:00:04"), 0),
        line("T1", "keep:next", ("01:00:05", "01:00:08"), 0),
        line("T1", "keep", ("01:00:04", "01:00:08"), 0),
        line("T1", "end", ("01:00:00", "01:00:10"), 0),
    ];
    let h = of(&aside, (0.0, f64::MAX)).unwrap();
    let steps: Vec<&str> = h.rows.iter().map(|r| r.step.as_str()).collect();
    let want = [
        "apply",
        "apply:sweep",
        "apply:pick",
        "keep",
        "keep:next",
        BETWEEN,
        "end",
    ];
    assert_eq!(steps, want);
    let between = h.rows.iter().find(|r| r.step == BETWEEN).unwrap();
    assert!((between.sum - 2.0).abs() < f64::EPSILON, "{}", between.sum);
}
