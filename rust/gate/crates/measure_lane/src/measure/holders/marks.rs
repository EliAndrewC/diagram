// The holds' start marks, joined to the `Phase` lines: `--slots <dir>` reads the slot directory's `holds.1.jsonl` and `holds.jsonl`,
// one line for each slot taken (`rust/gate/crates/rustc/src/rustc/slot/mark.rs`). A mark in the window is closed by a `Phase` line of
// its `step` and `crates` (a tool build's `name`; a mark with neither takes any line of its step) whose `t1` is at or after the mark's
// `t0`, and whose `clone` and `make` are the mark's where both name one. They are compared so loosely because a tool build's mark names
// the outer make (`builder-brief`, `guard-edit`) where its `Phase` line names none, and a strict join leaves such builds unclosed.
//
// A mark no line closes is a holder that was KILLED, one still running, or one stopped another way. It is read as killed - a span from
// its mark to the kill - where a sample at or past `KILL_GIB` falls in its REACH. The kill is the last of that run of samples, since
// memory falls after it. The reach is the longest closed span of its step in the window: a guess, that a killed holder ran no longer
// than the longest of its step that ended. Without it the mark of a holder stopped another way would take a burst hours later as its
// kill. A killed holder's kind is its step's, marked ` (killed)`, so the regression counts it in its group. Any other mark is OPEN: it
// is counted and gives no span, since its end is unknown. A mark of a step that no `Phase` line ever closes (none of `WORK`) is counted
// apart, and so is a mark of a `LINED_LATE` step taken before the logs' first line of that step.

use std::collections::HashMap;

use karo_check_rounds::checks::arbiter::epoch_iso;
use serde_json::Value;

use super::{kind, text, Row, Span, WORK};

// memguard's kill point on the sampler's `shared.used`, in GiB: about 9.3 (the last of `report.rs`'s `EDGES` too).
const KILL_GIB: f64 = 9.3;

// The steps that took slots, and so wrote marks, before they had a `Phase` line. No line can close a mark of one taken before the logs'
// first line of its step, so it is counted apart, never read as open or as killed: those holders ended.
const LINED_LATE: [&str; 1] = ["check"];

// A `Phase` line's closing: its `t1`, `clone` and `make`.
type Close = (f64, String, String);

// A mark's or a line's join key: its step and its crates, or its name where it has none.
fn key(r: &Value) -> (String, Vec<String>) {
    let crates: Vec<String> = r["crates"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| c.as_str().unwrap_or_default().to_owned())
        .collect();
    let crates = if crates.is_empty() {
        Some(text(r, "name").to_owned())
            .filter(|n| !n.is_empty())
            .into_iter()
            .collect()
    } else {
        crates
    };
    (text(r, "step").to_owned(), crates)
}

// The marks' tally and the killed holders' spans.
pub(super) struct Joined {
    pub(super) spans: Vec<Span>,
    pub(super) line: String,
}

// The marks in `(lo, hi)` joined to `logs`' `Phase` lines (every one, in the window or not); `spans` are the window's closed spans.
pub(super) fn join(
    holds: &[String],
    logs: &[String],
    spans: &[Span],
    rows: &[Row],
    (lo, hi): (f64, f64),
) -> Joined {
    let mut by_key: HashMap<(String, Vec<String>), Vec<Close>> = HashMap::new();
    let mut by_step: HashMap<&str, Vec<Close>> = HashMap::new();
    // each `LINED_LATE` step's first line's start in the logs
    let mut lined_from: HashMap<String, f64> = HashMap::new();
    for r in logs
        .iter()
        .flat_map(|t| t.lines())
        .filter(|l| l.contains("\"Phase\""))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|r| r["ev"] == "Phase")
    {
        let close = (
            epoch_iso(text(&r, "t1")),
            text(&r, "clone").to_owned(),
            text(&r, "make").to_owned(),
        );
        let k = key(&r);
        if LINED_LATE.contains(&k.0.as_str()) {
            let t0 = epoch_iso(text(&r, "t0"));
            let at = lined_from.entry(k.0.clone()).or_insert(t0);
            *at = at.min(t0);
        }
        by_step
            .entry(WORK.iter().find(|s| **s == k.0).copied().unwrap_or(""))
            .or_default()
            .push(close.clone());
        by_key.entry(k).or_default().push(close);
    }
    let longest = |step: &str| {
        spans
            .iter()
            .filter(|h| h.step == step)
            .map(|h| h.b - h.a)
            .fold(0.0, f64::max)
    };
    let (mut closed, mut open, mut never, mut out) = (0, 0, 0, Vec::new());
    let marks = holds
        .iter()
        .flat_map(|t| t.lines())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|m| m["ev"] == "Hold")
        .map(|m| (epoch_iso(text(&m, "t0")), m))
        .filter(|(t0, _)| lo <= *t0 && *t0 <= hi);
    for (t0, m) in marks {
        let k = key(&m);
        let any_name = k.1.is_empty();
        let same = |c: &str, mine: &str| c.is_empty() || mine.is_empty() || c == mine;
        let shut = |(t1, clone, make): &Close| {
            *t1 >= t0 && same(clone, text(&m, "clone")) && same(make, text(&m, "make"))
        };
        let is_closed = if any_name {
            by_step
                .get(k.0.as_str())
                .is_some_and(|v| v.iter().any(shut))
        } else {
            by_key.get(&k).is_some_and(|v| v.iter().any(shut))
        };
        if is_closed {
            closed += 1;
            continue;
        }
        let Some(&step) = WORK.iter().find(|s| **s == k.0) else {
            never += 1;
            continue;
        };
        if LINED_LATE.contains(&step) && lined_from.get(step).is_none_or(|at| t0 < *at) {
            never += 1;
            continue;
        }
        let reach = t0 + longest(step);
        let first = rows.partition_point(|r| r.t < t0);
        let run: Vec<&Row> = rows[first..]
            .iter()
            .take_while(|r| r.t <= reach || r.used >= KILL_GIB)
            .skip_while(|r| r.used < KILL_GIB)
            .take_while(|r| r.used >= KILL_GIB)
            .collect();
        let Some(kill) = run.last() else {
            open += 1;
            continue;
        };
        out.push(Span {
            a: t0,
            b: kill.t,
            kind: format!("{} (killed)", kind(&m)),
            step,
            slot: if text(&m, "slot") == "small" {
                "small"
            } else {
                "wide"
            },
            clone: text(&m, "clone").to_owned(),
            crates: k.1,
        });
    }
    let line = format!(
        "holds: {} marks; {closed} closed by a Phase line, {} killed (a span from its mark to the kill), {open} open (no Phase line, no kill in reach), {never} of a step no Phase line closes\n",
        closed + open + never + out.len(),
        out.len()
    );
    Joined { spans: out, line }
}
