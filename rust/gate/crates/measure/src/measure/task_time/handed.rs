//! THE HAND-INS' STEPS (feature 462 T587): `make builder-done`'s seconds by phase over the window's hand-ins, read from the `Phase`
//! lines a hand-in writes (`src` `hand-in`, 462 T586, `rust/gate/crates/land/src/land/phase.rs`): each step's lines, their median,
//! range and sum, the time inside a hand-in that no step's line covers, and the hand-in whole. WHY: T586 wrote the lines so the
//! hand-in's floor could be told apart (`make builder-done` held a builder 39 to 157 s in the six smallest tasks of 2026-11-28,
//! `docs/records/measurements/2026-11-28/small-task-floor/results.md`), and no table read them.
//!
//! A HAND-IN is its `end` line: its span the hand-in whole, inside the window by its end. Its steps are the lines of the same task,
//! feature and session inside that span. A part's line nests in its step's span - `pass:<name>` in `first-pass`'s, `apply:<part>`
//! and `keep:<part>` in their step's (462 T604) - so it is left out of the time no step covers; that row is the hand-in less its
//! top-level steps, so a missing step's line shows there (`fetch` is no such gap: it runs at the base `origin` alone, and no
//! hand-in of 2026-11-29 had that base, 462 T604).

use std::fmt::Write as _;

use super::super::events::{fixed, is, or_s, t_of, ts, Event, Raised};

/// The steps in the writer's order (`phase.rs`'s `HAND_IN` doc); a part follows the step it nests in ([`parent`]), a step not
/// named here follows `lane-start`.
const ORDER: [&str; 15] = [
    "found",
    "ready",
    "fetch",
    "base",
    "resume",
    "apply",
    "settle",
    "first-pass",
    "tick",
    "commit",
    "swap",
    "carry",
    "keep",
    "lane-start",
    "end",
];

/// The row of the time inside a hand-in no top-level step's line covers.
pub const BETWEEN: &str = "between the steps (no line)";

/// One step's seconds over the window's hand-ins.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// The step's name, or [`BETWEEN`].
    pub step: String,
    /// Its lines.
    pub n: usize,
    /// Median seconds.
    pub median: f64,
    /// Fewest seconds.
    pub lo: f64,
    /// Most seconds.
    pub hi: f64,
    /// Every line's seconds summed.
    pub sum: f64,
}

/// The window's hand-ins, by step.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HandIns {
    /// Hand-ins ended in the window.
    pub runs: usize,
    /// Of them, those that ended on a nonzero code (a refusal, a conflict left to resolve).
    pub refused: usize,
    /// One row a step, in [`ORDER`], [`BETWEEN`] before `end`.
    pub rows: Vec<Row>,
}

fn span(e: &Event) -> Result<(f64, f64), Raised> {
    Ok((ts(&or_s(e, "t0"))?, ts(&or_s(e, "t1"))?))
}

/// The step a part's line nests in (462 T604): a `pass:<name>` in `first-pass`, an `<step>:<part>` in the step it names; `None` for a
/// step's own line.
fn parent(step: &str) -> Option<&str> {
    let (head, _) = step.split_once(':')?;
    Some(if head == "pass" { "first-pass" } else { head })
}

/// A step's place: twice its index in [`ORDER`], a part just after the step it nests in ([`parent`]), another just after
/// `lane-start`. WHY by name, not index: the literal indices of `first-pass` and `lane-start` went stale when T610 added five
/// steps (462 T611).
fn rank(step: &str) -> usize {
    let place = |name: &str| ORDER.iter().position(|s| *s == name);
    match (place(step), parent(step).and_then(place)) {
        (Some(i), _) => i * 2,
        (None, Some(i)) => i * 2 + 1,
        (None, None) => place("lane-start").unwrap_or_default() * 2 + 1,
    }
}

fn row(step: &str, mut xs: Vec<f64>) -> Row {
    xs.sort_by(f64::total_cmp);
    let n = xs.len();
    let median = if n % 2 == 1 {
        xs[n / 2]
    } else {
        f64::midpoint(xs[n / 2 - 1], xs[n / 2])
    };
    Row {
        step: step.to_owned(),
        n,
        median,
        lo: xs[0],
        hi: xs[n - 1],
        sum: xs.iter().sum(),
    }
}

/// The hand-ins whose `end` falls in `(lo, hi)`, from the set-aside lines.
///
/// # Errors
///
/// A hand-in line's time the reader cannot read.
pub fn of(aside: &[Event], (lo, hi): (f64, f64)) -> Result<HandIns, Raised> {
    let lines: Vec<&Event> = aside
        .iter()
        .filter(|e| is(e, "ev", "Phase") && is(e, "src", "hand-in"))
        .collect();
    let who = |e: &Event| (or_s(e, "feature"), or_s(e, "task"), or_s(e, "sid"));
    // each step's seconds, the steps in the order first seen (a tie of ranks keeps it)
    let mut steps: Vec<(String, Vec<f64>)> = Vec::new();
    let mut add = |step: &str, x: f64| match steps.iter_mut().find(|(s, _)| s == step) {
        Some((_, xs)) => xs.push(x),
        None => steps.push((step.to_owned(), vec![x])),
    };
    let mut between = Vec::new();
    let (mut runs, mut refused) = (0, 0);
    for end in lines.iter().filter(|e| is(e, "step", "end")) {
        let t = t_of(end)?;
        if t < lo || t > hi {
            continue;
        }
        runs += 1;
        if end.get("code").and_then(serde_json::Value::as_i64) != Some(0) {
            refused += 1;
        }
        let (t0, t1) = span(end)?;
        let mut covered = 0.0;
        for e in lines
            .iter()
            .filter(|e| !is(e, "step", "end") && who(e) == who(end))
        {
            let (a, b) = span(e)?;
            if a < t0 || b > t1 {
                continue;
            }
            let step = or_s(e, "step");
            if parent(&step).is_none() {
                covered += b - a;
            }
            add(&step, b - a);
        }
        between.push((t1 - t0 - covered).max(0.0));
        add("end", t1 - t0);
    }
    let mut rows: Vec<Row> = Vec::new();
    let mut order: Vec<(usize, usize)> = steps
        .iter()
        .enumerate()
        .map(|(i, (s, _))| (rank(s), i))
        .collect();
    order.sort_unstable();
    for (_, i) in order {
        let (s, xs) = &steps[i];
        if s == "end" {
            rows.push(row(BETWEEN, between.clone()));
        }
        rows.push(row(s, xs.clone()));
    }
    Ok(HandIns {
        runs,
        refused,
        rows,
    })
}

/// The section: a line where the window holds no hand-in, else the table.
pub fn table(out: &mut String, h: &HandIns) {
    out.push_str("## The hand-ins (`make builder-done`), by step (462 T587)\n\n");
    if h.runs == 0 {
        out.push_str("No hand-in ended in the window.\n\n");
        return;
    }
    let _ = write!(
        out,
        "{} hand-ins ended in the window, {} of them refused or stopped (a nonzero code). Seconds a line: a part's line nests in its \
         step (`pass:<name>` in `first-pass`, `apply:<part>` in `apply`, `keep:<part>` in `keep`); `{BETWEEN}` is each hand-in less its top-level steps; `end` is the hand-in whole.\n\n\
         | step | lines | median s | fewest s | most s | sum s |\n|---|---|---|---|---|---|\n",
        h.runs, h.refused
    );
    for r in &h.rows {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} |",
            r.step,
            r.n,
            fixed(r.median, 1),
            fixed(r.lo, 1),
            fixed(r.hi, 1),
            fixed(r.sum, 1)
        );
    }
    out.push('\n');
}

#[cfg(test)]
#[path = "handed_tests.rs"]
mod tests;
