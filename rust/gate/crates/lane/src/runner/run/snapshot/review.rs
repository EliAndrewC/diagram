//! THE TIER REVIEW ASKED BY THE SNAPSHOT BATCH (feature 464 T09; FR-012 as amended 2026-11-28, late evening: "`main` moves only on a
//! green batch, the review included"): at `review-tier` `develop-to-main` each attempt of a snapshot batch, before anything runs,
//! asks the batch's review as the lane crate's `review` records it (`l7r_gate_reviews::reviews::tier_review::state`):
//!
//! - OWED (no reply recorded): the bundle written (`crate::review::write_bundle`, `l7r-lane/reviews/<batch>.md`) and ONE `owed` line
//!   naming the ONE `spec-fidelity` dispatch and the `make tier-review DO=record` that records its reply, the line carrying `review`
//!   (the bundle's path); the run ends with the batch OPEN, its gate not run. While it is owed a step and a resume pass the batch by
//!   ([`waits`]) and `make lane-wait` reads it as neither dead nor stalled; once a reply is recorded the next step takes it
//!   ([`poll`]). WHY before the gate: `make land` gates and pushes in one run (no no-push mode), so a gate asked while the review is
//!   owed would push a batch the review has not read.
//! - RED (a finding open): the review's units (`review <id> <class>`, `State::units`) are ONE-PASS REDS for T120's ONE fix-up builder
//!   (FR-004), beside the gate's: the candidate gated alone ([`gated`], `make done`, nothing pushed; the `run` line's `gate` `done` and
//!   `review` the units) and its red read as `make land`'s is, the review's units added to its units and one-pass units and placed on
//!   the changes their findings name - then the snapshot run reads the red as any other (`fixup::owed` first). A gate red of another
//!   kind goes by today's rules and the review is asked again at the next attempt.
//! - The fix-up's commit, ARRIVED at the batch's ref (`Fix::commit`), answers every finding open: `tier_review::fixed` records it -
//!   at a snapshot nothing is carried, so its arrival in the candidate is its carry - and the review reads green.
//! - GREEN: the attempt runs as before.
//!
//! A batch whose fix-up was spent with findings still open (none such order arises - the review is asked before the first gate - but
//! the log could be edited by hand) stops the runner with the batch open, its line naming `make tier-review DO=state`.

use std::path::Path;
use std::time::SystemTime;

use l7r_gate_reviews::reviews::tier_review::{self, State};
use l7r_shared::guards::event_log_hooks::{log_path_in, now_stamp};
use l7r_shared::tiers::ReviewTier;
use serde_json::{json, Value};

use super::super::{
    attempt_file, change_of, features, fixup, in_tree, spec_of, stopped, HandIn, Lane, Redden,
};
use super::red::Snap;
use crate::attribute::{self, Verdict};
use crate::log::{self, Batch};

/// The `owed` line's field that names the bundle of a review the batch waits for.
pub const FIELD: &str = "review";

/// What the attempt does after asking the review.
pub(in crate::runner::run) enum Ask {
    /// Owed: its line written, the batch held open.
    Owed,
    /// Green: run the attempt.
    Land,
    /// Red: the candidate gated alone, its red with the review's units for the run's reading.
    Red(Redden),
}

/// Whether the clone `common` asks the review at this tier.
fn asked_here(common: &Path) -> bool {
    tier_review_at(common) == ReviewTier::DevelopToMain
}

/// The review tier of the clone: a record that does not read is `builder`, the review asked as before the amendment (and so not here).
fn tier_review_at(common: &Path) -> ReviewTier {
    l7r_shared::tiers::review_tier(common).unwrap_or(ReviewTier::Builder)
}

/// THE ASK (the module's doc) of attempt `n` of the snapshot `s` over `todo`.
///
/// # Errors
///
/// The bundle or a line that could not be written, a gate that could not start, a log that could not be written.
pub(in crate::runner::run) fn ask(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    fix: &fixup::Fix,
    n: usize,
) -> Result<Ask, String> {
    if !asked_here(l.common) {
        return Ok(Ask::Land);
    }
    let mut state = tier_review::state(&tier_review::read(l.common), s.id);
    if let (State::Red(_), Some(commit)) = (&state, &fix.commit) {
        tier_review::fixed(
            l.common,
            &l7r_gate_core::record::repo::utc_now(),
            s.id,
            commit,
        )?;
        state = tier_review::state(&tier_review::read(l.common), s.id);
    }
    match state {
        State::Green => Ok(Ask::Land),
        State::Owed => owed(l, s).map(|()| Ask::Owed),
        State::Red(_) if fix.spent => stopped(
            l,
            s.id,
            format!("lane: batch {} has tier review findings open ({}) and its one fix-up is spent - the runner stopped, the batch open: make tier-review DO=state BATCH={}", s.id, state.units().join("; "), s.id),
        ),
        red @ State::Red(_) => gated(l, s, todo, &red, n).map(Ask::Red),
    }
}

/// The owed review's bundle and its ONE `owed` line - none where the batch already has one (a resume).
fn owed(l: &Lane, s: &Snap) -> Result<(), String> {
    let lines = log::read(l.common);
    let said = lines
        .iter()
        .any(|x| x["event"] == "owed" && x["batch"] == s.id && x[FIELD].is_string());
    if said {
        return Ok(());
    }
    let (file, count, _) = crate::review::write_bundle(l.common, s.tree, s.id, &[])?;
    let at = file.to_string_lossy().into_owned();
    let line = format!(
        "lane: batch {} (develop's snapshot {}) waits - its tier review is owed (review-tier develop-to-main, FR-012), {count} change(s) bundled at {at}: dispatch ONE `{}` agent (run_in_background), its prompt `MODE 4, batched: read {at} and reply as it says`; save its reply to a file, then make tier-review DO=record BATCH={} REPLY=<the reply's file> - the lane's runner takes the batch at its next poll (make lane-start where none runs)",
        s.id,
        l7r_gate_land::land::branches::short(s.d),
        crate::review::AGENT,
        s.id
    );
    l.append("owed", &json!({"batch": s.id, "line": line, FIELD: at}))
}

/// The index of the last line of `b` that holds it for its review, where no `run` line follows it.
fn holding(b: &Batch) -> Option<usize> {
    let at = b
        .lines
        .iter()
        .rposition(|x| x["event"] == "owed" && x[FIELD].is_string())?;
    (!b.lines[at..].iter().any(|x| x["event"] == "run")).then_some(at)
}

/// Whether the open batch `b` waits for its review's reply: held by its `owed` line and the reply not recorded. A resume passes it
/// by; `make lane-wait` reads it as neither dead nor stalled ([`held`]).
#[must_use]
pub fn waits(common: &Path, b: &Batch) -> bool {
    holding(b).is_some() && tier_review::state(&tier_review::read(common), &b.id) == State::Owed
}

/// Whether the open batch `b` is held for its review by its lines alone (the wake's reading, which asks no reply: a held batch whose
/// reply is recorded is the next step's at once).
#[must_use]
pub fn held(b: &Batch) -> bool {
    holding(b).is_some()
}

/// THE STEP'S ASK of the open batch `b` (the lane's tree's lock the step's): where it was held for its review and the reply is now
/// recorded, its remaining changes run; true where it ran.
///
/// # Errors
///
/// The run's own.
pub(in crate::runner::run) fn poll(l: &Lane, b: &Batch) -> Result<bool, String> {
    if holding(b).is_none() || waits(l.common, b) || b.state == log::BatchState::Fixing {
        return Ok(false);
    }
    let left = super::super::super::remaining(b, &std::collections::BTreeSet::new());
    super::again(l, b, &left).map(|()| true)
}

/// Each open finding of batch `id` with the index among `todo` of the change it names.
fn placements(common: &Path, id: &str, red: &State, todo: &[&HandIn]) -> Vec<(usize, String)> {
    let State::Red(open) = red else {
        return Vec::new();
    };
    let lines = tier_review::read(common);
    let commit_of = |fid: &str| -> Option<String> {
        let line = lines
            .iter()
            .find(|x: &&Value| x["event"] == "finding" && x["batch"] == id && x["id"] == fid)?;
        line["commit"].as_str().map(str::to_owned)
    };
    open.iter()
        .filter_map(|(fid, class)| {
            let commit = commit_of(fid)?;
            let i = todo.iter().position(|h| h.commit == commit)?;
            Some((i, format!("review {fid} {}", class.word())))
        })
        .collect()
}

/// THE CANDIDATE GATED ALONE (`make done`, nothing pushed) while the review is red, attempt `n`: its `run` line, and its red as
/// `make land`'s is read, with the review's units added (the module's doc).
fn gated(l: &Lane, s: &Snap, todo: &[&HandIn], red: &State, n: usize) -> Result<Redden, String> {
    let began = (l.now)();
    let feats = features(todo);
    let spec = spec_of(s.tree, s.id, feats.first().map_or("", String::as_str))?;
    let spec_dir = format!("specs/{spec}");
    let (attempt, file, err) = attempt_file(l, s.id, n)?;
    let env = [
        ("SPECIFY_FEATURE", spec.as_str()),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("L7R_LANE_BATCH", s.id),
    ];
    let t0 = now_stamp(SystemTime::now());
    let code = in_tree(s.tree, &["--no-print-directory", "done"], &env)
        .stdout(file)
        .stderr(err)
        .status()
        .map_or(-1, |x| x.code().unwrap_or(-1));
    let t1 = now_stamp(SystemTime::now());
    let at = attempt.to_string_lossy().into_owned();
    if code == -1 {
        return stopped(
            l,
            s.id,
            format!("lane: batch {}: make done ended with no exit code at attempt {n} (it could not start, or was killed) - the runner stopped, the batch open: {at}", s.id),
        );
    }
    let output = std::fs::read_to_string(&attempt).unwrap_or_default();
    let mixed = feats.len() > 1;
    let (mut units, mut one_pass, mut verdict) = if code == 0 {
        (Vec::new(), Vec::new(), Verdict::Placed(Vec::new()))
    } else {
        let events = log::lines_of(&log_path_in(s.tree, &spec, l.env));
        let reds = attribute::reds(&events, (&t0, &t1), s.tree, &output);
        let changes: Vec<_> = todo.iter().map(|h| change_of(s.tree, h, mixed)).collect();
        let verdict = attribute::attribute(&reds, &changes);
        let one = fixup::one_pass(&reds);
        (reds.into_iter().map(|r| r.unit).collect(), one, verdict)
    };
    let placed = placements(l.common, s.id, red, todo);
    let review: Vec<String> = red.units();
    units.extend(review.iter().cloned());
    one_pass.extend(review.iter().cloned());
    match &mut verdict {
        Verdict::Placed(p) => {
            for (i, unit) in placed {
                match p.iter_mut().find(|(j, _)| *j == i) {
                    Some((_, u)) => u.push(unit),
                    None => p.push((i, vec![unit])),
                }
            }
            p.sort_by_key(|(i, _)| *i);
        }
        Verdict::Candidates(c) => {
            c.extend(placed.into_iter().map(|(i, _)| i));
            c.sort_unstable();
            c.dedup();
        }
        Verdict::Unplaced => {}
    }
    let minutes = (((l.now)() - began) / 6.0).round() / 10.0;
    let set: Vec<String> = todo
        .iter()
        .map(|h| super::super::short(&h.commit))
        .collect();
    l.append(
        "run",
        &json!({"batch": s.id, "n": n, "set": set, "code": code, "minutes": minutes, "attempt": at, "red": units,
                "gate": "done", FIELD: review}),
    )?;
    Ok(Redden {
        n,
        attempt: at,
        units,
        one_pass,
        verdict,
    })
}
