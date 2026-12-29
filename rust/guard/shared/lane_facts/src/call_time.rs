// WHAT THE BUILDERS' CALLS AND STEPS IN THE EVENT LOGS SAY OF THE TIME EACH COMMAND TOOK, for the two that read it: the day's table of steps
// (`rust/gate/crates/checks/src/checks/builder_steps/cost.rs`) and the walk of one task (`rust/gate/crates/pace/src/pace/walk.rs`). One reading, since
// each had its own, and the table went on giving a call whole to the first command it named after the walk was mended.
// PROCESS: BUILDER_STEP_WEIGHED.day_told, TARGET_TIME_RATCHETED.steps_walked

use std::collections::{BTreeMap, BTreeSet};

use karo_os::iso::parse;
use serde_json::Value;

// PROCESS: BUILDER_STEP_WEIGHED.should_stated
// The commands whose steps are a builder's, with lines of their own; any other is a step as a whole.
pub const MAKES: [&str; 2] = ["builder-checks", "builder-done"];
// The `src` of the lines that tell how a carry-over went (`rust/gate/crates/land_carry/src/carry/overlap.rs`): records of an apply, no step of
// a builder, though they stand under its command and with a step's name.
const RECORDS: &str = "overlap";
// How long the compiler cache's server lived, no step: it runs beside the others, and would hide the time none names.
const SERVER: &str = "builder-checks:shared-build";
// The checks a hand-in runs, each inside the step that asked for it (its part `lists`), whose seconds hold it already.
const INSIDE: &str = "builder-done:check:";
// The lines of a run's own first and last step, which `scripts/gates/last-run.sh` writes for every command it holds but a hand-in.
const START: &str = "run-start";
const KEEP: &str = "run-keep";

// From when to when, in seconds.
pub type Span = (f64, f64);

#[must_use]
pub fn text<'a>(v: &'a Value, field: &str) -> &'a str {
    v[field].as_str().unwrap_or_default()
}

// The log's name of the step that the line `v` is of.
#[must_use]
pub fn step(v: &Value) -> String {
    format!("{}:{}", text(v, "make"), text(v, "step"))
}

// Whether the line `v` is of no step, though it is written as one.
#[must_use]
pub fn no_step(v: &Value) -> bool {
    let step = step(v);
    v["src"] == RECORDS || step == SERVER || step.starts_with(INSIDE)
}

// A line's span, from its start to its end; none where it tells no time.
#[must_use]
pub fn span(v: &Value) -> Option<Span> {
    parse(text(v, "t0")).zip(parse(text(v, "t1")))
}

fn whose(v: &Value) -> [&str; 3] {
    [text(v, "make"), text(v, "sid"), text(v, "clone")]
}

// The runs that lines of steps tell of: when each began, by its command, session and tree, and the time each took, by its command and session.
pub struct Runs<'a> {
    begun: BTreeMap<[&'a str; 3], Vec<f64>>,
    ran: BTreeMap<(&'a str, &'a str), Vec<(Span, String)>>,
}

impl<'a> Runs<'a> {
    // Those of `phases`: from a `run-start` to its `run-keep`, and each step of a hand-in, which writes neither.
    #[must_use]
    pub fn of(phases: &[(&'a Value, Span)]) -> Self {
        let mut all = Self {
            begun: BTreeMap::new(),
            ran: BTreeMap::new(),
        };
        for (v, (from, _)) in phases.iter().filter(|(v, _)| v["step"] == START) {
            all.begun.entry(whose(v)).or_default().push(*from);
        }
        for (v, (from, to)) in phases {
            let first = match text(v, "step") {
                KEEP => all.began(v, *from),
                _ if v["make"] == MAKES[1] => Some(*from),
                _ => None,
            };
            if let Some(first) = first {
                let run = all.run(v, *from);
                let its = all.ran.entry((text(v, "make"), text(v, "sid")));
                its.or_default().push(((first, *to), run));
            }
        }
        all
    }

    // When the run of the line `v`, which began at `from`, did: the last of its command, in its session and tree, that had begun by then; none
    // where no line says.
    fn began(&self, v: &Value, from: f64) -> Option<f64> {
        let starts = self.begun.get(&whose(v))?.iter().copied();
        starts.filter(|s| *s <= from).max_by(f64::total_cmp)
    }

    // The name of the run of the line `v`, which began at `from`: its own `run`, or when that run began where the line holds none.
    #[must_use]
    pub fn run(&self, v: &Value, from: f64) -> String {
        if v["run"].is_null() {
            format!("began {}", self.began(v, from).unwrap_or(from))
        } else {
            v["run"].to_string()
        }
    }

    // The time of the call `v`, which stood over `whole`, by the commands it ran, each with the run's name: to each that wrote when it ran, that
    // time alone, however many calls one run was followed over; and what is left to the first that wrote nothing. Where all did, what is left is
    // no command's.
    #[must_use]
    pub fn shared<'v>(&self, v: &'v Value, whole: Span) -> Vec<(&'v str, Span, String)> {
        let named = v["makes"].as_array().into_iter().flatten();
        let mut makes: Vec<&str> = named.filter_map(Value::as_str).collect();
        if makes.is_empty() {
            makes.push(text(v, "make"));
        }
        let mut out = Vec::new();
        let mut held = Vec::new();
        let mut silent = None;
        for make in makes {
            let its = self.ran.get(&(make, text(v, "sid"))).into_iter().flatten();
            let cut = its.map(|((a, b), run)| ((a.max(whole.0), b.min(whole.1)), run));
            let cut: Vec<_> = cut.filter(|((a, b), _)| a < b).collect();
            if cut.is_empty() {
                silent = silent.or(Some(make));
            }
            for (part, run) in cut {
                held.push(part);
                out.push((make, part, run.clone()));
            }
        }
        if let Some(make) = silent {
            let rest = less(whole, held).into_iter();
            out.extend(rest.map(|part| (make, part, text(v, "id").to_owned())));
        }
        out
    }
}

// What is left of `span` without the times `out`.
fn less(span: Span, mut out: Vec<Span>) -> Vec<Span> {
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut left = Vec::new();
    let mut from = span.0;
    for (a, b) in out {
        if a > from {
            left.push((from, a));
        }
        from = from.max(b);
    }
    if span.1 > from {
        left.push((from, span.1));
    }
    left
}

// The calls of the builders among `lines`, each with when it stood: to its own end where it was moved to the background, not to when it was
// moved. A builder is known by having called one of [`MAKES`].
pub fn builders_calls<'a>(lines: impl IntoIterator<Item = &'a Value>) -> Vec<(&'a Value, Span)> {
    let mut calls = Vec::new();
    let mut ends = BTreeMap::new();
    for v in lines {
        if v["ev"] == "BgEnd" {
            ends.insert(text(v, "id"), v);
        } else if text(v, "ev").starts_with("PostToolUse") {
            calls.push(v);
        }
    }
    let who = |v: &'a Value| (text(v, "sid"), text(v, "by"));
    let own = calls.iter().filter(|v| MAKES.contains(&text(v, "make")));
    let builders: BTreeSet<_> = own.map(|v| who(v)).collect();
    calls.retain(|v| builders.contains(&who(v)));
    let stood = |v: &Value| {
        let to = parse(text(v, "t")).unwrap_or_default();
        let from = to - v["ms"].as_f64().unwrap_or_default() / 1000.0;
        let end = ends.get(text(v, "id"));
        let moved = end.and_then(|e| parse(text(e, "t0")).zip(parse(text(e, "t"))));
        moved.unwrap_or((from, to))
    };
    calls.into_iter().map(|v| (v, stood(v))).collect()
}

#[cfg(test)]
mod tests;
