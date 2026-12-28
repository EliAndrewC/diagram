// THE SHORT TABLE of what held a task up and what ran beside it: a row a kind of work, from the `held` field of its lines
// ([`super::super::parts`]).
//
// ITS FIRST COLUMN ADDS UP to the task's minutes less the time it lay idle, which is told under the table. A line logged before the field
// was has none of it, and the minutes no row holds are a row of their own.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde_json::Value;

use super::{
    fixed, head, id_key, key_of, line, list, share, tasks_of, Known, Read, Row, Sum, Task,
};

// The row that small rows are summed in, and the least share of the minutes that held the task up a row of its own has, in either column.
// GUESS: a table of a dozen rows, none of them worth a question.
// PROCESS: NONE (how a table is cut, no process decision)
const LEAST: f64 = 0.02;
// Minutes under which a difference is the rounding of the rows.
// PROCESS: NONE (rounding, no process decision)
const ROUNDING: f64 = 0.1;
const NO_ROWS: &str = "logged before what held a task up was, so not told apart";

// Each row's minutes: those that held the task up, and those beside.
pub(super) type Rows = BTreeMap<String, (f64, f64)>;

// Adds the rows of a line's `held` field to `rows`.
pub(super) fn add(rows: &mut Rows, field: &Value) {
    for (row, of) in field.as_object().into_iter().flatten() {
        let min = |i: usize| of[i].as_f64().unwrap_or(0.0);
        let e = rows.entry(row.clone()).or_default();
        *e = (e.0 + min(0), e.1 + min(1));
    }
}

// The table of `sum`, and its idle time under it.
// PROCESS: GATE_TIME_ATTRIBUTED.blocking_told_apart
pub(super) fn table(out: &mut String, sum: &Sum) {
    let all = sum.at_work();
    head(
        out,
        &[
            "what",
            "held the task up, min",
            "share",
            "ran beside it, min",
        ],
    );
    let small = |of: &(f64, f64)| of.0.max(of.1) < LEAST * all;
    let mut rows: Vec<(String, (f64, f64))> = Vec::new();
    let (mut rest, mut kinds) = ((0.0, 0.0), 0);
    for (row, of) in &sum.held {
        if small(of) {
            rest = (rest.0 + of.0, rest.1 + of.1);
            kinds += 1;
        } else {
            rows.push((row.clone(), *of));
        }
    }
    rows.sort_by(|a, b| {
        (b.1 .0, b.1 .1)
            .partial_cmp(&(a.1 .0, a.1 .1))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    if kinds > 0 {
        rows.push((format!("smaller rows, {kinds} of them"), rest));
    }
    let told: f64 = sum.held.values().map(|of| of.0).sum();
    if all - told > ROUNDING {
        rows.push((NO_ROWS.to_owned(), (all - told, 0.0)));
    }
    for (row, (held, beside)) in rows {
        line(
            out,
            &[row, fixed(held, 1), share(held, all), fixed(beside, 1)],
        );
    }
    line(
        out,
        &[
            "all that held it up".to_owned(),
            fixed(all, 1),
            share(all, all),
            "never added".to_owned(),
        ],
    );
    let _ = writeln!(out, "\nIdle, left out: {} min.", fixed(sum.idle(), 1));
}

// The page's first section: the table of the median task by the minutes that held it up.
pub(super) fn median(out: &mut String, tasks: &[&Task]) {
    let rank = tasks.len().div_ceil(2);
    if let Some(t) = tasks.len().checked_sub(rank).and_then(|i| tasks.get(i)) {
        let _ = writeln!(
            out,
            "## What held the median task up, and what ran beside it: {} ({})\n",
            t.name, t.kind
        );
        table(out, &t.sum);
        out.push('\n');
    }
}

// The lines of the log that name the task `feature` `id`, or mended it: a reading of the whole log takes half a minute.
pub(super) fn rows_of(rows: Vec<Row>, (feature, id): &(String, String)) -> Vec<Row> {
    let this = (feature.clone(), id_key(id));
    let mended = format!("{feature}:{id}");
    let of = |r: &Row| {
        key_of(r).is_some_and(|k| tasks_of(&k).contains(&this)) || list(r, "for").contains(&mended)
    };
    rows.into_iter().filter(of).collect()
}

// The table of each line that holds the task `feature` `id`, a repair or a fix round of it too.
pub(super) fn of_task(read: &Read, (feature, id): &(String, String)) -> Result<String, String> {
    let mut out = String::new();
    for t in read
        .tasks
        .iter()
        .chain(&read.mends)
        .filter(|t| t.known == Known::Whole)
    {
        let _ = writeln!(
            out,
            "# What held {} ({}) up, and what ran beside it\n",
            t.name, t.kind
        );
        table(&mut out, &t.sum);
        out.push('\n');
    }
    if out.is_empty() {
        return Err(format!(
            "the usage log holds no minutes of {feature} {id}: a task has them once it is handed in ({})",
            super::FILL
        ));
    }
    Ok(out)
}
