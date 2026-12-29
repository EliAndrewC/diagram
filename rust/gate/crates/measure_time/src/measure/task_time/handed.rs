// The hand-ins' steps: `make builder-done`'s seconds by phase over the window's hand-ins, read from the `Phase` lines a hand-in
// writes (`src` `hand-in`, `rust/gate/crates/land_run/src/phase.rs`). For each step it gives the lines, their median, range and
// sum; then the time inside a hand-in that no step's line covers, and the hand-in whole. A hand-in holds its builder even for
// the smallest task, and this tells which step holds it.
//
// A hand-in is its `end` line, whose span is the hand-in whole, and it is in the window by its end. Its steps are the lines of
// the same task, feature and session inside that span. A part's line (`pass:<name>` in `first-pass`, any `<step>:<part>` in the
// step it names) nests in its step's span, so it is left out when the time no step covers is worked out. That row is the
// hand-in less its top-level steps, so the time of a step that writes no line shows there.
// A step past the `end` (`lane-start`; `usage` in the logs before S2537) is the hand-in's by its `run`, the process that wrote both: it has its row, and no part
// of the hand-in whole.

use std::collections::HashMap;
use std::fmt::Write as _;

use super::super::events::{fixed, is, or_s, t_of, ts, Event, Raised};
use karo_gate_core::scatter;

// The steps in the writer's order (`phase.rs`'s `HAND_IN` doc). A part is placed after the step it nests in, a step not named
// here after `lane-start` ([`rank`]).
const ORDER: &[&str] = &[
    "found",
    "ready",
    "fetch",
    "base",
    "resume",
    "apply",
    "settle",
    "write",
    "first-pass",
    "compile",
    "tick",
    "commit",
    "swap",
    "carry",
    "keep",
    "usage",
    "lane-start",
    "end",
];

// The row of the time inside a hand-in no top-level step's line covers.
pub const BETWEEN: &str = "between the steps (no line)";

// One step's seconds over the window's hand-ins.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    // The step's name, or [`BETWEEN`].
    pub step: String,
    pub n: usize,
    pub median: f64,
    // The standard error of the median, none for one line.
    pub error: Option<f64>,
    pub lo: f64,
    pub hi: f64,
    pub sum: f64,
}

// The window's hand-ins, by step.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HandIns {
    // Hand-ins ended in the window.
    pub runs: usize,
    // Of them, those that ended on a nonzero code: a refusal, or a conflict left to resolve.
    pub refused: usize,
    // One row a step, in [`ORDER`], [`BETWEEN`] before `end`.
    pub rows: Vec<Row>,
}

fn span(e: &Event) -> Result<(f64, f64), Raised> {
    Ok((ts(&or_s(e, "t0"))?, ts(&or_s(e, "t1"))?))
}

// The step a part's line nests in: `first-pass` for a `pass:<name>`, the step it names for a `<step>:<part>`; `None` for a
// step's own line.
fn parent(step: &str) -> Option<&str> {
    let (head, _) = step.split_once(':')?;
    Some(if head == "pass" { "first-pass" } else { head })
}

// A step's place: twice its index in [`ORDER`], a part just after the step it nests in ([`parent`]), any other just after
// `lane-start`. The steps are found by name because a literal index goes stale as soon as [`ORDER`] gains one.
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
        error: scatter::median(&xs),
        lo: xs[0],
        hi: xs[n - 1],
        sum: xs.iter().sum(),
    }
}

// The hand-ins whose `end` falls in `(lo, hi)`, from the set-aside lines.
//
// # Errors
//
// A hand-in line's time the reader cannot read.
pub fn of(aside: &[Event], (lo, hi): (f64, f64)) -> Result<HandIns, Raised> {
    let lines: Vec<&Event> = aside
        .iter()
        .filter(|e| is(e, "ev", "Phase") && is(e, "src", "hand-in"))
        .collect();
    let who = |e: &Event| (or_s(e, "feature"), or_s(e, "task"), or_s(e, "sid"));
    let run = |e: &Event| e.get("run").and_then(|r| r.as_i64());
    // the steps' lines by who wrote them, read once: a scan of every line for each hand-in was most of a day's report
    let mut own: HashMap<_, Vec<&Event>> = HashMap::new();
    for e in lines.iter().filter(|e| !is(e, "step", "end")) {
        own.entry(who(e)).or_default().push(e);
    }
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
        if end.get("code").and_then(|c| c.as_i64()) != Some(0) {
            refused += 1;
        }
        let (t0, t1) = span(end)?;
        let mut covered = 0.0;
        for e in own.get(&who(end)).into_iter().flatten() {
            let (a, b) = span(e)?;
            let step = or_s(e, "step");
            if a < t0 || b > t1 {
                if a >= t1 && run(e).is_some() && run(e) == run(end) {
                    add(&step, b - a);
                }
                continue;
            }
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

// The section: a line where the window holds no hand-in, else the table.
pub fn table(out: &mut String, h: &HandIns) {
    out.push_str("## The hand-ins (`make builder-done`), by step (462 T587)\n\n");
    if h.runs == 0 {
        out.push_str("No hand-in ended in the window.\n\n");
        return;
    }
    let _ = write!(
        out,
        "{} hand-ins ended in the window, {} of them refused or stopped (a nonzero code). Seconds a line: a part's line nests in its \
         step (`pass:<name>` in `first-pass`, `apply:<part>` in `apply`, `keep:<part>` in `keep`); `{BETWEEN}` is each hand-in less its top-level steps; `end` is the hand-in whole, \
         `usage` and `lane-start` after it.\n\n\
         | step | lines | median s | fewest s | most s | sum s |\n|---|---|---|---|---|---|\n",
        h.runs, h.refused
    );
    for r in &h.rows {
        let _ = writeln!(
            out,
            "| {} | {} | {}{} | {} | {} | {} |",
            r.step,
            r.n,
            fixed(r.median, 1),
            scatter::behind(r.error),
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
