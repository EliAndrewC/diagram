// A batch whose one fix-up is spent while its tier review leaves a stopping finding open on a commit that no ejection takes out:
// the fix-up's own, or a review-only change ([`super::review`]'s `Ask::Spent`). Stopping the runner there would leave the batch
// open until someone ended it by hand, so the runner ends it itself:
//
// 1. The batch ends, nothing landed and nothing ejected (`fixup::ended`, then `ended_batch`), and its changes wait for develop's
//    next snapshot.
// 2. Its fix-up is carried onto `staging` by the end every batch has (`fixup_carry::at_end`). Where that carry stops in conflict,
//    the fix-up is kept at `refs/karo/fixup-ended/<batch>`, and a unit of the repair below names it ([`step`]): to be taken first,
//    or, where the stopped carry was filed as a repair of its own, as that repair's.
// 3. The findings are filed as one repair: one `integrate` entry with `why` [`WHY`], no `eject` line and no task, its units the
//    findings (`review <id> <class>`) and its attempt the findings log. It is held under `main` and briefed as a fix, as a red
//    merge's entry is (`make builder-brief REPAIR=r<n>`). Its one commit is handed in on `staging`, and the correctness tier
//    carries it onto `develop`. At `lane-dispatch=runner` its builder is started headless through `dispatch::builder::tier::owe`,
//    as a red merge's is, each finding's text on its `Mend:` line; else its `owed` line is the session's. All the batch's stopping
//    findings go into one repair, not one each, so that one builder reads them all; this was the easier route.
// 4. The next snapshot waits ([`waits`], read by the step's quiet rule): no snapshot batch forms while the last such end's repair
//    is open, or is answered by a commit that `develop`'s tip does not hold yet. Otherwise develop's next snapshot would hold the
//    fix-up as an ordinary commit with the finding unfixed, its review would find it again, and the ejection would take the fix-up
//    out. A repair closed with no done line (`make repair-moot`) holds nothing.
//
// A stopping finding is never carried to main as a task: it is fixed through `staging` and reviewed afresh in the re-formed batch,
// whose bundle reads the repair's commit as review-only (`super::REVIEW_ONLY`).

use std::path::Path;

use karo_gate_reviews::reviews::tier_review::{self, Class};
use serde_json::{json, Value};

use super::super::seam::drive;
use super::super::{git, spec_of, Lane};
use crate::log::HandIn;

mod step;

use step::{Desc, Do, Finding, Outcome};

// The `why` of the repair entry ([`karo_queue::builder_queue::repairs::staged::WHY_SPENT`], which the queue reads).
pub const WHY: &str = karo_queue::builder_queue::repairs::staged::WHY_SPENT;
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
// owed. Returns the batch's end line. The calls are decided by [`step::next`].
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
    // the carry stopped (step 2): its kept commit is the repair's to take first
    let kept = format!("{}{id}", crate::fixup_carry::KEPT);
    let carry = git(l.common, &["rev-parse", "-q", "--verify", &kept]).1;
    let desc = read(l, (id, d), found, (kept, carry.trim()));
    let owe = |fields: &Value| {
        let built = crate::dispatch::builder::tier::owe(l.common, l.env, fields)?;
        Ok(built.is_some())
    };
    filed_as(l, &desc, (tree, changes), &owe)
}

// [`filed`] over its description, its builder owed by `owe`, which answers whether it was started.
fn filed_as(
    l: &Lane,
    desc: &Desc,
    (tree, changes): (&Path, &[HandIn]),
    owe: &dyn Fn(&Value) -> Result<bool, String>,
) -> Result<String, String> {
    let first = changes.first().map_or("", |h| h.feature.as_str());
    drive(desc, step::next, |a| act(l, desc, (tree, first), owe, a))
}

// THE READER of the step's description: each finding's line, the ref `kept` and the commit `carry` a stopped carry kept the fix-up
// at (empty where none stopped), and the repair that carry was filed as.
fn read(
    l: &Lane,
    (id, d): (&str, &str),
    found: &[(String, Class)],
    (kept, carry): (String, &str),
) -> Desc {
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
    // a carry that stopped is filed as a repair of its own (`fixup_carry`'s `ended` entry), so this repair must not take it a
    // second time
    let ended = format!("ended-{id}");
    let apart = crate::repairs::read(l.common)
        .into_iter()
        .find(|e| e["batch"] == ended.as_str())
        .and_then(|e| e["repair"].as_str().map(str::to_owned));
    Desc {
        id: id.to_owned(),
        d: d.to_owned(),
        found: found.iter().map(finding).collect(),
        kept: (!carry.is_empty()).then(|| (kept, carry.to_owned())),
        apart,
        dispatches: karo_lane::tiers::runner_dispatches(l.common),
    }
}

// THE ACTOR: one call, its outcome, over the batch's candidate in `tree`, its repair filed under `feature`'s spec and its builder
// owed by `owe`.
fn act(
    l: &Lane,
    desc: &Desc,
    (tree, feature): (&Path, &str),
    owe: &dyn Fn(&Value) -> Result<bool, String>,
    a: Do,
) -> Result<Outcome, String> {
    let (id, d) = (desc.id.as_str(), desc.d.as_str());
    Ok(match a {
        Do::File(units) => {
            let entry = crate::repairs::Entry {
                feature: spec_of(tree, id, feature)?,
                tasks: Vec::new(),
                kind: karo_queue::builder_queue::repairs::INTEGRATE.to_owned(),
                ejected: Vec::new(),
                batch: key(id),
                why: WHY.to_owned(),
                units,
                attempt: tier_review::path(l.common).to_string_lossy().into_owned(),
            };
            let now = karo_gate_core::record::repo::utc_now();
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
            let started = owe(&fields)?;
            Outcome::Owed { repair, started }
        }
    })
}

// Whether the last such end still holds `develop`'s next snapshot (the module's doc, step 4), `d` its tip in `clone`: no snapshot
// batch has formed since its line of `event` ([`EVENT`], or `red::WHOLE` for a red that names no unit), and its repair is open or
// answered by a commit `d` does not hold.
pub(super) fn waits(common: &Path, clone: &Path, lane: (&[Value], &str), d: &str) -> bool {
    waits_by(common, lane, &|c| super::holds(clone, d, c))
}

// [`waits`], with `holds` answering whether `d` holds a commit.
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
    let open = || karo_queue::builder_queue::repairs::open(common);
    step::holds(answered, &|| open().iter().any(|r| r.id == repair))
}

#[cfg(test)]
mod tests;
