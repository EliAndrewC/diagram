//! BUILDER REUSE (feature 462 T588; the GM 2026-11-28, late evening, 461 request.md: "that's the kind of thing that a process
//! reviewer should be able to affect with a tunable knob and review"): each landed task's builder brief counted under the
//! `builder-reuse` knob (`l7r_shared::tiers`) its brief was given - fresh, a new builder a task, or warm, the next task's brief sent
//! to a builder that has reported - so the two values are read side by side over a like window (461 FR-010).
//!
//! A BRIEF is a `brief` line of the pool's log (`make builder-brief`'s), its value the line's `reuse`; a line with none was written
//! before T588, when every builder was fresh, and reads fresh. A landed task's brief is the last line before its landing whose
//! holder names it, so a bundle's tasks are one brief. Its MINUTES are brief to hand-in: that line to the first `done` line of the
//! same tree and holder after it with `handed_in` (a refused hand-in's line is not one); a brief with none yet is `open`. Its
//! TOKENS and CACHE READS are its tasks' builders' (`turns`), summed for the column and shown as a MEAN a brief, never a median: a
//! warm builder's calls are split among its briefs by their times (`warm`, 471 T14), so a brief's are whole where its builder was
//! told apart, and the mean reads the same either way. The window's concurrency, the trees held time-weighted, heads the table, so two windows are never
//! compared bare (FR-010).

use std::collections::HashMap;
use std::fmt::Write as _;

use serde_json::Value;

use super::super::events::{fixed, ts};
use super::super::where_time::columns::spent::Tok;
use super::book::Key;
use super::held::holder;
use super::turns::Turns;

/// One value's briefs.
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    /// The knob's word.
    pub word: String,
    /// Its landed tasks' briefs, a bundle's one.
    pub briefs: usize,
    /// Each handed-in brief's minutes, brief to hand-in.
    pub minutes: Vec<f64>,
    /// Briefs with no hand-in line yet.
    pub open: usize,
    /// Its builders' tokens, summed.
    pub tok: Tok,
}

/// The columns, fresh first, and the landed tasks no brief names (the session's own, or a hand-built task's).
pub type Reuse = (Vec<Column>, usize);

/// A brief: (when, tree, detail, its value).
type Brief = (f64, String, String, String);

fn field(v: &Value, k: &str) -> String {
    v.get(k)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// The columns over the pool logs `pools` for the `landed` tasks, their builders' tokens from `turns`.
#[must_use]
#[expect(clippy::implicit_hasher, reason = "the report's own maps, one hasher")]
pub fn of(pools: &[String], landed: &[(f64, Key)], turns: &HashMap<Key, Turns>) -> Reuse {
    let lines: Vec<Value> = pools
        .iter()
        .flat_map(|t| t.lines())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect();
    let at = |v: &Value| ts(&field(v, "utc")).unwrap_or(0.0);
    let mut briefs: Vec<(Brief, Vec<Key>)> = Vec::new();
    let mut none = 0;
    for (t, k) in landed {
        let number = k.0.split('-').next().unwrap_or_default();
        let found = lines.iter().rfind(|v| {
            let (feature, tasks) = holder(&field(v, "detail"));
            v["event"] == "brief" && feature == number && tasks.contains(&k.1) && at(v) <= *t
        });
        let Some(v) = found else {
            none += 1;
            continue;
        };
        let word = Some(field(v, "reuse"))
            .filter(|w| !w.is_empty())
            .unwrap_or_else(|| "fresh".to_owned());
        let b: Brief = (at(v), field(v, "tree"), field(v, "detail"), word);
        match briefs.iter_mut().find(|(x, _)| *x == b) {
            Some((_, keys)) => keys.push(k.clone()),
            None => briefs.push((b, vec![k.clone()])),
        }
    }
    let mut cols: Vec<Column> = Vec::new();
    for ((from, tree, detail, word), keys) in briefs {
        let done = lines.iter().find(|v| {
            v["event"] == "done"
                && v["handed_in"] == true
                && field(v, "tree") == tree
                && field(v, "detail") == detail
                && at(v) >= from
        });
        let i = if let Some(i) = cols.iter().position(|c| c.word == word) {
            i
        } else {
            cols.push(Column {
                word: word.clone(),
                briefs: 0,
                minutes: Vec::new(),
                open: 0,
                tok: Tok::default(),
            });
            cols.len() - 1
        };
        let c = &mut cols[i];
        c.briefs += 1;
        match done {
            Some(d) => c.minutes.push((at(d) - from) / 60.0),
            None => c.open += 1,
        }
        for k in &keys {
            if let Some(t) = turns.get(k) {
                c.tok = c.tok.plus(t.builders_tok);
            }
        }
    }
    // fresh, the default, first; then the rest by name
    cols.sort_by(|a, b| (a.word != "fresh", &a.word).cmp(&(b.word != "fresh", &b.word)));
    (cols, none)
}

pub(super) fn median(xs: &[f64]) -> Option<f64> {
    let mut xs = xs.to_vec();
    xs.sort_by(f64::total_cmp);
    let n = xs.len();
    (n > 0).then(|| {
        if n % 2 == 1 {
            xs[n / 2]
        } else {
            f64::midpoint(xs[n / 2 - 1], xs[n / 2])
        }
    })
}

/// The section, headed by the window's trees held time-weighted (`trees`).
pub fn table(out: &mut String, (cols, none): &Reuse, trees: f64) {
    out.push_str("## Builder reuse, by the `builder-reuse` knob (462 T588)\n\n");
    if cols.is_empty() {
        out.push_str("No landed task in the window had a builder's brief.\n\n");
        return;
    }
    let _ = write!(
        out,
        "Each landed task's brief under the value its pool-log line names (none: fresh), over {} pool trees held, time-weighted \
         (461 FR-010: compare two windows only with both stated). Minutes are brief to hand-in; tokens and cache reads are the \
         builders', a MEAN a brief (a warm builder's calls split among its briefs by when each was sent, 471 T14); the \
         share is cache reads of all input. {none} landed {} had no builder's brief.\n\n\
         | reuse | briefs | open | median min | total min | tokens a brief | cache reads a brief | cache read share |\n\
         |---|---|---|---|---|---|---|---|\n",
        fixed(trees, 2),
        if *none == 1 { "task" } else { "tasks" }
    );
    for c in cols {
        #[expect(clippy::cast_precision_loss, reason = "a count of briefs")]
        let n = c.briefs as f64;
        let all = c.tok.fresh + c.tok.cached + c.tok.created + c.tok.out;
        let input = c.tok.fresh + c.tok.cached + c.tok.created;
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            c.word,
            c.briefs,
            c.open,
            median(&c.minutes).map_or_else(|| "-".to_owned(), |m| fixed(m, 1)),
            if c.minutes.is_empty() {
                "-".to_owned()
            } else {
                fixed(c.minutes.iter().sum(), 1)
            },
            fixed(all / n, 0),
            fixed(c.tok.cached / n, 0),
            if input > 0.0 {
                format!("{}%", fixed(100.0 * c.tok.cached / input, 0))
            } else {
                "-".to_owned()
            }
        );
    }
    out.push('\n');
}

#[cfg(test)]
#[path = "reuse_tests.rs"]
mod tests;
