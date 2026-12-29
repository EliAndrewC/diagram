// The parts of a snapshot batch that this crate's own modules read. The snapshot batch itself - formed, gated, held out, reviewed
// and ended - is `run::snapshot` of the crate `rust/gate/crates/lane_snapshot`, which is built on this one, so nothing here may
// name it. Here stand the hold-out's line and the changes it took off ([`held_all`]), the hold's recheck, the candidate's ref, the
// words of a red merge's end line, the git reads of the tree, the review's wait and its reply's units ([`waits`], [`reply_units`],
// on [`step`]), a fix-up's hunks carried ([`hunks`]) and a candidate brought onto main ([`onto`]).

use std::path::Path;

use karo_gate_reviews::reviews::tier_review;
use serde_json::Value;

use super::git;
use crate::batch_ref::REF as BATCH_REF;
use crate::log::{self, Batch};

pub mod hunks;
pub mod onto;
pub mod step;

// The lane log's event of a hold-out.
pub const HELD_OUT: &str = "held-out";

// The commit that batch `id`'s copy `sha` was first picked from, followed back through the batch's hold-outs in the lane's log
// `lines`, newest first; `sha` itself where no hold-out picked it.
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

// Every change that batch `id`'s hold-outs took off its candidate, in the log's order: the `held` and `built_on` of each
// `held-out` line among `lines`, read through [`origin_of`].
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

// The seconds that a hold is left before its row is asked again: for a snapshot, with `develop` unmoved, and for a change of an
// `origin` batch, with `origin/main` unmoved (`held.rs`). A guess: only the first pass can tell whether a row still refuses, and
// it runs before the gate, so each recheck costs a pass and not a gate. For a snapshot that is twelve an hour, until a repair is
// filed after `HOLD_WAIT_S` (`rust/gate/crates/lane_snapshot/src/run/snapshot.rs`).
pub const HOLD_RECHECK_S: f64 = 300.0;

// The batch's candidate ref.
#[must_use]
pub fn ref_of(id: &str) -> String {
    format!("{BATCH_REF}{id}")
}

// The words of a red merge's end line where the runner started its repair's builder. The batch's end line is then marked moved
// ([`super::landed`]) and wakes nobody; the tier's own `owed` line, marked moved too, names the builder.
pub const STARTED: &str = "its builder started by the lane's runner (468 T144)";

// The words of a red merge's end line where the runner asked for its repair's builder and none started. The tier's own `owed`
// line, not marked moved, is the session's to answer, or marked moved where the repair waits for memory
// and the runner briefs it later, so the batch's end line owes nothing beside it.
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

// Whether the open batch `b` waits for its review's reply: its last `owed` line that names a review holds it (its state reads
// `awaiting its tier review`) and the reply is not recorded. Where that line names a fix-up ([`FIXUP`]), the reply is its check's.
// A resume passes such a batch by. `make lane-wait` reads the state alone, as neither dead nor stalled, and does not look for the
// reply, since the next step takes a held batch as soon as its reply is recorded.
//
// A batch that awaits a fix-up owed beside its review (the gate beside it went red while it ran, `stream`) waits for that reply
// too, so that the next attempt reads both. That is where the last `owed` line naming a review is the review's own, not a fix-up
// check's, and the review is still owed.
#[must_use]
pub fn waits(common: &Path, b: &Batch) -> bool {
    use log::BatchState::{Fixing, Reviewing};
    matches!(b.state, Fixing | Reviewing) && step::waiting(b, &tier_review::read(common))
}

// The units that a red reply adds to a fix-up owed beside the review: batch `b` awaits its fix-up, no fix-up check is owed yet,
// and the reply is recorded red. They are its open findings, but those on a change the batch ejected, as `review <id> <class>`;
// none otherwise.
#[must_use]
pub fn reply_units(common: &Path, b: &Batch) -> Vec<String> {
    step::reply(b, &tier_review::read(common), &log::read(common))
}
