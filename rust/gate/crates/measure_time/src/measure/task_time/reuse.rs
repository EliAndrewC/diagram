// BUILDER REUSE: each landed task's builder brief counted under the value of the `builder-reuse` knob (`karo_lane::tiers`) it was given -
// fresh, a new builder a task, or warm, the next task's brief sent to a builder that has reported - so that whoever sets the knob can
// compare the two values over like windows.
//
// A BRIEF is a `brief` line of the pool's log (`make builder-brief`'s), its value the line's `reuse`; an old line with none reads fresh,
// since every builder was fresh when it was written. A landed task's brief is the last line before its landing whose holder names it, so
// a bundle's tasks are one brief. Its MINUTES are brief to hand-in: that line to the first `done` line of the same tree and holder after
// it with `handed_in` (a refused hand-in's line is not one); a brief with none yet is `open`.
//
// Its TOKENS and CACHE READS are its tasks' builders' (`turns`), summed for the column and shown as a MEAN a brief, never a median: a
// warm builder's calls are split among its briefs by their times (`warm`), and where a builder could not be told apart one brief holds
// another's calls, which moves a median and leaves the mean as it is.
//
// The number of trees held, weighted by time, heads the table, since two windows of different concurrency are not alike.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::rc::Rc;

use serde_json::Value;

use super::super::events::{fixed, ts};
use super::super::where_time::columns::spent::Tok;
use super::book::Key;
use super::held::holder;
use super::turns::Turns;

// One value's briefs.
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    // The knob's word.
    pub word: String,
    // Its landed tasks' briefs, a bundle's one.
    pub briefs: usize,
    // Each handed-in brief's minutes, brief to hand-in.
    pub minutes: Vec<f64>,
    // Briefs with no hand-in line yet.
    pub open: usize,
    // Its builders' tokens, summed.
    pub tok: Tok,
}

// The columns, fresh first, and the landed tasks no brief names (the session's own, or a hand-built task's).
pub type Reuse = (Vec<Column>, usize);

// A brief: (when, tree, detail, its value).
type Brief = (f64, String, String, String);

// The pool logs' briefs by each (feature number, task) their holder names, and each handed-in `done` line's time by its (tree, detail),
// both in the logs' order. The logs are read once: a scan of every line for each landed task was a tenth of a day's report.
type Read = (
    HashMap<(String, String), Vec<Rc<Brief>>>,
    HashMap<(String, String), Vec<f64>>,
);

fn field(v: &Value, k: &str) -> String {
    v.get(k)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn read(pools: &[String]) -> Read {
    let (mut briefs, mut dones): Read = (HashMap::new(), HashMap::new());
    for v in pools
        .iter()
        .flat_map(|t| t.lines())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let at = ts(&field(&v, "utc")).unwrap_or(0.0);
        let (tree, detail) = (field(&v, "tree"), field(&v, "detail"));
        if v["event"] == "brief" {
            let (feature, tasks) = holder(&detail);
            let word = Some(field(&v, "reuse"))
                .filter(|w| !w.is_empty())
                .unwrap_or_else(|| "fresh".to_owned());
            let b = Rc::new((at, tree, detail, word));
            for task in tasks {
                let key = (feature.clone(), task);
                briefs.entry(key).or_default().push(b.clone());
            }
        } else if v["event"] == "done" && v["handed_in"] == true {
            dones.entry((tree, detail)).or_default().push(at);
        }
    }
    (briefs, dones)
}

// The columns over the pool logs `pools` for the `landed` tasks, their builders' tokens from `turns`.
#[must_use]
#[expect(clippy::implicit_hasher, reason = "the report's own maps, one hasher")]
pub fn of(pools: &[String], landed: &[(f64, Key)], turns: &HashMap<Key, Turns>) -> Reuse {
    let (named, dones) = read(pools);
    let mut briefs: Vec<(Rc<Brief>, Vec<Key>)> = Vec::new();
    let mut none = 0;
    for (t, k) in landed {
        let number = k.0.split('-').next().unwrap_or_default();
        let own = named.get(&(number.to_owned(), k.1.clone()));
        let Some(b) = own.and_then(|own| own.iter().rfind(|b| b.0 <= *t)) else {
            none += 1;
            continue;
        };
        match briefs.iter_mut().find(|(x, _)| x == b) {
            Some((_, keys)) => keys.push(k.clone()),
            None => briefs.push((b.clone(), vec![k.clone()])),
        }
    }
    let mut cols: Vec<Column> = Vec::new();
    for (b, keys) in briefs {
        let (from, tree, detail, word) = &*b;
        let handed = dones.get(&(tree.clone(), detail.clone()));
        let done = handed.and_then(|d| d.iter().find(|at| *at >= from));
        let i = if let Some(i) = cols.iter().position(|c| c.word == *word) {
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
            Some(at) => c.minutes.push((at - from) / 60.0),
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

// The section, headed by the window's trees held time-weighted (`trees`).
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
