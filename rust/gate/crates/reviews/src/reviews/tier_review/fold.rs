//! A TRIVIAL FINDING FOLDED INTO THE NEXT FIX-UP (468 T152; the GM 2026-12-04: a defect counts "only if defect means a real defect
//! and not a lint error we're trivially fixing which shouldn't even be its own task"): the fix-up check's carry (the lane crate's
//! `review::carry`) files a `stops: no` finding as a task - but one the task crate's `task_add::trivial::class` reads as trivial (a
//! prose finding: a comment, a doc, a message; a lint) it FOLDS: a `folded` line ([`fold`]) in place of a task, which answers it as a
//! deferral does. The next fix-up the lane's runner starts, of any batch, is handed each fold still [`pending`] in its list to mend
//! (the lane crate's `dispatch::builder::mend`), and a `folded-to` line ([`hand`]) names that batch, so no later fix-up is handed it
//! again; a restart of that same fix-up is handed it once more, and a fold handed to a fix-up later voided is handed out again.
//!
//! WHY the next fix-up and not this batch's: the carry runs after the batch's ONE fix-up was checked (the lane's rule, one fix-up a
//! batch), so the only pass left that makes small fixes in place is the next batch's - the 468 T91 builder that already mends
//! lint, wordings and doc lines. WHY handed once and not checked: the next fix-up check judges that builder's whole diff and its
//! `Decisions:` list, which says why for a fold it left - told which folds were handed ([`handed`], its bundle's own heading, review
//! f221 of lane-164), so a fold mended outside the batch's files is no scope finding; a fold its builder skipped is still in this
//! log (`make tier-review`), a trivial wording, never a wrong outcome (the route chosen as the easier one: a second answer per fold
//! would add a verb to the check's reply grammar).

use std::path::Path;

use serde_json::{json, Value};

use super::append;

/// A fold still to be mended: the batch and id of its finding, its class and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folded {
    pub batch: String,
    pub id: String,
    pub class: String,
    pub text: String,
}

/// `batch`'s finding `id` folded (the module's doc): one `folded` line, where none folds it yet.
///
/// # Errors
///
/// The log that cannot be written.
pub fn fold(common: &Path, now: &str, batch: &str, id: &str) -> Result<(), String> {
    let log = super::read(common);
    let folded = |l: &Value| l["event"] == "folded" && l["batch"] == batch && l["id"] == id;
    if log.iter().any(folded) {
        return Ok(());
    }
    append(
        common,
        &[json!({"utc": now, "event": "folded", "batch": batch, "id": id})],
    )
}

/// The folds of `log` a fix-up of batch `to` is handed: each `folded` finding no live `folded-to` line hands to another batch, in
/// the log's order. A `folded-to` line is dead once a `voided` line of its batch follows it (review f221 of lane-164): that fix-up
/// was dropped, so the fold was never mended and goes to the next fix-up again.
#[must_use]
pub fn pending(log: &[Value], to: &str) -> Vec<Folded> {
    let mut out: Vec<Folded> = Vec::new();
    for f in log.iter().filter(|l| l["event"] == "folded") {
        let elsewhere = log.iter().enumerate().any(|(i, l)| {
            same(l, "folded-to", f)
                && l["to"] != to
                && !log[i..]
                    .iter()
                    .any(|v| v["event"] == "voided" && v["batch"] == l["to"])
        });
        if elsewhere {
            continue;
        }
        if let Some(fold) = of(log, f) {
            if !out.contains(&fold) {
                out.push(fold);
            }
        }
    }
    out
}

/// The folds of `log` handed to batch `to`'s fix-up (its `folded-to` lines), in the log's order: what its fix-up check is told it
/// was asked to mend outside the batch's files (review f221 of lane-164).
#[must_use]
pub fn handed(log: &[Value], to: &str) -> Vec<Folded> {
    // [`hand`] writes one `folded-to` line a fold and batch, so no fold is listed twice
    log.iter()
        .filter(|l| l["event"] == "folded-to" && l["to"] == to)
        .filter_map(|l| of(log, l))
        .collect()
}

/// Whether `l` is an `event` line of the same batch and finding id as `f`.
fn same(l: &Value, event: &str, f: &Value) -> bool {
    l["event"] == event && l["batch"] == f["batch"] && l["id"] == f["id"]
}

/// The fold `f` (a `folded` or `folded-to` line) names, read with its `finding` line; none where no finding line holds its id.
fn of(log: &[Value], f: &Value) -> Option<Folded> {
    let found = log.iter().find(|l| same(l, "finding", f))?;
    let field = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().to_owned();
    Some(Folded {
        batch: field(f, "batch"),
        id: field(f, "id"),
        class: field(found, "class"),
        text: field(found, "text"),
    })
}

/// The folds `folds` handed to batch `to`'s fix-up: a `folded-to` line each, where none hands it there yet.
///
/// # Errors
///
/// The log that cannot be written.
pub fn hand(common: &Path, now: &str, to: &str, folds: &[Folded]) -> Result<(), String> {
    let log = super::read(common);
    let lines: Vec<Value> = folds
        .iter()
        .filter(|f| {
            !log.iter().any(|l| {
                l["event"] == "folded-to"
                    && l["batch"] == f.batch.as_str()
                    && l["id"] == f.id.as_str()
                    && l["to"] == to
            })
        })
        .map(|f| json!({"utc": now, "event": "folded-to", "batch": f.batch, "id": f.id, "to": to}))
        .collect();
    if lines.is_empty() {
        return Ok(());
    }
    append(common, &lines)
}

#[cfg(test)]
mod tests;
