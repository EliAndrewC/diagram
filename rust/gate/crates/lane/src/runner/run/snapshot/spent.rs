//! A STOPPING FINDING ON A SPENT FIX-UP'S OWN COMMIT (feature 468 T157; the round arbiter's ruling `ask:468-lane-169-stopped`, its
//! `tooling_fix`): a snapshot batch whose tier review leaves a stopping finding open on a commit its candidate holds that no ejection
//! takes out - the fix-up's own, or a review-only change - with its one fix-up spent ([`super::review`]'s `Ask::Spent`) used to stop
//! the runner with the batch open, and the arbiter ended it by hand each time (`ask:lane-22-f34`, then lane-169 at 03:10:13Z on
//! 2026-12-05): ~16 minutes of stall, the re-formed batch's ~45 minutes of review, fix-up and check repeated, and an ask. Now the
//! runner does what those rulings did:
//!
//! 1. THE BATCH ENDS, nothing landed and nothing ejected (the snapshot run's end: `fixup::ended` then `ended_batch`), its changes
//!    waiting again for develop's next snapshot.
//! 2. ITS FIX-UP IS CARRIED onto `staging` by the end every batch has (`end::carry::at_end`, 468 T122: a batch that landed nothing
//!    and ejected nothing carries it) - or, where the carry stops in conflict, kept at `refs/l7r/fixup-ended/<batch>`, and the repair
//!    below is told to take it first ([`filed`]'s unit naming the kept commit), so the carry has its builder too.
//! 3. THE FINDINGS ARE FILED AS ONE REPAIR: ONE `integrate` entry, `why` [`WHY`] (the queue's `staged::WHY_SPENT`), no `eject` line
//!    and no task, its units the findings (`review <id> <class>`), its attempt the findings log - held under `main` and briefed as
//!    a fix as a red merge's entry is (`make builder-brief T=r<n> F=main KIND=fix REPAIR=r<n>`), its one commit handed in on
//!    `staging`, which the correctness tier carries onto `develop`. At `lane-dispatch=runner` its builder is started headless
//!    through the tier's `dispatch::builder::tier::owe`, as `red.rs`'s red merge starts its own (468 T144), each finding's text on
//!    its `Mend:` line; else its `owed` line is the session's. A DECISION (the easier route): ONE repair for the batch's stopping
//!    findings and the kept carry together, not one a finding - lane-22 and lane-169 each had one, and one builder reads them all.
//! 4. THE NEXT SNAPSHOT WAITS ([`waits`], read by the step's quiet rule): no snapshot batch forms while the last such end's repair is
//!    open, or answered by a commit `develop`'s tip does not yet hold. Without it develop's next snapshot would hold the fix-up as
//!    an ordinary commit with the finding unfixed, its review would find it again and the ejection would take the fix-up out (the
//!    ruling's step 2, the hold it asked by hand). A repair closed with no done line (`make repair-moot`) holds nothing.
//!
//! NEVER CARRIED TO MAIN AS A TASK: a stopping finding is fixed through `staging` and reviewed afresh in the re-formed batch, whose
//! bundle reads the repair's commit as review-only (`super::REVIEW_ONLY`).

use std::path::Path;

use l7r_gate_land::land::branches::short;
use l7r_gate_reviews::reviews::tier_review::{self, Class};
use serde_json::{json, Value};

use super::super::{git, spec_of, Lane};
use super::red::{APART, STARTED};
use super::MODE;
use crate::log::HandIn;

/// The `why` of the repair entry ([`l7r_shared::builder_queue::repairs::staged::WHY_SPENT`], which the queue reads).
pub const WHY: &str = l7r_shared::builder_queue::repairs::staged::WHY_SPENT;
/// The lane log's event of such an end: `batch`, `snapshot` (the tip it froze), `repair`.
pub const EVENT: &str = "spent";

/// The repair entry's `batch` for batch `id`: `spent-<id>`, since an entry of the same `batch` and `ejected` set is filed once and
/// the batch's fix-up entry is already `id`'s with nothing ejected (a red merge's is keyed `main-<merge>` alike).
#[must_use]
pub fn key(id: &str) -> String {
    format!("spent-{id}")
}

/// Batch `id`'s end over the snapshot `d` (its `changes`, candidate in `tree`) for the stopping `found` findings (the module's doc,
/// steps 3 and 4), called once its fix-up's end has carried or kept it: the entry filed, its [`EVENT`] line written, its builder
/// owed - the batch's end line.
///
/// # Errors
///
/// A set whose feature has no spec directory in the tree, or an entry or a line that could not be written.
pub(in crate::runner::run) fn filed(
    l: &Lane,
    id: &str,
    (d, tree): (&str, &Path),
    changes: &[HandIn],
    found: &[(String, Class)],
) -> Result<String, String> {
    let log = tier_review::read(l.common);
    let mut units: Vec<String> = found
        .iter()
        .map(|(f, c)| format!("review {f} {}", c.word()))
        .collect();
    let texts: Vec<String> = found
        .iter()
        .map(|(f, c)| {
            let line = log
                .iter()
                .find(|x| x["event"] == "finding" && x["batch"] == id && x["id"] == f.as_str());
            let on = line.and_then(|x| x["commit"].as_str()).unwrap_or_default();
            let text = line.and_then(|x| x["text"].as_str()).unwrap_or_default();
            format!("review {f} ({}, on {}): {text}", c.word(), short(on))
        })
        .collect();
    // the carry stopped (step 2): its kept commit is the repair's to take first
    let kept = format!("{}{id}", crate::end::carry::KEPT);
    let carry = git(l.common, &["rev-parse", "-q", "--verify", &kept]).1;
    let carry = carry.trim();
    // 477 T29: a carry that stopped is filed as a repair of its own (`end::carry`'s `ended` entry), never taken here a second time
    let ended = format!("ended-{id}");
    let filed = crate::repairs::read(l.common)
        .into_iter()
        .find(|e| e["batch"] == ended.as_str())
        .and_then(|e| e["repair"].as_str().map(str::to_owned));
    if !carry.is_empty() {
        units.push(carry_unit(&kept, carry, filed.as_deref()));
    }
    let first = changes.first().map_or("", |h| h.feature.as_str());
    let entry = crate::repairs::Entry {
        feature: spec_of(tree, id, first)?,
        tasks: Vec::new(),
        kind: l7r_shared::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: key(id),
        why: WHY.to_owned(),
        units: units.clone(),
        attempt: tier_review::path(l.common).to_string_lossy().into_owned(),
    };
    let repair = crate::repairs::file(l.common, &l7r_gate_core::record::repo::utc_now(), &entry)?;
    l.append(
        EVENT,
        &json!({"batch": id, "snapshot": d, "repair": repair}),
    )?;
    let said = |how: &str| {
        format!("lane: batch {id} (develop's snapshot {}) has stopping tier review finding(s) open on a commit no ejection takes out, its one fix-up spent - {} - ended, nothing landed, nothing ejected (468 T157, the runner's own end in place of the round arbiter's): filed as integrate repair {repair}{how}; no snapshot batch forms until its commit is on develop", short(d), [texts.clone(), units[found.len()..].to_vec()].concat().join("; "))
    };
    if !l7r_shared::tiers::runner_dispatches(l.common) {
        return Ok(said(""));
    }
    let fields = json!({"id": id, "snapshot": d, "why": WHY, "repair": repair, "line": said("")});
    let built = crate::dispatch::builder::tier::owe(l.common, l.env, &fields)?;
    Ok(said(&format!(
        ", {}",
        if built.is_some() { STARTED } else { APART }
    )))
}

/// The repair's unit for the fix-up `carry` kept at `kept`: taken first by its builder, or - where the stopped carry was `filed` as
/// a repair of its own (477 T29) - named as that repair's, never picked twice.
fn carry_unit(kept: &str, carry: &str, filed: Option<&str>) -> String {
    match filed {
        Some(r) => format!("carry {kept}: filed apart as repair {r}, whose hand-in carries it"),
        None => format!("carry {kept}: take it first, git cherry-pick -n {carry}"),
    }
}

/// Whether the last such end still holds `develop`'s next snapshot (the module's doc, step 4), `d` its tip in `clone`: no snapshot
/// batch has formed since its [`EVENT`] line, and its repair is open or answered by a commit `d` does not hold.
pub(super) fn waits(common: &Path, clone: &Path, lane: &[Value], d: &str) -> bool {
    let Some(at) = lane.iter().rposition(|x| x["event"] == EVENT) else {
        return false;
    };
    if lane[at..]
        .iter()
        .any(|x| x["event"] == "batch" && x["mode"] == MODE)
    {
        return false;
    }
    let repair = lane[at]["repair"].as_str().unwrap_or_default();
    let dones = crate::log::lines_of(&common.join(l7r_shared::builder_queue::LOG));
    let answer = dones
        .iter()
        .rev()
        .find(|x| x["event"] == "done" && x["repair_of"] == repair)
        .and_then(|x| x["commit"].as_str());
    match answer {
        Some(c) => !super::holds(clone, d, c),
        None => l7r_shared::builder_queue::repairs::open(common)
            .iter()
            .any(|r| r.id == repair),
    }
}

#[cfg(test)]
mod tests;
