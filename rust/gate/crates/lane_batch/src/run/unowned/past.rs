// A STOP ON A STALE SNAPSHOT (477 T511, the round arbiter's ruling `ask:lane-465-stale`): a snapshot batch's first pass refused on
// rows naming no change of the batch - the stop `unowned.rs` keeps as the session's (a row beside naming a change of it, so 477
// T151's wait on `develop` does not take it), or since 497 T62 that wait's own rows, the first time - where `develop`'s tip has moved past the batch's snapshot (the snapshot an ancestor
// of it, never it), ENDS THE BATCH as `make lane-end` would: nothing landed or ejected, its `landed` line and ONE `owed` line naming
// the rows and `develop`'s newer commit, and one [`super::develop::REFORMED`] line - so the next step forms its changes on
// `develop`'s tip by itself, and a row beside is routed to its change there. WHY: lane-444 (11.5 minutes in the lane's log, formed
// 11:18:04Z, ended 11:29:35Z) and lane-465 (2026-12-13/14, 3 attempts, 43 changes held) each stopped every attempt on such a row,
// their snapshot older than the fix on `develop`, and each waited on an arbiter ask and a hand lane-end.
//
// AGAIN AND AT A RESTART (477 T579, the round arbiter's ruling `ask:lane-511-stale`, process-fault): a batch so re-formed, stopped
// the same way, is ended again once `develop` moves past ITS snapshot - T511's once had left it the session's stop, and lane-511
// (lane-510 re-formed, 2026-12-15) was refused at attempts 1-5 on rows `develop` 1c9dca47d6 answered, the runner dead 3 times in
// an hour, nothing landed. The bound is `develop`'s own moves: each end wants a tip past the snapshot the batch froze, so no
// snapshot is run twice for nothing. The first end's line is info (`landed.rs`'s `ended_batch`, [`PAST`]); a later one's
// ([`AGAIN`]) wakes the session, its rows refusing tip after tip. And a stop so made writes a [`STALE`] line, read by a resume
// ([`at_resume`]): a restart whose `develop` has moved past the snapshot since ends the batch there, its frozen snapshot never run
// again.
//
// A WHOLE SET'S RED SO ENDED (497 T84, [`super::foreign`]): its [`Stop`] is a red's, its [`STALE`] line carries `red`, and the batch's
// end names what its green parts landed.

use l7r_gate_land::land::branches::{self, short, DEVELOP};
use serde_json::{json, Value};

use super::super::{ended_batch, fixup, git, Lane};
use super::develop::{rebuilt, REFORMED};
use crate::log::Batch;

// The words of the end line that mark it as owing the session nothing (`landed.rs`'s `ended_batch`).
pub const PAST: &str = "its changes re-form on develop's tip by itself, once (477 T511, as the round arbiter ruled ask:lane-465-stale)";

// The words of a re-formed batch's end line (the module's doc): its changes re-form again, the session told.
pub const AGAIN: &str = "it was re-formed on develop's tip already, so it re-forms there again by itself, the session told: rows that refuse tip after tip are the session's to answer (477 T579, as the round arbiter ruled ask:lane-511-stale)";

// The lane log's event of a stop on a stale snapshot whose `develop` was not yet past it (the module's doc): a resume reads it.
pub const STALE: &str = "stale-stop";

// What stopped a batch at an attempt: the `rows` naming no change that refused its first pass, or the `red` on content no change of
// it wrote, with its attempt file.
pub(super) struct Stop<'a> {
    rows: &'a [String],
    at: &'a str,
    red: bool,
}

impl<'a> Stop<'a> {
    pub(super) fn row(rows: &'a [String], at: &'a str) -> Self {
        let red = false;
        Self { rows, at, red }
    }

    pub(super) fn red(rows: &'a [String], at: &'a str) -> Self {
        let red = true;
        Self { rows, at, red }
    }
}

// The changes of batch `id` its green parts landed, as its `push` lines name them (497 T84); none of a batch run whole.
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

// THE END (the module's doc) of snapshot batch `id`, frozen at `d`, stopped at attempt `n` by `stop` (the lane's
// `lines`): its end line where `develop`'s tip is past `d`; none otherwise, the [`STALE`] line written for a resume to read.
//
// `tip` is `develop`'s where it is past `d`, as [`past`] read it (491 T05).
//
// # Errors
//
// The line that could not be written.
pub(super) fn ended(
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

// The end itself of batch `id` (the module's doc), `develop`'s tip `tip` past its snapshot `d`: its [`REFORMED`] line written and
// its end line said.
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
pub(super) fn past(l: &Lane, d: &str) -> Result<Option<String>, String> {
    let holds = |t: &str| git(l.common, &["merge-base", "--is-ancestor", d, t]).0 == Some(0);
    let tip = branches::tip(&l.coordinator_tree(), DEVELOP)?;
    Ok(moved(tip, d, &holds))
}

// [`past`] over the `tip` read, `holds` whether a tip holds `d` (491 T05).
fn moved(tip: Option<String>, d: &str, holds: &dyn Fn(&str) -> bool) -> Option<String> {
    tip.filter(|t| !t.is_empty() && t != d && holds(t))
}

// THE RESUME (the module's doc; the lane's tree's lock the caller's): open batch `b` whose last attempt ended in a [`STALE`] stop,
// ended where `develop` has since moved past its snapshot - true where it was, and no attempt of it runs.
//
// # Errors
//
// `develop` unreadable, or a line that could not be written.
pub(in crate::run) fn at_resume(l: &Lane, b: &Batch) -> Result<bool, String> {
    let Some(stop) = stop_of(b) else {
        return Ok(false);
    };
    // develop unmoved since the stop: the resume runs as before, and no second STALE line is written
    let tip = past(l, stop["frozen"].as_str().unwrap_or_default())?;
    tip.map_or(Ok(false), |tip| resumed(l, b, stop, &tip))
}

// The [`STALE`] stop open batch `b`'s last attempt ended in, read by its `run` line or the stop after it: one a later attempt
// followed is spent.
fn stop_of(b: &Batch) -> Option<&Value> {
    let of = |x: &&Value| x["event"] == "run" || x["event"] == STALE;
    let last = b.lines.iter().rfind(of);
    last.filter(|x| x["event"] == STALE)
}

// Open batch `b`, stopped by `stop`, ended on `develop`'s tip `tip` past its snapshot (491 T05: read before).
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
