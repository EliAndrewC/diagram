// THE HOLDS' START MARKS, JOINED (470 T75, the reader of 470 T49's `holds.jsonl`): `--slots <dir>` reads the slot directory's
// `holds.1.jsonl` and `holds.jsonl`, one line a slot taken (`rust/gate/crates/rustc/src/rustc/slot/mark.rs`), and joins each mark
// in the window to the `Phase` line that closes it: the first of its `step` and `crates` (a tool build's `name`, a mark with none
// taking any) whose `t1` is at or after the mark's `t0`, its `clone` and `make` the mark's where both name one. WHY the loose
// `clone` and `make`: on 2026-12-02 (19:13Z to 23:06Z, 1,218 marks) a tool build's mark named the outer make (`builder-brief`,
// `guard-edit`) where its `Phase` line named none, and 10 of 274 tool builds stayed unclosed on the strict join; the loose one
// closes all but the still running.
//
// A mark no line closes is a holder KILLED, or one still running or stopped another way. It is read as killed - a span from its
// mark to the kill - where a sample at or past `KILL_GIB` falls in its REACH: the kill is that run of samples' last (memory falls
// after it), the reach the longest closed span of its step in the window (a killed holder ran no longer than its step's longest
// that ended; GUESS, a knob - a stopped holder's mark would otherwise take a burst hours later). Its kind is its step's, marked
// ` (killed)`, so the regression counts it in its group. Any other is OPEN and counted, no span: its end is unknown. A step no
// `Phase` line ever closes (none of `WORK`; `guard-cases` was one until 470 T78 gave `tests/hooks/guard-cases.sh` its line) is
// counted apart. So is a `check` mark taken before the logs' first `check` line (477 T629, `LINED_LATE`).

use std::collections::HashMap;

use l7r_check_rounds::checks::arbiter::epoch_iso;
use serde_json::Value;

use super::{kind, text, Row, Span, WORK};

// memguard's kill point on the sampler's `shared.used`, in GiB (about 9.3, 470 T40; `report.rs`'s last edge).
const KILL_GIB: f64 = 9.3;

// The steps whose marks were written before the step had a `Phase` line (477 T629: `check`, the dependents' compile of 477 T281,
// its line written since 477 T629 - 2,043 marks of 2026-12-14..16 closed by none). A mark of one taken before the logs' first line
// of its step could never be closed, so it is counted apart as before, never read as open or killed: those compiles ended.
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

// The marks in `(lo, hi)` joined to `logs`' `Phase` lines (every one, the window's or not), `spans` the window's closed spans.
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
