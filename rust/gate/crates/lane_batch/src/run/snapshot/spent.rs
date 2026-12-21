// A STOPPING FINDING ON A SPENT FIX-UP'S OWN COMMIT (feature 468 T157; the round arbiter's ruling `ask:468-lane-169-stopped`, its
// `tooling_fix`): a snapshot batch whose tier review leaves a stopping finding open on a commit its candidate holds that no ejection
// takes out - the fix-up's own, or a review-only change - with its one fix-up spent ([`super::review`]'s `Ask::Spent`) used to stop
// the runner with the batch open, and the arbiter ended it by hand each time (`ask:lane-22-f34`, then lane-169 at 03:10:13Z on
// 2026-12-05): ~16 minutes of stall, the re-formed batch's ~45 minutes of review, fix-up and check repeated, and an ask. Now the
// runner does what those rulings did:
//
// 1. THE BATCH ENDS, nothing landed and nothing ejected (the snapshot run's end: `fixup::ended` then `ended_batch`), its changes
//    waiting again for develop's next snapshot.
// 2. ITS FIX-UP IS CARRIED onto `staging` by the end every batch has (`fixup_carry::at_end`, 468 T122: a batch that landed nothing
//    and ejected nothing carries it) - or, where the carry stops in conflict, kept at `refs/l7r/fixup-ended/<batch>`, and the repair
//    below is told to take it first ([`step`]'s unit naming the kept commit), so the carry has its builder too.
// 3. THE FINDINGS ARE FILED AS ONE REPAIR: ONE `integrate` entry, `why` [`WHY`] (the queue's `staged::WHY_SPENT`), no `eject` line
//    and no task, its units the findings (`review <id> <class>`), its attempt the findings log - held under `main` and briefed as
//    a fix as a red merge's entry is (`make builder-brief REPAIR=r<n>`, 477 T108), its one commit handed in on
//    `staging`, which the correctness tier carries onto `develop`. At `lane-dispatch=runner` its builder is started headless
//    through the tier's `dispatch::builder::tier::owe`, as `red.rs`'s red merge starts its own (468 T144), each finding's text on
//    its `Mend:` line; else its `owed` line is the session's. A DECISION (the easier route): ONE repair for the batch's stopping
//    findings and the kept carry together, not one a finding - lane-22 and lane-169 each had one, and one builder reads them all.
// 4. THE NEXT SNAPSHOT WAITS ([`waits`], read by the step's quiet rule): no snapshot batch forms while the last such end's repair is
//    open, or answered by a commit `develop`'s tip does not yet hold. Without it develop's next snapshot would hold the fix-up as
//    an ordinary commit with the finding unfixed, its review would find it again and the ejection would take the fix-up out (the
//    ruling's step 2, the hold it asked by hand). A repair closed with no done line (`make repair-moot`) holds nothing.
//
// NEVER CARRIED TO MAIN AS A TASK: a stopping finding is fixed through `staging` and reviewed afresh in the re-formed batch, whose
// bundle reads the repair's commit as review-only (`super::REVIEW_ONLY`).

use std::path::Path;

use l7r_gate_reviews::reviews::tier_review::{self, Class};
use serde_json::{json, Value};

use super::super::seam::drive;
use super::super::{git, spec_of, Lane};
use crate::log::HandIn;

mod step;

use step::{Desc, Do, Finding, Outcome};

// The `why` of the repair entry ([`l7r_queue::builder_queue::repairs::staged::WHY_SPENT`], which the queue reads).
pub const WHY: &str = l7r_queue::builder_queue::repairs::staged::WHY_SPENT;
// The lane log's event of such an end: `batch`, `snapshot` (the tip it froze), `repair`.
pub const EVENT: &str = "spent";

// The repair entry's `batch` for batch `id`: `spent-<id>`, since an entry of the same `batch` and `ejected` set is filed once and
// the batch's fix-up entry is already `id`'s with nothing ejected (a red merge's is keyed `main-<merge>` alike).
#[must_use]
pub fn key(id: &str) -> String {
    format!("spent-{id}")
}

// Batch `id`'s end over the snapshot `d` (its `changes`, candidate in `tree`) for the stopping `found` findings (the module's doc,
// steps 3 and 4), called once its fix-up's end has carried or kept it: the entry filed, its [`EVENT`] line written, its builder
// owed - the batch's end line, decided by [`step::next`] (491 T04).
//
// # Errors
//
// A set whose feature has no spec directory in the tree, or an entry or a line that could not be written.
pub(in crate::run) fn filed(
    l: &Lane,
    id: &str,
    (d, tree): (&str, &Path),
    changes: &[HandIn],
    found: &[(String, Class)],
) -> Result<String, String> {
    let desc = read(l, id, d, found);
    let first = changes.first().map_or("", |h| h.feature.as_str());
    drive(&desc, step::next, |a| act(l, &desc, (tree, first), a))
}

// THE READER of the step's description: each finding's line, the fix-up a stopped carry kept, and the repair it was filed as.
fn read(l: &Lane, id: &str, d: &str, found: &[(String, Class)]) -> Desc {
    let log = tier_review::read(l.common);
    let finding = |(f, class): &(String, Class)| {
        let own = |x: &&Value| x["event"] == "finding" && x["batch"] == id && x["id"] == f.as_str();
        let line = log.iter().find(own);
        let word = |k: &str| line.and_then(|x| x[k].as_str()).unwrap_or_default();
        Finding {
            id: f.clone(),
            class: *class,
            on: word("commit").to_owned(),
            text: word("text").to_owned(),
        }
    };
    // the carry stopped (step 2): its kept commit is the repair's to take first
    let kept = format!("{}{id}", crate::fixup_carry::KEPT);
    let carry = git(l.common, &["rev-parse", "-q", "--verify", &kept]).1;
    let carry = carry.trim().to_owned();
    // 477 T29: a carry that stopped is filed as a repair of its own (`fixup_carry`'s `ended` entry), never taken here a second time
    let ended = format!("ended-{id}");
    let apart = crate::repairs::read(l.common)
        .into_iter()
        .find(|e| e["batch"] == ended.as_str())
        .and_then(|e| e["repair"].as_str().map(str::to_owned));
    Desc {
        id: id.to_owned(),
        d: d.to_owned(),
        found: found.iter().map(finding).collect(),
        kept: (!carry.is_empty()).then_some((kept, carry)),
        apart,
        dispatches: l7r_lane::tiers::runner_dispatches(l.common),
    }
}

// THE ACTOR: one call, its outcome, over the batch's candidate in `tree`, its repair filed under `feature`'s spec.
fn act(l: &Lane, desc: &Desc, (tree, feature): (&Path, &str), a: Do) -> Result<Outcome, String> {
    let (id, d) = (desc.id.as_str(), desc.d.as_str());
    Ok(match a {
        Do::File(units) => {
            let entry = crate::repairs::Entry {
                feature: spec_of(tree, id, feature)?,
                tasks: Vec::new(),
                kind: l7r_queue::builder_queue::repairs::INTEGRATE.to_owned(),
                ejected: Vec::new(),
                batch: key(id),
                why: WHY.to_owned(),
                units,
                attempt: tier_review::path(l.common).to_string_lossy().into_owned(),
            };
            let now = l7r_gate_core::record::repo::utc_now();
            Outcome::Filed(crate::repairs::file(l.common, &now, &entry)?)
        }
        Do::Line(repair) => {
            let fields = json!({"batch": id, "snapshot": d, "repair": repair});
            l.append(EVENT, &fields)?;
            Outcome::Line(repair)
        }
        Do::Owe { repair, line } => {
            let fields =
                json!({"id": id, "snapshot": d, "why": WHY, "repair": repair, "line": line});
            let built = crate::dispatch::builder::tier::owe(l.common, l.env, &fields)?;
            let started = built.is_some();
            Outcome::Owed { repair, started }
        }
    })
}

// Whether the last such end still holds `develop`'s next snapshot (the module's doc, step 4), `d` its tip in `clone`: no snapshot
// batch has formed since its line of `event` ([`EVENT`], or `red::WHOLE`'s end, 499 T34), and its repair is open or answered by a
// commit `d` does not hold.
pub(super) fn waits(common: &Path, clone: &Path, lane: (&[Value], &str), d: &str) -> bool {
    waits_by(common, lane, &|c| super::holds(clone, d, c))
}

// [`waits`] with whether `d` holds a commit as `holds` answers it (491 T18: the repository's reading the caller's).
fn waits_by(common: &Path, (lane, event): (&[Value], &str), holds: &dyn Fn(&str) -> bool) -> bool {
    let Some(repair) = step::last(lane, event) else {
        return false;
    };
    let dones = crate::log::pool(common);
    let answered = dones
        .iter()
        .rev()
        .find(|x| x["event"] == "done" && x["repair_of"] == repair)
        .and_then(|x| x["commit"].as_str())
        .map(holds);
    let open = || l7r_queue::builder_queue::repairs::open(common);
    step::holds(answered, &|| open().iter().any(|r| r.id == repair))
}

#[cfg(test)]
mod tests;
