//! A DEVELOP AHEAD OF MAIN BY FILINGS ALONE (464 T159): the snapshot's changes are hand-ins ([`super::of_snapshot`]), so a `develop`
//! holding only `make file-staged` commits, take-main merges and session entries formed no batch, and the runner idled out with
//! develop six commits ahead of main (lane runner pid 1993820, stopped idle 01:57:20Z 2026-12-01; main stood still 2 h until the
//! session pushed it by hand). Where the snapshot holds no change for main:
//!
//! 1. `origin/main` fetched (a failure is no stop) and `develop`'s tip D read against it: D holding nothing main lacks, nothing is
//!    done; D not holding main (main moved since `staging` took it), nothing is done either - the correctness tier takes main into
//!    `staging` and moves `develop` onto the merge, and the next step reads that tip.
//! 2. HELD, SAID ONCE AN HOUR A TIP: an integrate repair's commit in the span ([`super::review_only`]: it owes the tier review a
//!    batch of changes asks, and a batch of no change runs none) or an engine path in `git diff origin/main D`
//!    (`l7r_gate_tree::delta::is_engine`, the push's own GATED rule: with no hand-in beside it, no gate would run over it) - an `owed`
//!    line, `why` [`HELD`], keyed by D and stamped `at`, and nothing pushed. It lands with the next hand-in's batch, whose candidate
//!    holds all of D and whose review and gate read it. Until then (464 T162: said once, the runner idled out with develop still
//!    ahead) THE STEP ANSWERS TRUE, holding the runner's idle clock while develop stands held, and the line is written again once
//!    [`HOLD_WAIT_S`] has passed since the last for D - loud, never each poll. A decision: held, not carried to main as filings are -
//!    FR-012 moves main only on a green batch, the review included, and the push's GATED rule asks a gate over engine code; a batch of
//!    no change that runs the review and the gate is a new mechanism, not this fix's.
//! 3. Else a FILINGS BATCH: a `batch` line (`mode` `snapshot`, `changes` empty, [`super::FILINGS`] the commits' count), main
//!    fast-forwarded to D (`git push origin D:refs/heads/main`, never forced - the direct route's own push, `crate::snapshot::direct`),
//!    the mirror refreshed as that route refreshes it, a `push` line, the `landed` line (nothing landed: no hand-in, so no tick) and
//!    ONE `owed` line. No gate and no tier review: nothing in it is engine code or a change, and the correctness tier ran its checks
//!    green on D before `develop` moved there. A push refused or failed ends the batch the same way, its `owed` line [`HELD`]'s, so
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
fn hold(l: &Lane, d: &str, batch: Option<&str>, why: &str) -> Result<(), String> {
    let line = format!(
        "lane: develop {} is ahead of main with no hand-in, and is not fast-forwarded onto it: {why} - it lands with the next hand-in's batch, which reviews and gates it; the runner stays up and says this again each {} minutes while develop stands here",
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
pub(in crate::runner::run) fn step(l: &Lane, d: &str, lane: &[Value]) -> Result<bool, String> {
    let clone = l.clone_dir();
    let _ = git(&clone, &["fetch", "-q", "origin", "main"]);
    let ahead = rev_list(&clone, &[&format!("origin/main..{d}")]);
    if ahead.is_empty() || !holds(&clone, d, "origin/main") {
        return Ok(false);
    }
    if said(lane, d, (l.now)()) {
        return Ok(true);
    }
    let review = review_only(l.common, &clone, d);
    if !review.is_empty() {
        let shas: Vec<String> = review.iter().map(|c| short(c)).collect();
        let why = format!(
            "it holds the integrate repair commit(s) {} that the tier review reads, and a batch of no change asks none",
            shas.join(", ")
        );
        return hold(l, d, None, &why).map(|()| true);
    }
    let code = engine(&clone, d);
    if !code.is_empty() {
        let why = format!(
            "it changes engine code ({}) that no hand-in brings, so no gate would run over it",
            code.join(", ")
        );
        return hold(l, d, None, &why).map(|()| true);
    }
    let id = batch::next_id(lane);
    if super::outrun(l, &id)? {
        return Ok(false);
    }
    let n = ahead.len();
    l.append(
        "batch",
        &json!({"batch": id, "mode": MODE, "snapshot": d, "changes": [], FILINGS: n}),
    )?;
    let pushed = crate::snapshot::direct::push(&clone, d);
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
    let mirror = crate::snapshot::direct::mirror(&clone);
    landed["mirror"] = json!(mirror.is_ok());
    if let Err(e) = mirror {
        landed["mirror_why"] = json!(e);
    }
    l.append("landed", &landed)?;
    let line = format!(
        "lane: batch {id} fast-forwarded main to develop {} - {n} filing commit(s), no hand-in (no gate, no tick)",
        short(d)
    );
    l.append("owed", &json!({"batch": id, "line": line}))?;
    Ok(true)
}
