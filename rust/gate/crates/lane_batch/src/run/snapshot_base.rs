// THE SNAPSHOT BATCH'S PARTS THE RUN BELOW IT READS (499 T99): the snapshot batch itself - formed, gated, held out, reviewed and
// ended - is `l7r_gate_lane_snapshot`'s `run::snapshot`, built on this crate; what this crate's own modules read of it stands here, so
// nothing here names the crate above it: the hold-out's line and the changes it took off ([`held_all`]), the hold's recheck, the
// candidate's ref and the words a red merge's end line says, the tree's git reads, the review's wait and its reply's units
// ([`waits`], [`reply_units`], read by [`step`]), a fix-up's hunks carried ([`hunks`]) and a candidate brought onto main ([`onto`]).

use std::path::Path;

use l7r_gate_reviews::reviews::tier_review;
use serde_json::Value;

use super::git;
use crate::batch_ref::REF as BATCH_REF;
use crate::log::{self, Batch};

pub mod hunks;
pub mod onto;
pub mod step;

// The lane log's event of a hold-out.
pub const HELD_OUT: &str = "held-out";

// The commit batch `id`'s copy `sha` was picked from by its hold-outs (`lines`, the lane's log), followed back through each, newest
// first; `sha` itself where no hold-out picked it.
#[must_use]
pub fn origin_of(lines: &[Value], id: &str, sha: &str) -> String {
    lines
        .iter()
        .rev()
        .filter(|x| x["event"] == HELD_OUT && x["batch"] == id)
        .flat_map(|x| x["picked"].as_array().into_iter().flatten())
        .fold(sha.to_owned(), |at, p| {
            match (p[0].as_str(), p[1].as_str()) {
                (Some(old), Some(new)) if new == at => old.to_owned(),
                _ => at,
            }
        })
}

// Every change batch `id`'s hold-outs took off its candidate (each `held-out` line's `held` and `built_on` among `lines`, read
// through [`origin_of`]), in the log's order.
#[must_use]
pub fn held_all(lines: &[Value], id: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for x in lines
        .iter()
        .filter(|x| x["event"] == HELD_OUT && x["batch"] == id)
    {
        let shas = ["held", "built_on"]
            .iter()
            .flat_map(|k| x[*k].as_array().into_iter().flatten())
            .filter_map(Value::as_str);
        for sha in shas {
            let from = origin_of(lines, id, sha);
            if !all.contains(&from) {
                all.push(from);
            }
        }
    }
    all
}

// The seconds a snapshot a hold ended waits, `develop` unmoved, before the next is formed to ask the row again (a GUESS knob, this
// task's: the first pass alone reads whether a row still refuses, and it runs before the gate, so each recheck costs a pass, not a
// gate - 12 an hour to the snapshot's `HOLD_WAIT_S`).
pub const HOLD_RECHECK_S: f64 = 300.0;

// The batch's candidate ref.
#[must_use]
pub fn ref_of(id: &str) -> String {
    format!("{BATCH_REF}{id}")
}

// The words a red merge's end line says where the runner started its repair's builder (468 T144): the batch's end line is written
// moved ([`super::landed`]), the tier's own `owed` line, moved, naming the builder.
pub const STARTED: &str = "its builder started by the lane's runner (468 T144)";

// The words a red merge's end line says where the runner asked its repair's builder and none started (468 T144): the tier's own
// `owed` line, unmoved, is the session's; the batch's end line owes nothing beside it.
pub const APART: &str = "its builder not started: the repair's own owed line asks it (468 T144)";

#[must_use]
pub fn holds(dir: &Path, tip: &str, sha: &str) -> bool {
    git(dir, &["merge-base", "--is-ancestor", sha, tip]).0 == Some(0)
}

#[must_use]
pub fn head(tree: &Path) -> String {
    git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned()
}

pub fn clean(tree: &Path) {
    let _ = git(tree, &["cherry-pick", "--abort"]);
    let _ = git(tree, &["revert", "--abort"]);
    let _ = git(tree, &["merge", "--abort"]);
    let _ = git(tree, &["reset", "-q", "--hard"]);
    let _ = git(tree, &["clean", "-fdq"]);
}

// Whether the open batch `b` waits for its review's reply: held by its `owed` line (its state `awaiting its tier review`, the lane
// log's one mapping, 464 T19) and the reply not recorded - where that line names a fix-up ([`FIXUP`], 464 T28), its check's reply. A resume passes it by; `make lane-wait` reads the state alone as neither
// dead nor stalled (`crate::wake`, which asks no reply: a held batch whose reply is recorded is the next step's at once).
//
// A batch AWAITING A FIX-UP OWED BESIDE ITS REVIEW (468 T25: the gate beside it red while it ran, `stream`) waits for that reply
// too, its fix-up's commit taken only once the reply is recorded, so the next attempt reads both - where its last `owed` line
// holding a review is the review's own (no fix-up check) and the review still owed.
#[must_use]
pub fn waits(common: &Path, b: &Batch) -> bool {
    use log::BatchState::{Fixing, Reviewing};
    matches!(b.state, Fixing | Reviewing) && step::waiting(b, &tier_review::read(common))
}

// THE REPLY'S UNITS FOR A FIX-UP OWED BESIDE THE REVIEW (468 T30): batch `b` awaiting its fix-up, its last `owed` line holding a
// review the review's own (no fix-up check owed yet, as [`waits`] reads it) and the reply recorded RED - its open findings but
// those on a change the batch ejected (464 T32), as units (`review <id> <class>`); none otherwise.
#[must_use]
pub fn reply_units(common: &Path, b: &Batch) -> Vec<String> {
    step::reply(b, &tier_review::read(common), &log::read(common))
}
