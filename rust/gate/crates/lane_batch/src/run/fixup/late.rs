// THE REPLY AFTER THE FIX-UP'S COMMIT (468 T40; lane-72's review finding f117, with 468 T30 and 464 T66: one fix-up for both
// sets): a fix-up owed beside the tier review ([`super::EARLY`]) whose commit ARRIVED before the review's reply was recorded red
// no longer runs the attempt with findings its builder never saw - its fix-up check would bundle them, rule them open and eject
// their change. The step's poll and a start's resume ask [`settle`] first:
//
// - THE REPLY'S UNITS the entry lacks are appended to the SAME repair ([`super::append`], its ONE `owed` wake) and the fix-up is
//   OWED AGAIN ON ITS COMMIT: a `fixup` line, the first one's fields with `base` that commit and [`AGAIN`] the batch as carried, so
//   the batch reads `awaiting its fix-up` again ([`super::waits`]: the ref still at that `base`), the queue's reader offers the
//   entry again (`l7r_queue::builder_queue::repairs`: the done line that named the commit answers no ask whose `base` it is), and
//   its builder's tree is handed out at the ref, the first commit's work in it. Its hand-in is ONE commit on top, as every fix-up's.
// - THE SECOND COMMIT ARRIVED: the two SQUASHED into ONE commit on the batch as carried (`git commit-tree`, the second's tree, the
//   first's parent, both messages so the check reads both Decisions lists), the ref moved onto it by compare-and-swap, and a
//   `fixup` line - the re-owed one's fields with `base` the batch as carried again and `squashed` the two - so the one commit is
//   taken by every reader as before (the carry, the cut's reform, the check's bundle, the end's carry): the attempt reads both.
//
// WHY squashed by the lane and not stacked: every reader of the fix-up takes ONE commit whose parent is the batch as carried
// (`Fix::top` carries one, `red::reform` picks one, the check bundles one); a stacked pair would carry the second alone.
// Label: the algorithmically easier route, the hand-in left unchanged.

use serde_json::{json, Value};

use super::{arrived, asked, git, short, Lane, EARLY, KIND};
use crate::log::{self, Batch, BatchState};

// The `fixup` line's field of a fix-up owed again on its own commit: the batch as carried, where the squash puts the two.
pub const AGAIN: &str = "again";

// THE REPLY AFTER THE COMMIT SETTLED (the module's doc) for the open batch `b`: true where a line was written, so the caller reads
// the batch again.
//
// # Errors
//
// A line, the entry or the ref that could not be written.
fn settle(l: &Lane, b: &Batch) -> Result<bool, String> {
    let fixing = |_: &&Value| b.state == BatchState::Fixing;
    let Some(line) = asked(&b.lines, &b.id).filter(fixing) else {
        return Ok(false);
    };
    let Some(commit) = arrived(l.common, line) else {
        return Ok(false);
    };
    arrived_at(l, b, line, &commit)
}

// [`settle`] of batch `b` whose fix-up asked by `line` has its commit `commit` at the ref: the second of a fix-up owed again squashed
// onto the first; the first of one owed beside the review owed again where the reply is red in units its repair lacks.
fn arrived_at(l: &Lane, b: &Batch, line: &Value, commit: &str) -> Result<bool, String> {
    if line[AGAIN].is_string() {
        return squash(l, &b.id, line, commit);
    }
    if line[EARLY] != true {
        return Ok(false);
    }
    let units = super::super::snapshot::review::reply_units(l.common, b);
    let r = line["repair"].as_str().unwrap_or_default();
    let has = super::units_of(&super::entry_of(l, r));
    if units.iter().all(|u| has.contains(u)) {
        return Ok(false);
    }
    let again = again(line, commit);
    put(l, &again)?;
    let how = format!(
        "its tier review's reply recorded red after its fix-up's commit arrived ({}), owed again on top of that commit at {}: its builder adds ONE commit there, the two taken as one before the attempt reads both",
        short(commit),
        line["ref"].as_str().unwrap_or_default()
    );
    super::append(l, &b.id, &again, &units, &how).map(|_| true)
}

// The `fixup` line `line` owed again on its commit `commit`, the batch as carried kept ([`AGAIN`]).
fn again(line: &Value, commit: &str) -> Value {
    let mut again = line.clone();
    again["base"] = json!(commit);
    again[AGAIN] = line["base"].clone();
    again
}

// The re-owed fix-up `line`'s second commit `second` squashed onto the batch as carried (the module's doc).
fn squash(l: &Lane, id: &str, line: &Value, second: &str) -> Result<bool, String> {
    let (first, carried) = (
        line["base"].as_str().unwrap_or_default(),
        line[AGAIN].as_str().unwrap_or_default(),
    );
    let message = |c: &str| git(l.common, &["log", "-1", "--format=%B", c]).1;
    let words = format!("{}\n\n{}", message(first).trim(), message(second).trim());
    let tree = format!("{second}^{{tree}}");
    let made = git(
        l.common,
        &["commit-tree", &tree, "-p", carried, "-m", &words],
    );
    let one = made.1.trim().to_owned();
    let name = line["ref"].as_str().unwrap_or_default();
    if made.0 != Some(0) || git(l.common, &["update-ref", name, &one, second]).0 != Some(0) {
        return Err(format!(
            "lane: batch {id}: its fix-up's two commits ({} on {}) could not be made one on the batch as carried ({}) at {name} - the batch stays open, nothing taken: {}",
            short(second),
            short(first),
            short(carried),
            made.2.trim()
        ));
    }
    put(l, &settled(line, second)).map(|()| true)
}

// The re-owed `fixup` line `line` once its two commits, the second `second`, are one on the batch as carried.
fn settled(line: &Value, second: &str) -> Value {
    let mut settled = line.clone();
    settled["base"] = line[AGAIN].clone();
    settled["squashed"] = json!([line["base"], second]);
    if let Some(o) = settled.as_object_mut() {
        o.remove(AGAIN);
    }
    settled
}

// A `fixup` line written with `fields` (the event and the time the lane's own).
fn put(l: &Lane, fields: &Value) -> Result<(), String> {
    let mut fields = fields.clone();
    if let Some(o) = fields.as_object_mut() {
        o.remove("event");
        o.remove("utc");
    }
    l.append(KIND, &fields)
}

// BATCH `b` ONCE [`settle`] HAS HAD ITS TURN: as it was where nothing was written, read again where a line was - and none where the
// log then reads as nothing (a read that fails gives no line): the caller stops, since the batch it had lacks the lines `settle`
// wrote and would run the attempt the re-owed fix-up must wait for (lane-77's finding f125).
//
// # Errors
//
// [`settle`]'s.
pub(in crate::run) fn fresh(l: &Lane, b: &Batch) -> Result<Option<Batch>, String> {
    settle(l, b).map(|wrote| after(l, b, wrote))
}

// [`fresh`]'s reading of batch `b`, `wrote` whether [`settle`] wrote a line of it.
fn after(l: &Lane, b: &Batch, wrote: bool) -> Option<Batch> {
    if !wrote {
        return Some(b.clone());
    }
    let all = log::batches(&log::read(l.common));
    all.into_iter().rev().find(|x| x.id == b.id)
}

#[cfg(test)]
mod tests;
