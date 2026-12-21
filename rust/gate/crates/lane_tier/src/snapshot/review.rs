// THE TIER REVIEW ASKED BY THE CORRECTNESS TIER (483 T55; FR-012 as amended 2026-11-28, late evening; 483 T51 refused the knob's
// value while no tier asked it): at `review-tier` `staged-to-develop` each snapshot is reviewed before it moves `develop`, as the
// snapshot batch's `lane_snapshot/src/run/snapshot/review.rs` reviews a batch before it moves main at `develop-to-main`.
//
// - THE OWED LINE ([`owe`]): at the snapshot's `snapshot` line, before its checks, its bundle (`crate::review::write_bundle` over
//   the chain's changes less the merges that took main and the tier's own reverts, [`reviewed`]) and ONE `owed` line of the tier
//   (`batch` the snapshot's id, `review` the bundle, `changes` the reviewed commits - what `make tier-review DO=record
//   BATCH=check-<n>` reads, `crate::review`'s `commits`), moved to the runner's `tier-cycle` dispatch where the clone's
//   `lane-dispatch` is `runner` (`crate::dispatch::moved`). None where the snapshot holds no change to review.
// - THE GATE BESIDE: the snapshot's own checks, run after the owed line while the reviewer reads.
// - HELD ([`hold`]): green checks whose review is not yet green write one `held` line and leave `develop` where it stands. Each
//   later step reads the standing hold first ([`poll`]): OWED, the step waits (no new snapshot); GREEN, `develop` moved to the held
//   snapshot as a green run moves it (`super::moved_to`); RED, below. A red check run is read as ever (placed, bisected, ejected)
//   and its review left: the run again is a new snapshot whose own bundle shows each change's earlier verdict.
// - RED: each open finding on a change of the held chain is ejected as a placed red is (`red.rs`'s `one`, its units `review <id>
//   <class>`), one `released` line, and the next step runs the snapshot again over `staging` as the ejection left it. THE FIX-UP
//   CHECK's place is the ejected change's repair: a fresh builder hands it in onto `staging`, and the next snapshot's review reads it.
// - SPENT: a finding on a commit no ejection takes out (a merge, a revert, a commit the held chain does not review) ends the hold -
//   ONE `integrate` repair `why` `review` filed with its owed line (`dispatch::builder::tier::owe`), nothing ejected, one `released`
//   line `spent`, `develop` unmoved; the tier waits for `staging` to move (`super::ran_red` reads the spent snapshot as a red one).
// - BISECTION: a green prefix moves `develop` at no review ([`asked_here`]; `red.rs`'s `bisect`): it only finds the red change.

use std::path::Path;

use l7r_gate_land_base::branches::{self, short, DEVELOP};
use l7r_gate_reviews::reviews::tier_review::{self, State};
use l7r_lane::lane_log::write;
use l7r_lane::tiers::ReviewTier;
use serde_json::{json, Value};

use super::red::Snap;
use super::{Tier, RED};
use crate::log;
use crate::tier::{line, lines};

// The `owed` line's field naming the review's bundle (the lane's own, `l7r_lane::lane_log::REVIEW_FIELD`).
const FIELD: &str = l7r_lane::lane_log::REVIEW_FIELD;
// The event of a snapshot run green and held for its review.
pub const HELD: &str = "review-held";
// The event ending a hold its review turned red: its findings' changes ejected, or (`spent`) its one repair filed.
pub const RELEASED: &str = "review-released";
// The `why` of a review's hold and of the spent review's repair.
pub const WHY: &str = "review";

// Whether the clone of `common` asks the review at the correctness tier: `review-tier` `staged-to-develop`. A record that does not
// read is `builder`, the review asked of each builder (and so not here).
pub(super) fn asked_here(common: &Path) -> bool {
    l7r_lane::tiers::review_tier(common).unwrap_or(ReviewTier::Builder)
        == ReviewTier::StagedToDevelop
}

// The changes of `chain` the review reads: no merge that took main, no revert the tier made, no change already ejected.
fn reviewed(tree: &Path, chain: &[String], lane: &[Value]) -> Vec<String> {
    chain
        .iter()
        .filter(|c| super::red::ejectable(tree, c, lane))
        .cloned()
        .collect()
}

// THE OWED LINE (the module's doc) of snapshot `id` (`s`, its chain `chain` read in `tree`): true where the review was asked.
//
// # Errors
//
// The bundle or the line that could not be written.
pub(super) fn owe(
    t: &Tier,
    id: &str,
    s: &str,
    tree: &Path,
    chain: &[String],
) -> Result<bool, String> {
    if !asked_here(t.common) {
        return Ok(false);
    }
    let changes = reviewed(tree, chain, &log::read(t.common));
    if changes.is_empty() {
        return Ok(false);
    }
    let (file, count, _, _) = crate::review::write_bundle(t.common, tree, id, &changes)?;
    let at = file.to_string_lossy().into_owned();
    let said = format!(
        "lane: the correctness tier's snapshot {id} ({}) waits - its tier review is owed (review-tier staged-to-develop, 483 T55), {count} change(s) bundled at {at}: {} - develop moves once the reply is recorded green",
        short(s),
        crate::review::review_dispatch(t.common, &file, id)
    );
    let prompt = crate::review::review_prompt(t.common, &file, id);
    let mut fields =
        json!({"id": id, "batch": id, "snapshot": s, "line": said, FIELD: at, "changes": changes});
    let sent = crate::dispatch::moved(t.common, t.env, id, &prompt, &mut fields);
    line(t.common, "owed", &fields)?;
    crate::dispatch::logged(t.common, id, sent.as_ref(), &at).map(|()| true)
}

// Whether snapshot `id`'s review was owed at its `snapshot` line ([`owe`]): an `owed` line of its id naming a bundle.
pub(super) fn asked_for(common: &Path, id: &str) -> bool {
    lines(common)
        .iter()
        .any(|l| l["event"] == "owed" && l["id"] == id && l[FIELD].is_string())
}

// Whether snapshot `id`'s review is green as it stands.
pub(super) fn green(common: &Path, id: &str) -> bool {
    tier_review::standing(common, id) == State::Green
}

// HELD (the module's doc): snapshot `id` (`s`) ran green, its review not yet green - one `held` line, `develop` left.
//
// # Errors
//
// The line that could not be written.
pub(super) fn hold(common: &Path, id: &str, s: &str) -> Result<(), String> {
    line(common, HELD, &json!({"id": id, "snapshot": s, "why": WHY}))
}

// The tier's standing hold among its lines `own`: the last `held` line with no `moved` or `released` line of its id after it.
pub(super) fn standing(own: &[Value]) -> Option<&Value> {
    let at = own.iter().rposition(|l| l["event"] == HELD)?;
    let held = &own[at];
    let ended = own[at + 1..]
        .iter()
        .any(|l| (l["event"] == "moved" || l["event"] == RELEASED) && l["id"] == held["id"]);
    (!ended).then_some(held)
}

// What the standing hold's step did ([`poll`]).
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Poll {
    // No hold stands: the step goes on.
    None,
    // The review is owed: the step waits.
    Wait,
    // The hold ended - `develop` moved, a change ejected, or its repair filed.
    Ended,
}

// THE STANDING HOLD READ (the module's doc) at a step.
//
// # Errors
//
// A tree that could not be brought, `develop` moved by another writer, a line or entry that could not be written.
pub(super) fn poll(t: &Tier) -> Result<Poll, String> {
    let own = lines(t.common);
    let Some(held) = standing(&own) else {
        return Ok(Poll::None);
    };
    let id = held["id"].as_str().unwrap_or_default();
    let of = |event: &str| {
        own.iter()
            .rev()
            .find(|l| l["event"] == event && l["id"] == id)
            .cloned()
            .unwrap_or(Value::Null)
    };
    let (snapshot, run) = (of("snapshot"), of("run"));
    let s = snapshot["snapshot"].as_str().unwrap_or_default();
    let d = snapshot["develop"].as_str().unwrap_or_default();
    match tier_review::standing(t.common, id) {
        State::Owed => Ok(Poll::Wait),
        State::Green => {
            let tree = (t.tree)(s)?;
            let minutes = run["minutes"].as_f64().unwrap_or_default();
            let reported: Vec<String> = strings(&run["reported"]);
            super::moved_to(t, &tree, (id, s, d), (minutes, &reported), true).map(|_| Poll::Ended)
        }
        State::Red(open) => {
            let reviewed = strings(&of("owed")["changes"]);
            let chain = strings(&snapshot["changes"]);
            let tree = (t.tree)("")?;
            let attempt = run["attempt"].as_str().unwrap_or_default();
            let snap = Snap {
                id,
                s,
                d,
                tree: &tree,
                attempt: Path::new(attempt),
                span: ("", ""),
                red: &[],
                chain: &chain,
            };
            red(t, &snap, &reviewed, &open).map(|()| Poll::Ended)
        }
    }
}

// A JSON list of strings, read.
pub(super) fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(str::to_owned))
        .collect()
}

// RED and SPENT (the module's doc): the `open` findings of the held snapshot `snap` whose review read `reviewed`.
fn red(
    t: &Tier,
    snap: &Snap,
    reviewed: &[String],
    open: &[(String, tier_review::Class)],
) -> Result<(), String> {
    let log = tier_review::read(t.common);
    let mut on: Vec<(String, Vec<String>)> = Vec::new();
    let mut stuck = Vec::new();
    for (fid, class) in open {
        let unit = format!("review {fid} {}", class.word());
        let commit = log
            .iter()
            .find(|x| x["event"] == "finding" && x["batch"] == snap.id && x["id"] == fid.as_str())
            .and_then(|x| x["commit"].as_str())
            .unwrap_or_default();
        let here = reviewed
            .iter()
            .find(|c| !commit.is_empty() && log::names(c, commit));
        match here {
            Some(c) => match on.iter_mut().find(|(x, _)| x == c) {
                Some((_, units)) => units.push(unit),
                None => on.push((c.clone(), vec![unit])),
            },
            None => stuck.push(unit),
        }
    }
    if !stuck.is_empty() {
        return spent(t, snap, &stuck);
    }
    let pool = crate::log::pool(t.common);
    let hand_ins = log::hand_ins(&pool);
    for (c, units) in &on {
        super::red::one(t, snap, &hand_ins, c, units, snap.d)?;
    }
    line(
        t.common,
        RELEASED,
        &json!({"id": snap.id, "snapshot": snap.s, "ejected": on.iter().map(|(c, _)| c).collect::<Vec<_>>()}),
    )
}

// SPENT (the module's doc): the `units` of findings no ejection takes out filed as the held snapshot's ONE repair.
fn spent(t: &Tier, snap: &Snap, units: &[String]) -> Result<(), String> {
    let repair = write::file(
        t.common,
        &l7r_gate_core::record::repo::utc_now(),
        &write::Entry {
            feature: String::new(),
            tasks: Vec::new(),
            kind: l7r_queue::builder_queue::repairs::INTEGRATE.to_owned(),
            ejected: Vec::new(),
            batch: snap.id.to_owned(),
            why: WHY.to_owned(),
            units: units.to_vec(),
            attempt: snap.attempt.to_string_lossy().into_owned(),
        },
    )?;
    let said = format!(
        "lane: the correctness tier's snapshot {} ({}) has tier review findings no ejection takes out ({}) - filed as its ONE repair {repair}: its builder fixes them and hands the fix in on staging; develop stays at {}",
        snap.id,
        short(snap.s),
        units.join(", "),
        short(snap.d)
    );
    crate::dispatch::builder::tier::owe(
        t.common,
        t.env,
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "repair": repair, "line": said}),
    )?;
    line(
        t.common,
        RELEASED,
        &json!({"id": snap.id, "snapshot": snap.s, "spent": true, "repair": repair}),
    )
}

// Whether `sha` is a snapshot whose hold ended spent: run again, it would ask the same review of the same changes.
pub(super) fn spent_on(own: &[Value], sha: &str) -> bool {
    own.iter()
        .any(|l| l["event"] == RELEASED && l["snapshot"] == sha && l["spent"] == true)
}

// `develop`'s tip in `tree`, or `d` where it names none.
pub(super) fn develop_now(tree: &Path, d: &str) -> Result<String, String> {
    Ok(branches::tip(tree, DEVELOP)?.unwrap_or_else(|| d.to_owned()))
}
