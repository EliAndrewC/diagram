//! THE LINT REDS BY LINT (feature 462 T585): the window's red `lint` `Phase` lines (`src` `rust`, `step` `lint`, a code not 0), each
//! clippy lint they named (`lints`, 462 T580's field, `rustc/phase.rs`) one row - the reds that named it, its diagnostics summed, and
//! the seconds from each red to its crate's next lint line - so 462 T583's fix-ups are sized by kind (`similar_names` against
//! `too_many_lines`, `type_complexity`). WHY: T579 could tell a mechanical red from a structural one only by proxy, and T580 wrote the
//! names with no reader.
//!
//! A RED'S SECONDS run from its line's end to the end of the next `lint` line of the same crate in the same tree (`clone`), red or
//! green: a streak of reds before a green is cut at each red, so no second is booked twice and the streak's whole time, red to green,
//! is booked. The same crate's line in another tree is another builder's or another batch's, never this one's fix. The next line is
//! looked for to the logs' end, so a red near the window's end keeps its seconds; a red with no later line of its crate in its tree
//! books none and is counted apart (still red, or its tree gone). A red whose next line came past [`CAP_S`] (an hour, a GUESS
//! knob) books none either and is counted apart: that gap is a tree left idle, not a fix (on 2026-11-28/29, 9 of 92 such gaps were past
//! an hour and held 104,857 of the 126,843 seconds, where the median was 234 s and the 90th percentile 810 s, observed 2026-11-29,
//! method: every clone's `lint` lines from 21:00Z on 2026-11-28, each red to its crate's next line in its tree).
//!
//! TWO SECONDS COLUMNS, because a red names several lints and nothing says which took the time: `its share` books a red's seconds to
//! its lints by their diagnostics' share (a CONVENTION of this table, so the column sums to the booked seconds), `of the reds naming
//! it` books them whole to each (an upper bound; the column overlaps). A red whose `lints` is empty named no clippy lint (a compile
//! error, a lint of the compiler's own: [`NONE_NAMED`]); one without the field was written before T580 ([`BEFORE`]).

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use serde_json::Value;

use super::super::events::{fixed, get, is, or_s, ts, Event, Raised};

/// The row of the reds written before T580's field.
pub const BEFORE: &str = "(a red written before the field)";

/// A red whose next lint line of its crate in its tree came later than this books no seconds and is counted apart: a GUESS knob (the
/// module's doc).
pub const CAP_S: f64 = 3600.0;

/// The row of the reds that named no clippy lint.
pub const NONE_NAMED: &str = "(no clippy lint named)";

/// One lint's reds over the window.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// The clippy lint, bare (`similar_names`), or [`BEFORE`] or [`NONE_NAMED`].
    pub lint: String,
    /// The window's red lines that named it.
    pub reds: usize,
    /// Its diagnostics over those lines.
    pub diagnostics: usize,
    /// Seconds booked to it by its diagnostics' share of each red.
    pub share: f64,
    /// Seconds of the reds that named it, each whole.
    pub whole: f64,
}

/// The window's lint reds, by lint.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lints {
    /// Red lint lines ended in the window.
    pub reds: usize,
    /// Of them, those with no later lint line of their crate in their tree: their seconds unbooked.
    pub unclosed: usize,
    /// Of them, those whose next line came past [`CAP_S`]: their seconds unbooked.
    pub capped: usize,
    /// Seconds booked, red to the next line, summed.
    pub seconds: f64,
    /// One row a lint, the most seconds by share first.
    pub rows: Vec<Row>,
}

/// A red's lints with their counts: None for a line written before the field.
fn named(e: &Event) -> Option<BTreeMap<String, usize>> {
    match get(e, "lints") {
        Value::Object(m) => Some(
            m.iter()
                .map(|(k, v)| {
                    let n = v.as_u64().and_then(|n| usize::try_from(n).ok());
                    (k.clone(), n.unwrap_or(1))
                })
                .collect(),
        ),
        _ => None,
    }
}

/// The window `(lo, hi)`'s red lint lines, by their ends, from the set-aside lines (read to the logs' end).
///
/// # Errors
///
/// A lint line's `t1` the reader cannot read.
pub fn of(aside: &[Event], (lo, hi): (f64, f64)) -> Result<Lints, Raised> {
    // each (tree, crates)'s lint lines by their ends
    let mut by: HashMap<(String, String), Vec<(f64, &Event)>> = HashMap::new();
    for e in aside
        .iter()
        .filter(|e| is(e, "ev", "Phase") && is(e, "src", "rust") && is(e, "step", "lint"))
    {
        let crates = match get(e, "crates") {
            Value::Array(a) => a
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(" "),
            _ => String::new(),
        };
        by.entry((or_s(e, "clone"), crates))
            .or_default()
            .push((ts(&or_s(e, "t1"))?, e));
    }
    let mut out = Lints::default();
    let mut rows: BTreeMap<String, Row> = BTreeMap::new();
    for lines in by.values_mut() {
        lines.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (i, (t, e)) in lines.iter().enumerate() {
            let red = get(e, "code").as_i64().is_some_and(|c| c != 0);
            if !red || *t < lo || *t > hi {
                continue;
            }
            out.reds += 1;
            let next = lines[i + 1..]
                .iter()
                .find(|(u, _)| u > t)
                .map(|(u, _)| u - t);
            if next.is_none() {
                out.unclosed += 1;
            }
            let capped = next.is_some_and(|s| s > CAP_S);
            out.capped += usize::from(capped);
            let secs = next.filter(|_| !capped).unwrap_or(0.0);
            out.seconds += secs;
            let lints = match named(e) {
                None => BTreeMap::from([(BEFORE.to_owned(), 0)]),
                Some(m) if m.is_empty() => BTreeMap::from([(NONE_NAMED.to_owned(), 0)]),
                Some(m) => m,
            };
            let all: usize = lints.values().sum();
            let parts = lints.len();
            for (lint, n) in lints {
                let r = rows.entry(lint.clone()).or_insert_with(|| Row {
                    lint,
                    reds: 0,
                    diagnostics: 0,
                    share: 0.0,
                    whole: 0.0,
                });
                r.reds += 1;
                r.diagnostics += n;
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "diagnostic counts, far under 2^52"
                )]
                let frac = if all == 0 {
                    1.0 / parts as f64
                } else {
                    n as f64 / all as f64
                };
                r.share += secs * frac;
                r.whole += secs;
            }
        }
    }
    out.rows = rows.into_values().collect();
    out.rows.sort_by(|a, b| {
        b.share
            .total_cmp(&a.share)
            .then(b.whole.total_cmp(&a.whole))
            .then(a.lint.cmp(&b.lint))
    });
    Ok(out)
}

/// The section: a line where the window holds no red lint, else the table.
pub fn table(out: &mut String, l: &Lints) {
    out.push_str("## The lint reds, by clippy lint (462 T585)\n\n");
    if l.reds == 0 {
        out.push_str("No red lint line in the window.\n\n");
        return;
    }
    let _ = write!(
        out,
        "{} red lint lines in the window, {} of them with no later lint line of its crate in its tree and {} whose next came past {} s \
         (the seconds of both unbooked); {} s booked, \
         each red's from its end to its crate's next lint line in its tree. `its share` books a red's seconds to its lints by their \
         diagnostics, `of the reds naming it` books them whole to each (overlapping); `{NONE_NAMED}` is a compile error or a lint of the \
         compiler's own, `{BEFORE}` a line written before 462 T580.\n\n\
         | lint | reds | diagnostics | seconds, its share | seconds of the reds naming it |\n|---|---|---|---|---|\n",
        l.reds,
        l.unclosed,
        l.capped,
        fixed(CAP_S, 0),
        fixed(l.seconds, 1)
    );
    for r in &l.rows {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} |",
            r.lint,
            r.reds,
            r.diagnostics,
            fixed(r.share, 1),
            fixed(r.whole, 1)
        );
    }
    out.push('\n');
}

#[cfg(test)]
#[path = "lints_tests.rs"]
mod tests;
