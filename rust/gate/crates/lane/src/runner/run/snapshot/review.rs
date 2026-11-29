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
//!   kind goes by today's rules and the review is asked again at the next attempt. A gate red the record places on NO change still
//!   goes to that fix-up where every red is one pass's (464 T20, batch lane-15: `lane.rs`'s coverage, no change's), and a red no
//!   fix-up takes that would be bisected first ejects each change a finding names ([`first_out`], 464 T32) - a bisection gates
//!   prefixes and reads no review unit, so it pushed one with the findings open; a later attempt's findings on an ejected change
//!   hold nothing ([`unejected`]).
//! - The fix-up's commit, ARRIVED at the batch's ref (`Fix::commit`), answers NOTHING YET (464 T28, the tier review's 5bd10f8d1c):
//!   its CHECK is owed - the bundle written (`crate::review::write_check`: the open findings, then the fix-up's own Decisions list
//!   and diff) and ONE `owed` line carrying `review` and `fixup` (the commit), naming the ONE dispatch and the `make tier-review
//!   DO=fixed ... REPLY=` that records it; the batch held as an owed review is ([`waits`], [`poll`]). The reply recorded, a finding it
//!   ANSWERED is fixed; one it left OPEN, or filed on the fix-up's own commit, stays red.
//! - RED WITH THE FIX-UP SPENT ([`spent`]): an open finding is the red the fix-up's gate repeats (FR-004) - a finding on a change of
//!   the set is gated as above and placed on that change, which the run then EJECTS (`fixup::owed` asks no second fix-up); a finding
//!   on a change already ejected, or on one a cut left out of the candidate, holds nothing; one on a commit the candidate holds that
//!   no ejection takes out (the fix-up's own, a review-only change) stops the runner with the batch open, its line naming
//!   `make tier-review DO=state`.
//! - A FIX-UP A CUT DROPS ([`dropped`], 464 T28, the review's 8fce3dbb2f): its commit voided (`tier_review::void`), so its `fixed` line
//!   answers nothing and the next ask reads the findings red, the fix-up spent.
//! - GREEN: the attempt runs as before.

use std::path::Path;
use std::time::SystemTime;

use l7r_gate_reviews::reviews::tier_review::{self, State};
use l7r_shared::guards::event_log_hooks::{log_path_in, now_stamp};
use l7r_shared::tiers::ReviewTier;
use serde_json::{json, Value};

use super::super::{
    attempt_file, change_of, fixup, in_tree, read_refusal, stopped, Attempt, HandIn, LandArgs,
    Lane, Redden,
};
use super::red::Snap;
use crate::attribute::{self, Verdict};
use crate::log::{self, Batch};
use l7r_gate_land::land::FIRST_PASS;

/// The `owed` line's field that names the bundle of a review the batch waits for: the one [`log::BatchState::Reviewing`] reads.
pub const FIELD: &str = l7r_shared::lane_log::REVIEW_FIELD;
/// The `owed` line's field that names the fix-up whose check the batch waits for (464 T28).
pub const FIXUP: &str = "fixup";

/// What the attempt does after asking the review.
pub(in crate::runner::run) enum Ask {
    /// Owed: its line written, the batch held open.
    Owed,
    /// Green: run the attempt.
    Land,
    /// Red: the candidate gated alone, its red with the review's units for the run's reading - or its first pass's refusal, read
    /// as `make land`'s is (464 T67).
    Red(Attempt),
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
    let log = tier_review::read(l.common);
    let state = tier_review::state(&log, s.id);
    if let (State::Red(_), Some(commit)) = (&state, &fix.commit) {
        if !tier_review::checked(&log, s.id, commit) {
            return check_owed(l, s, commit).map(|()| Ask::Owed);
        }
    }
    match state {
        State::Green => Ok(Ask::Land),
        State::Owed => owed(l, s).map(|()| Ask::Owed),
        State::Red(open) if fix.spent => spent(l, s, todo, &open, n),
        State::Red(open) => {
            let standing = unejected(l.common, s.id, open);
            if standing.is_empty() {
                return Ok(Ask::Land);
            }
            gated(l, s, todo, &State::Red(standing), n).map(Ask::Red)
        }
    }
}

/// The `open` findings of batch `id` but those on a change the batch ejected (464 T32: an ejection taken before a bisection, which a
/// later attempt's fix-up is not asked to answer - as [`spent`] holds them).
fn unejected(
    common: &Path,
    id: &str,
    open: Vec<(String, tier_review::Class)>,
) -> Vec<(String, tier_review::Class)> {
    let log = tier_review::read(common);
    let lane = log::read(common);
    open.into_iter()
        .filter(|(fid, _)| {
            commit_of(&log, id, fid).is_none_or(|c| !l7r_shared::lane_log::ejected(&c, &lane))
        })
        .collect()
}

/// THE REVIEW'S CHANGES EJECTED BEFORE A BISECTION (464 T20, T32): a red whose review units the gate's red leaves unplaced or on
/// several changes, and that no fix-up took, is not bisected while a finding names a change of the set - a bisection gates prefixes
/// and reads no review unit, so it pushed one with the finding open (batch lane-15, 2026-11-29) - but each such change ejected first,
/// its review units its own, and the rest run again. None such: the bisection goes on as before.
pub(in crate::runner::run) fn first_out(r: &Redden) -> Vec<(usize, Vec<String>)> {
    let mut on: Vec<(usize, Vec<String>)> = Vec::new();
    for (i, unit) in &r.review {
        let Some(i) = *i else { continue };
        match on.iter_mut().find(|(j, _)| *j == i) {
            Some((_, its)) => its.push(unit.clone()),
            None => on.push((i, vec![unit.clone()])),
        }
    }
    on.sort_by_key(|(i, _)| *i);
    on
}

/// THE FIX-UP CHECK OWED (the module's doc) for the fix-up's `commit`: its bundle and ONE `owed` line - none where one names it already.
pub(in crate::runner::run) fn check_owed(l: &Lane, s: &Snap, commit: &str) -> Result<(), String> {
    let said = log::read(l.common).iter().any(|x| {
        x["event"] == "owed" && x["batch"] == s.id && x[FIELD].is_string() && x[FIXUP] == commit
    });
    if said {
        return Ok(());
    }
    let file = crate::review::write_check(l.common, s.tree, s.id, commit)?;
    let line = format!(
        "lane: batch {} (develop's snapshot {}) waits - its fix-up {} is owed its check before it answers any tier review finding (464 T28, FR-004): {} - the lane's runner takes the batch at its next poll (make lane-start where none runs)",
        s.id,
        l7r_gate_land::land::branches::short(s.d),
        l7r_gate_land::land::branches::short(commit),
        crate::review::check_dispatch(&file, s.id, commit)
    );
    let at = file.to_string_lossy().into_owned();
    l.append(
        "owed",
        &json!({"batch": s.id, "line": line, FIELD: at, FIXUP: commit}),
    )
}

/// RED WITH THE FIX-UP SPENT (the module's doc): the `open` findings on a change of `todo` gated and placed, to be ejected; none
/// such, the attempt lands; one the candidate holds that no ejection takes out, the runner stopped.
fn spent(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    open: &[(String, tier_review::Class)],
    n: usize,
) -> Result<Ask, String> {
    let log = tier_review::read(l.common);
    let lane = log::read(l.common);
    let (mut live, mut stuck) = (Vec::new(), Vec::new());
    for (id, class) in open {
        let commit = commit_of(&log, s.id, id).unwrap_or_default();
        let one = std::collections::BTreeSet::from([commit.clone()]);
        if todo.iter().any(|h| h.commit == commit) {
            live.push((id.clone(), *class));
        } else if !l7r_shared::lane_log::less_ejected(one, &lane).is_empty()
            && super::super::git(s.tree, &["merge-base", "--is-ancestor", &commit, "HEAD"]).0
                == Some(0)
        {
            stuck.push(format!("review {id} {}", class.word()));
        }
    }
    if !stuck.is_empty() {
        return stopped(
            l,
            s.id,
            format!("lane: batch {} has tier review findings open ({}) on a commit its candidate holds that no ejection takes out (the fix-up's own, or a review-only change), and its one fix-up is spent - the runner stopped, the batch open: make tier-review DO=state BATCH={}", s.id, stuck.join("; "), s.id),
        );
    }
    if live.is_empty() {
        return Ok(Ask::Land);
    }
    gated(l, s, todo, &State::Red(live), n).map(Ask::Red)
}

/// The commit batch `id`'s finding `fid` is on.
fn commit_of(log: &[Value], id: &str, fid: &str) -> Option<String> {
    let line = log
        .iter()
        .find(|x| x["event"] == "finding" && x["batch"] == id && x["id"] == fid)?;
    line["commit"].as_str().map(str::to_owned)
}

/// THE DROPPED FIX-UP VOIDED (the module's doc): where a cut's candidate could not take batch `id`'s fix-up `commit` again, its
/// `fixed` line answers nothing.
///
/// # Errors
///
/// The findings log that cannot be written.
pub(in crate::runner::run) fn dropped(
    l: &Lane,
    id: &str,
    commit: Option<&str>,
) -> Result<(), String> {
    match commit {
        Some(c) if asked_here(l.common) => {
            tier_review::void(l.common, &l7r_gate_core::record::repo::utc_now(), id, c)
        }
        _ => Ok(()),
    }
}

/// The owed review's bundle and its ONE `owed` line - none where the batch already has one (a resume).
pub(in crate::runner::run) fn owed(l: &Lane, s: &Snap) -> Result<(), String> {
    let lines = log::read(l.common);
    let said = lines
        .iter()
        .any(|x| x["event"] == "owed" && x["batch"] == s.id && x[FIELD].is_string());
    if said {
        return Ok(());
    }
    let (file, count, _, _) = crate::review::write_bundle(l.common, s.tree, s.id, &[])?;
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

/// Whether the open batch `b` waits for its review's reply: held by its `owed` line (its state `awaiting its tier review`, the lane
/// log's one mapping, 464 T19) and the reply not recorded - where that line names a fix-up ([`FIXUP`], 464 T28), its check's reply. A resume passes it by; `make lane-wait` reads the state alone as neither
/// dead nor stalled (`crate::wake`, which asks no reply: a held batch whose reply is recorded is the next step's at once).
#[must_use]
pub fn waits(common: &Path, b: &Batch) -> bool {
    if b.state != log::BatchState::Reviewing {
        return false;
    }
    let log = tier_review::read(common);
    let last = b
        .lines
        .iter()
        .rev()
        .find(|x| x["event"] == "owed" && x[FIELD].is_string());
    match last.and_then(|x| x[FIXUP].as_str()) {
        Some(commit) => !tier_review::checked(&log, &b.id, commit),
        None => tier_review::state(&log, &b.id) == State::Owed,
    }
}

/// THE STEP'S ASK of the open batch `b` (the lane's tree's lock the step's): where it was held for its review and the reply is now
/// recorded, its remaining changes run; true where it ran.
///
/// # Errors
///
/// The run's own.
pub(in crate::runner::run) fn poll(l: &Lane, b: &Batch) -> Result<bool, String> {
    if b.state != log::BatchState::Reviewing || waits(l.common, b) {
        return Ok(false);
    }
    let left = super::super::super::remaining(b, &std::collections::BTreeSet::new());
    super::again(l, b, &left).map(|()| true)
}

/// Each open finding of batch `id` as its unit, with the index among `todo` of the change it names where `todo` holds it.
pub(in crate::runner::run) fn placements(
    common: &Path,
    id: &str,
    red: &State,
    todo: &[&HandIn],
) -> Vec<(Option<usize>, String)> {
    let State::Red(open) = red else {
        return Vec::new();
    };
    let lines = tier_review::read(common);
    open.iter()
        .map(|(fid, class)| {
            let commit = commit_of(&lines, id, fid);
            let i = commit.and_then(|c| todo.iter().position(|h| h.commit == c));
            (i, format!("review {fid} {}", class.word()))
        })
        .collect()
}

/// THE CANDIDATE GATED ALONE (`make done`, nothing pushed) while the review is red, attempt `n`: its `run` line, and its red as
/// `make land`'s is read, with the review's units added (the module's doc). THE LANDING'S FIRST PASS RUNS BESIDE IT (464 T67:
/// `make land` with [`FIRST_PASS`], ahead of the gate in the same attempt file): a refusal is read as `make land`'s is
/// (`read_refusal`) - a row naming no change stops the runner, a hold waits, a named row routes its change - at the attempt the
/// fix-up is owed from, not the one after it. WHY: batch lane-24 met an open arbiter fix, two `Built here` hosts and an audit entry
/// only at attempts 2 and 3, its one fix-up spent (2026-11-29). Both always run, so one attempt reports every red.
fn gated(l: &Lane, s: &Snap, todo: &[&HandIn], red: &State, n: usize) -> Result<Attempt, String> {
    let began = (l.now)();
    let args = LandArgs::of(s.tree, s.id, todo)?;
    let (spec, mixed) = (args.spec.as_str(), args.mixed);
    let spec_dir = format!("specs/{spec}");
    let (attempt, file, err) = attempt_file(l, s.id, n)?;
    let env = [
        ("SPECIFY_FEATURE", spec),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("L7R_LANE_BATCH", s.id),
    ];
    let clone = |f: &std::fs::File| {
        f.try_clone()
            .map_err(|e| format!("lane: {}: {e}", attempt.display()))
    };
    let (file2, err2) = (clone(&file)?, clone(&err)?);
    let t0 = now_stamp(SystemTime::now());
    let first = args
        .command(s.tree, s.id, &[(FIRST_PASS, "1")])
        .stdout(file)
        .stderr(err)
        .status()
        .map_or(-1, |x| x.code().unwrap_or(-1));
    let done = in_tree(s.tree, &["--no-print-directory", "done"], &env)
        .stdout(file2)
        .stderr(err2)
        .status()
        .map_or(-1, |x| x.code().unwrap_or(-1));
    let t1 = now_stamp(SystemTime::now());
    let at = attempt.to_string_lossy().into_owned();
    if first == -1 || done == -1 {
        let what = if first == -1 {
            "make land's first pass"
        } else {
            "make done"
        };
        return stopped(
            l,
            s.id,
            format!("lane: batch {}: {what} ended with no exit code at attempt {n} (it could not start, or was killed) - the runner stopped, the batch open: {at}", s.id),
        );
    }
    let code = if done == 0 { first } else { done };
    let output = std::fs::read_to_string(&attempt).unwrap_or_default();
    let (mut units, mut one_pass, mut verdict, own, stray, refused) = if code == 0 {
        (
            Vec::new(),
            Vec::new(),
            Verdict::Placed(Vec::new()),
            Vec::new(),
            Verdict::Placed(Vec::new()),
            attribute::Refusal::None,
        )
    } else {
        let events = log::lines_of(&log_path_in(s.tree, spec, l.env));
        let reds = attribute::reds(&events, (&t0, &t1), s.tree, &output);
        let changes: Vec<_> = todo.iter().map(|h| change_of(s.tree, h, mixed)).collect();
        let verdict = attribute::attribute(&reds, &changes);
        let refused = attribute::refusal(&reds, &changes);
        let one = fixup::one_pass(&reds);
        let own = fixup::own(l, s.id, s.tree, &reds, &changes);
        let stray = fixup::stray(&reds, &changes);
        (
            reds.into_iter().map(|r| r.unit).collect(),
            one,
            verdict,
            own,
            stray,
            refused,
        )
    };
    let rides = placements(l.common, s.id, red, todo);
    let placed = rides.iter().filter_map(|(i, u)| i.map(|i| (i, u.clone())));
    let review: Vec<String> = red.units();
    units.extend(review.iter().cloned());
    one_pass.extend(review.iter().cloned());
    match &mut verdict {
        Verdict::Placed(on) => {
            for (i, unit) in placed {
                match on.iter_mut().find(|(j, _)| *j == i) {
                    Some((_, its)) => its.push(unit),
                    None => on.push((i, vec![unit])),
                }
            }
            on.sort_by_key(|(i, _)| *i);
        }
        Verdict::Candidates(c) => {
            c.extend(placed.map(|(i, _)| i));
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
                "gate": "done", "first_pass": first, FIELD: review}),
    )?;
    let red = Redden {
        n,
        attempt: at,
        units,
        one_pass,
        verdict,
        review: rides,
        own,
        stray,
    };
    if matches!(refused, attribute::Refusal::None) {
        return Ok(Attempt::Red(red));
    }
    read_refusal(l, s.id, n, &output, refused, red)
}
