// Ends a snapshot batch stopped on rows that name no change of it, once `develop`'s tip has moved past its snapshot. A resume would run
// the same frozen snapshot into the same rows while the cure stands on `develop`, so the batch ends as `make lane-end` would end it:
// nothing ejected, its `landed` line, one `owed` line naming the rows and `develop`'s newer commit, and one
// [`super::develop::REFORMED`] line. The next step then forms its changes on `develop`'s tip, where a row beside the stop is routed to
// its change. The stops taken here are the ones `unowned.rs` would leave to the session, and those its wait on `develop` would hold
// where the tip is past the snapshot already.
//
// A batch formed again so and stopped in the same way ends again once `develop` moves past its new snapshot; only one whose rows have
// none beside them that names a change waits on `develop` instead ([`super::develop`]). The moves of `develop` are the bound: each end
// wants a tip past the snapshot the batch froze, so no snapshot runs twice for nothing. The first end's line is information
// (`ended_batch` in `landed.rs`, [`PAST`]); a later one's ([`AGAIN`]) wakes the session, since its rows refuse tip after tip.
//
// Where `develop` has not moved yet, the stop writes a [`STALE`] line. A resume reads it ([`at_resume`]) and ends the batch if
// `develop` has moved past the snapshot since, so that a restart does not run it again.
//
// A whole set's red on content no change wrote ([`super::foreign`]) ends in the same way: its [`Stop`] and its [`STALE`] line are
// marked `red`, and the batch's end says how many changes its green parts landed.

use karo_gate_land_base::branches::{self, short, DEVELOP};
use serde_json::{json, Value};

use super::super::{ended_batch, fixup, git, Lane};
use super::develop::{rebuilt, REFORMED};
use crate::log::Batch;

// The words of the end line that mark it as owing the session nothing (`landed.rs`'s `ended_batch`).
pub const PAST: &str = "its changes re-form on develop's tip by itself, once (477 T511, as the round arbiter ruled ask:lane-465-stale)";

// The words of the end line of a batch that was formed again already: it is formed again once more, and the session is told.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.stale_snapshot_reforms
pub const AGAIN: &str = "it was re-formed on develop's tip already, so it re-forms there again by itself, the session told: rows that refuse tip after tip are the session's to answer (477 T579, as the round arbiter ruled ask:lane-511-stale)";

// The lane log's event of a stop that `develop`'s tip was not yet past; a resume reads it.
pub const STALE: &str = "stale-stop";

// What stopped a batch at an attempt: the `rows` naming no change that refused its first pass, or the `red` on content no change of
// it wrote, with its attempt file.
pub struct Stop<'a> {
    rows: &'a [String],
    at: &'a str,
    red: bool,
}

impl<'a> Stop<'a> {
    #[must_use]
    pub fn row(rows: &'a [String], at: &'a str) -> Self {
        let red = false;
        Self { rows, at, red }
    }

    #[must_use]
    pub fn red(rows: &'a [String], at: &'a str) -> Self {
        let red = true;
        Self { rows, at, red }
    }
}

// The changes of batch `id` that its green parts landed, as its `push` lines name them; none for a batch run whole.
fn landed(lines: &[Value], id: &str) -> Vec<String> {
    let pushed = |x: &&Value| x["event"] == "push" && x["batch"] == id && x["failed"] != true;
    let sets: Vec<&str> = lines
        .iter()
        .filter(pushed)
        .filter_map(|x| x["set"].as_array())
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let mut changes = super::of_batch_changes(lines, id);
    changes.retain(|c| sets.iter().any(|s| c.starts_with(s)));
    changes
}

// Ends snapshot batch `id`, frozen at `d` and stopped at attempt `n` by `stop`, where `develop` is past `d`, and gives its end line.
// Otherwise it gives none and writes the [`STALE`] line for a resume to read. `tip` is `develop`'s tip where it is past `d`, as
// [`past`] reads it, and `lines` the lane's log.
//
// # Errors
//
// The line that could not be written.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.stale_snapshot_reforms
pub fn ended(
    l: &Lane,
    (id, d, n): (&str, &str, usize),
    stop: &Stop,
    lines: &[Value],
    tip: Option<String>,
) -> Result<Option<String>, String> {
    let Some(tip) = tip else {
        l.append(
            STALE,
            &json!({"batch": id, "n": n, "frozen": d, "rows": stop.rows, "attempt": stop.at, "red": stop.red}),
        )?;
        return Ok(None);
    };
    end(l, (id, d, n), stop, lines, &tip).map(Some)
}

// Writes batch `id`'s [`REFORMED`] line and gives its end line, `develop`'s tip `tip` being past its snapshot `d`.
fn end(
    l: &Lane,
    (id, d, n): (&str, &str, usize),
    &Stop { rows, at, red }: &Stop,
    lines: &[Value],
    tip: &str,
) -> Result<String, String> {
    let again = rebuilt(lines, id);
    l.append(
        REFORMED,
        &json!({"batch": id, "frozen": d, "develop": tip, "rows": rows, "attempt": at, "past": true, "again": again, "red": red}),
    )?;
    let then = if again { AGAIN } else { PAST };
    let what = if red {
        "make done red at attempt"
    } else {
        "make land's first pass refused at attempt"
    };
    let on = if red {
        "content no change of the batch wrote"
    } else {
        "a row naming no change of the batch"
    };
    let green = match landed(lines, id).len() {
        0 => "nothing landed".to_owned(),
        k => format!("{k} change(s) landed in its green parts"),
    };
    Ok(format!(
        "lane: batch {id} (develop's snapshot {}) ended - {green}, nothing ejected: {what} {n} on {on} ({}), and develop has moved past its snapshot to {} - {then}: {at}",
        short(d),
        rows.join("; "),
        short(tip)
    ))
}

// `develop`'s tip where it has moved past `d` (`d` an ancestor of it, never it); none otherwise.
//
// # Errors
//
// `develop` unreadable.
pub fn past(l: &Lane, d: &str) -> Result<Option<String>, String> {
    let holds = |t: &str| git(l.common, &["merge-base", "--is-ancestor", d, t]).0 == Some(0);
    let tip = branches::tip(&l.coordinator_tree(), DEVELOP)?;
    Ok(moved(tip, d, &holds))
}

// [`past`] over a `tip` already read; `holds` says whether a tip holds `d`.
fn moved(tip: Option<String>, d: &str, holds: &dyn Fn(&str) -> bool) -> Option<String> {
    tip.filter(|t| !t.is_empty() && t != d && holds(t))
}

// Ends open batch `b` in a resume where its last attempt ended in a [`STALE`] stop and `develop` has since moved past its snapshot;
// true where it did, and then no attempt of it runs. The caller holds the lock of the lane's tree.
//
// # Errors
//
// `develop` unreadable, or a line that could not be written.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.stale_snapshot_reforms
pub fn at_resume(l: &Lane, b: &Batch) -> Result<bool, String> {
    let Some(stop) = stop_of(b) else {
        return Ok(false);
    };
    // `develop` has not moved since the stop: the resume runs, and no second STALE line is written
    let tip = past(l, stop["frozen"].as_str().unwrap_or_default())?;
    tip.map_or(Ok(false), |tip| resumed(l, b, stop, &tip))
}

// The [`STALE`] stop that open batch `b`'s last attempt ended in. A `run` line after it means that a later attempt followed, so the
// stop is spent.
fn stop_of(b: &Batch) -> Option<&Value> {
    let of = |x: &&Value| x["event"] == "run" || x["event"] == STALE;
    let last = b.lines.iter().rfind(of);
    last.filter(|x| x["event"] == STALE)
}

// Ends open batch `b`, stopped by `stop`, on `develop`'s tip `tip`, which is past its snapshot.
fn resumed(l: &Lane, b: &Batch, stop: &Value, tip: &str) -> Result<bool, String> {
    let d = stop["frozen"].as_str().unwrap_or_default();
    let rows: Vec<String> = stop["rows"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| r.as_str().map(str::to_owned))
        .collect();
    let n = stop["n"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or_default();
    let attempt = stop["attempt"].as_str().unwrap_or_default();
    let lines = crate::log::read(l.common);
    let red = stop["red"] == true;
    let at = attempt;
    let rows = rows.as_slice();
    let line = end(l, (&b.id, d, n), &Stop { rows, at, red }, &lines, tip)?;
    fixup::ended(l, &b.id);
    let runs = b.lines.iter().filter(|x| x["event"] == "run").count();
    let landed = landed(&lines, &b.id);
    ended_batch(l, &b.id, &[], &landed, Some(line), runs, None)?;
    Ok(true)
}

#[cfg(test)]
mod tests;
