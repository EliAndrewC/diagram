//! A DEVELOP AHEAD OF MAIN BY FILINGS ALONE (464 T159): the snapshot's changes are hand-ins ([`super::of_snapshot`]), so a `develop`
//! holding only `make file-staged` commits, take-main merges and session entries formed no batch, and the runner idled out with
//! develop six commits ahead of main (lane runner pid 1993820, stopped idle 01:57:20Z 2026-12-01; main stood still 2 h until the
//! session pushed it by hand). Where the snapshot holds no change for main:
//!
//! 1. `origin/main` fetched (a failure is no stop) and `develop`'s tip D read against it: D holding nothing main lacks, nothing is
//!    done; D not holding main (main moved since `staging` took it), nothing is done either - the correctness tier takes main into
//!    `staging` and moves `develop` onto the merge, and the next step reads that tip.
//! 2. LANDED ALONE (464 T163, [`super::alone`]; held before, 464 T162): an integrate repair's commit in the span
//!    ([`super::review_only`]: it owes the tier review) or an engine path in `git diff origin/main D` (`l7r_gate_tree::delta::is_engine`,
//!    the push's own GATED rule: it owes a gate) - a batch of develop's own commits, its tier review bundled from them and its gate
//!    `make done`, so FR-012 holds and the runner never waits on a hand-in that may not come. A tip whose batch ended red stands
//!    held: THE STEP ANSWERS TRUE, holding the runner's idle clock, and an `owed` line [`HELD`] keyed by D is written again once
//!    [`HOLD_WAIT_S`] has passed since the last - loud, never each poll.
//! 3. HELD FOR THE TIER (468 T194): D no correctness tier's `moved` line names as the tip it ran green and moved `develop` to
//!    ([`ran`]) is not fast-forwarded - since 468 T192 a spec-only `make file-staged` filing goes onto `develop` at once with no tier
//!    run (`l7r_gate_land::land::fast_track`), so its spec files met no check (spec-lint among them). Nothing is written: the tier owes
//!    the run (the filing's merge put `staging` ahead of `develop`, so its next snapshot holds D), and THE STEP ANSWERS TRUE, holding
//!    the runner's idle clock until it has moved `develop` to a tip of its own.
//! 4. Else a FILINGS BATCH: a `batch` line (`mode` `snapshot`, `changes` empty, [`super::FILINGS`] the commits' count), main
//!    fast-forwarded to D (`git push origin D:refs/heads/main`, never forced - the direct route's own push, `crate::snapshot::direct`),
//!    the mirror refreshed as that route refreshes it, a `push` line, the `landed` line (nothing landed: no hand-in, so no tick) and
//!    ONE `owed` line. No gate and no tier review: nothing in it is engine code or a change, and the correctness tier ran its checks
//!    green on D before `develop` moved there (step 3). A push refused or failed ends the batch the same way, its `owed` line [`HELD`]'s, so
//!    the same tip is not pushed again every poll - only once [`HOLD_WAIT_S`] has passed.

use std::path::Path;

use l7r_gate_land::land::branches::short;
use serde_json::{json, Value};

use super::{git, holds, rev_list, review_only, Lane, FILINGS, HOLD_WAIT_S, MODE};
use crate::batch;

/// The `why` of the `owed` line a develop ahead of main with no change for it is held by, keyed by its tip.
pub const HELD: &str = "filings-held";

/// Whether an `owed` line [`HELD`] was written for tip `d` under [`HOLD_WAIT_S`] before `now` (a line with no `at`, written before
/// 464 T162, as at 0: said again once).
fn said(lane: &[Value], d: &str, now: f64) -> bool {
    lane.iter().any(|x| {
        x["event"] == "owed"
            && x["why"] == HELD
            && x["snapshot"] == d
            && now - x["at"].as_f64().unwrap_or(0.0) < HOLD_WAIT_S
    })
}

/// Whether a correctness tier's `moved` line (`crate::snapshot`'s step 4) moved `develop` to `d` after a green run of `d` itself:
/// its `ran` (a bisection's prefix, `red.rs`) or else its `snapshot`, with `to`, where written, the same - a `to` of its own is the
/// snapshot merged with a filing made during the run (`fast_track::promote`, 468 T192), which no check ran.
fn ran(lane: &[Value], d: &str) -> bool {
    lane.iter().any(|x| {
        let ran = if x["prefix"].is_null() {
            &x["snapshot"]
        } else {
            &x["ran"]
        };
        x["tier"] == crate::snapshot::TIER
            && x["event"] == "moved"
            && ran == d
            && x.get("to").is_none_or(|to| to == d)
    })
}

/// The engine paths `d` changes against `origin/main`.
fn engine(dir: &Path, d: &str) -> Vec<String> {
    git(dir, &["diff", "--name-only", "origin/main", d])
        .1
        .lines()
        .filter(|p| l7r_gate_tree::delta::is_engine(p))
        .map(str::to_owned)
        .collect()
}

/// The `owed` line [`HELD`] of tip `d` (the module's doc, step 2), `batch` naming the batch it ended where one did.
pub(super) fn hold(l: &Lane, d: &str, batch: Option<&str>, why: &str) -> Result<(), String> {
    let line = format!(
        "lane: develop {} is ahead of main with no hand-in, and is not fast-forwarded onto it: {why}; the runner stays up and says this again each {} minutes while develop stands here",
        short(d),
        (HOLD_WAIT_S / 60.0).round()
    );
    let mut fields = json!({"why": HELD, "snapshot": d, "line": line, "at": (l.now)()});
    if let Some(id) = batch {
        fields["batch"] = json!(id);
    }
    l.append("owed", &fields)
}

/// THE STEP where `develop`'s snapshot `d` holds no change for main (the module's doc): true where a filings batch ran, or where `d`
/// stands held ahead of main (step 2: the runner's idle clock held, 464 T162).
///
/// # Errors
///
/// A line that could not be written, or the run's own (`outrun`).
pub(in crate::runner::run) fn step(
    l: &Lane,
    d: &str,
    lane: &[Value],
    current: bool,
) -> Result<bool, String> {
    let coordinator = l.coordinator_tree();
    let _ = git(&coordinator, &["fetch", "-q", "origin", "main"]);
    let ahead = rev_list(&coordinator, &[&format!("origin/main..{d}")]);
    if ahead.is_empty() || !holds(&coordinator, d, "origin/main") {
        return Ok(false);
    }
    if said(lane, d, (l.now)()) {
        return Ok(true);
    }
    // ENGINE CODE OR AN INTEGRATE REPAIR WITH NO HAND-IN (464 T163, [`super::alone`]): a batch of its own, reviewed and gated
    let review = review_only(l.common, &coordinator, d);
    let code = engine(&coordinator, d);
    if !review.is_empty() || !code.is_empty() {
        return super::alone::step(l, d, lane, (&review, &code), current);
    }
    // 468 T194: a tip no tier run moved develop to (a spec-only filing put on it at once, 468 T192) waits for the tier, the clock held
    if !ran(lane, d) {
        return Ok(true);
    }
    let id = batch::next_id(lane);
    if super::outrun(l, &id, current)? {
        return Ok(false);
    }
    let n = ahead.len();
    l.append(
        "batch",
        &json!({"batch": id, "mode": MODE, "snapshot": d, "changes": [], FILINGS: n}),
    )?;
    let pushed = crate::snapshot::direct::push(&coordinator, d);
    l.append(
        "push",
        &json!({"batch": id, "set": [], "code": i32::from(pushed.is_err()), "failed": pushed.is_err()}),
    )?;
    let mut landed =
        json!({"batch": id, "landed": [], "ejected": [], "runs": 0, "minutes": 0.0, FILINGS: n});
    if let Err(e) = pushed {
        landed["why"] = json!(e);
        l.append("landed", &landed)?;
        let why = format!("the push of its {n} filing commit(s) was refused or failed: {e}");
        return hold(l, d, Some(&id), &why).map(|()| true);
    }
    let mirror = crate::snapshot::direct::mirror(&coordinator);
    landed["mirror"] = json!(mirror.is_ok());
    if let Err(e) = mirror {
        landed["mirror_why"] = json!(e);
    }
    l.append("landed", &landed)?;
    let owed = format!(
        "lane: batch {id} fast-forwarded main to develop {} - {n} filing commit(s), no hand-in (no gate, no tick)",
        short(d)
    );
    // 468 T129: a fast-forward of filings owes the session nothing
    let info = l7r_shared::lane_wake::INFO;
    l.append("owed", &json!({"batch": id, "line": owed, info: true}))?;
    Ok(true)
}
