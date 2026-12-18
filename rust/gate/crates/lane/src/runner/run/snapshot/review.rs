// THE TIER REVIEW ASKED BY THE SNAPSHOT BATCH (feature 464 T09; FR-012 as amended 2026-11-28, late evening: "`main` moves only on a
// green batch, the review included"): at `review-tier` `develop-to-main` each attempt of a snapshot batch, before anything runs,
// asks the batch's review as the lane crate's `review` records it (`l7r_gate_reviews::reviews::tier_review::state`):
//
// - OWED (no reply recorded): the bundle written (`crate::review::write_bundle`, `l7r-lane/reviews/<batch>.md`) and ONE `owed` line
//   naming the ONE `tier-cycle` dispatch (464 T84: it runs `spec-fidelity` on the bundle and the `make tier-review DO=record` that
//   records its reply, and writes the ledger row), the line carrying `review`
//   (the bundle's path); the run ends with the batch OPEN - THE GATE RUN BESIDE IT (464 T66, [`beside_if`]): `make done` over the
//   candidate after the `owed` line, pushing nothing, its result kept on a `beside` line and read once the reply is recorded
//   ([`standing`], [`gated`], [`land_or_beside`]), so one fix-up is asked with both sets of reds. While it is owed a step and a resume pass the batch by
//   ([`waits`]) and `make lane-wait` reads it as neither dead nor stalled; once a reply is recorded the next step takes it
//   ([`poll`]). WHY before the gate: `make land` gates and pushes in one run (no no-push mode), so a gate asked while the review is
//   owed would push a batch the review has not read.
// - RED (a finding open): the review's units (`review <id> <class>`, `State::units`) are ONE-PASS REDS for T120's ONE fix-up builder
//   (FR-004), beside the gate's: the candidate gated alone ([`gated`], `make done`, nothing pushed; the `run` line's `gate` `done` and
//   `review` the units) and its red read as `make land`'s is, the review's units added to its units and one-pass units and placed on
//   the changes their findings name - then the snapshot run reads the red as any other (`fixup::owed` first). A gate red of another
//   kind goes by today's rules and the review is asked again at the next attempt. A gate red the record places on NO change still
//   goes to that fix-up where every red is one pass's (464 T20, batch lane-15: `lane.rs`'s coverage, no change's), and a red no
//   fix-up takes that would be bisected first ejects each change a finding names ([`first_out`], 464 T32) - a bisection gates
//   prefixes and reads no review unit, so it pushed one with the findings open; a later attempt's findings on an ejected change
//   hold nothing ([`unejected`]).
// - The fix-up's commit, ARRIVED at the batch's ref (`Fix::commit`), answers NOTHING YET (464 T28, the tier review's 5bd10f8d1c):
//   its CHECK is owed - the bundle written (`crate::review::write_check`: the open findings, then the fix-up's own Decisions list
//   and diff) and ONE `owed` line carrying `review` and `fixup` (the commit), naming the ONE dispatch and the `make tier-review
//   DO=fixed ... REPLY=` that records it, both run by that `tier-cycle` agent; the batch held as an owed review is ([`waits`],
//   [`poll`]), the second gate run beside the
//   check as the first beside the review (464 T66). The reply recorded, a finding it
//   ANSWERED is fixed; one it left OPEN, or filed on the fix-up's own commit, stays red.
// - RED WITH THE FIX-UP SPENT ([`spent`]): an open finding is the red the fix-up's gate repeats (FR-004) - a finding on a change of
//   the set is gated as above and placed on that change, which the run then EJECTS (`fixup::owed` asks no second fix-up); a finding
//   on a change already ejected, or on one a cut left out of the candidate, holds nothing; one on a commit the candidate holds that
//   no ejection takes out (the fix-up's own, a review-only change) ENDS THE BATCH, nothing landed and nothing ejected, and is
//   filed as its one repair, the next snapshot held until that repair is on `develop` (468 T157, `super::spent`: until then it
//   stopped the runner with the batch open, and the round arbiter ended it by hand - `ask:lane-22-f34`,
//   `ask:468-lane-169-stopped`), the gate beside the check dropped (a `beside` line `dropped`, 464 T66); where a finding ejects a
//   change, that gate is the red the fix-up's gate repeats.
// - A FIX-UP A CUT DROPS ([`dropped`], 464 T28, the review's 8fce3dbb2f): its commit voided (`tier_review::void`), so its `fixed` line
//   answers nothing and the next ask reads the findings it answered red, the fix-up spent; those filed on it are moot (464 T72).
// - GREEN: the attempt runs as before.

use std::path::Path;
use std::time::SystemTime;

use l7r_gate_reviews::reviews::tier_review::{self, State};
use l7r_shared::guards::event_log_hooks::now_stamp;
use l7r_shared::layout::log_path_in;
use l7r_shared::tiers::ReviewTier;
use serde_json::{json, Value};

use super::super::{
    attempt_file, attempt_named, change_of, fixup, in_tree, read_refusal, stopped, stream, Attempt,
    HandIn, LandArgs, Lane, Redden,
};
use super::red::Snap;
use crate::attribute::{self, Verdict};
use crate::log::{self, Batch};
use l7r_gate_land::land::FIRST_PASS;

// The `owed` line's field that names the bundle of a review the batch waits for: the one [`log::BatchState::Reviewing`] reads.
pub const FIELD: &str = l7r_shared::lane_log::REVIEW_FIELD;
// The `owed` line's field that names the fix-up whose check the batch waits for (464 T28).
pub const FIXUP: &str = "fixup";

// What the attempt does after asking the review.
pub(in crate::runner::run) enum Ask {
    // Owed: its line written, the batch held open.
    Owed,
    // Green: run the attempt - with the `n` of the green gate beside the review it stands on (`make land` on its stamp, the push
    // checks alone), its `run` line's `took` (468 T215).
    Land(Option<u64>),
    // Red: the candidate gated alone, its red with the review's units for the run's reading - or its first pass's refusal, read
    // as `make land`'s is (464 T67).
    Red(Box<Attempt>),
    // Spent (468 T157, [`spent`]): stopping findings open on a commit no ejection takes out, the fix-up spent - the batch ends,
    // nothing landed and nothing ejected, and these findings are filed as its one repair (`super::spent`).
    Spent(Vec<(String, tier_review::Class)>),
}

// Whether the clone `common` asks the review at this tier.
pub(in crate::runner::run) fn asked_here(common: &Path) -> bool {
    tier_review_at(common) == ReviewTier::DevelopToMain
}

// The review tier of the clone: a record that does not read is `builder`, the review asked as before the amendment (and so not here).
fn tier_review_at(common: &Path) -> ReviewTier {
    l7r_shared::tiers::review_tier(common).unwrap_or(ReviewTier::Builder)
}

// THE ASK (the module's doc) of attempt `n` of the snapshot `s` over `todo`.
//
// # Errors
//
// The bundle or a line that could not be written, a gate that could not start, a log that could not be written.
pub(in crate::runner::run) fn ask(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    fix: &fixup::Fix,
    n: usize,
) -> Result<Ask, String> {
    if !asked_here(l.common) {
        return Ok(Ask::Land(None));
    }
    let log = tier_review::read(l.common);
    let state = tier_review::state(&log, s.id);
    if let (State::Red(_), Some(commit)) = (&state, &fix.commit) {
        if !tier_review::checked(&log, s.id, commit) {
            let fresh = !said(l.common, s.id, Some(commit));
            check_owed(l, s, commit)?;
            return beside_if(fresh, l, s, todo, (n, Some(commit))).map(|()| Ask::Owed);
        }
    }
    match state {
        State::Green => land_or_beside(l, s, todo, n),
        State::Owed => {
            let fresh = !said(l.common, s.id, None);
            owed(l, s)?;
            beside_if(fresh, l, s, todo, (n, None)).map(|()| Ask::Owed)
        }
        State::Red(open) if fix.spent => spent(l, s, todo, &open, n),
        State::Red(open) => {
            let standing = unejected(l.common, s.id, open);
            if standing.is_empty() {
                return land_or_beside(l, s, todo, n);
            }
            gated(l, s, todo, &State::Red(standing), n).map(|a| Ask::Red(Box::new(a)))
        }
    }
}

// The `beside` line's event: the gate run while a review or a fix-up check is owed (464 T66).
pub const BESIDE: &str = "beside";
// The `run` line's field naming the attempt `n` of the gate beside the review that run took in place of a gate of its own (468
// T215): its red read off it ([`gated`]), or `make land` on its green stamp, the push checks alone ([`land_or_beside`]).
pub const TOOK: &str = "took";

// Whether batch `id` already has its `owed` line for the review (`fixup` none) or for the fix-up `fixup`'s check.
fn said(common: &Path, id: &str, fixup: Option<&str>) -> bool {
    log::read(common).iter().any(|x| {
        x["event"] == "owed"
            && x["batch"] == id
            && x[FIELD].is_string()
            && fixup.is_none_or(|c| x[FIXUP] == c)
    })
}

// THE GATE BESIDE THE OWED REVIEW OR CHECK (464 T66; FR-012's "The order of a batch's steps"): where its `owed` line was `fresh`ly
// written, `make done` over the candidate as it stands, attempt `n` - pushing nothing, reading nothing - its exit, span and output
// kept on ONE `beside` line (`head` the tree it gated) for the reply's step to read ([`standing`]). WHY: the review took 5 to 18
// minutes and the gate after it 1.3 to 17.1 (batches lane-17 to lane-24, the lane log's step times, observed 2026-11-29, T66);
// run while the reviewer reads, the gate is off the batch's critical path. `make land` gates and pushes in one run, so the gate
// beside is `make done` alone, and the landing's first pass, which reads state outside the tree, is still asked fresh by [`gated`].
//
// ITS FILE `<batch>.beside-<n>.log`, beside a fix-up's check `<batch>.beside-<n>.fixup-<commit's first 10>.log` (`fixup` that
// commit; 468 T224, found by 468 T205): a gate beside the review red while it ran owes the fix-up then (468 T25), so the batch's next
// attempt keeps its `n` and the gate beside the check is attempt `n` again - under one name it wrote over the red gate's log, which
// that fix-up's `fixup` line names (lane-169 to lane-216, 2026-12-05: the re-run on the fix-up's commit alone was kept).
pub(in crate::runner::run) fn beside_if(
    fresh: bool,
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    (n, fixup): (usize, Option<&str>),
) -> Result<(), String> {
    if !fresh {
        return Ok(());
    }
    let began = (l.now)();
    let args = LandArgs::of(s.tree, s.id, todo)?;
    let spec = args.spec.as_str();
    let spec_dir = format!("specs/{spec}");
    let (attempt, file, err) = attempt_named(l, &beside_name(s.id, n, fixup))?;
    // its attempt and, after the fix-up, what it keeps (468 T203, `fixup::across::told`)
    let told = told(l, s, todo, n);
    let mut env = vec![
        ("SPECIFY_FEATURE", spec),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("L7R_LANE_BATCH", s.id),
    ];
    env.extend(told.iter().map(|(k, v)| (*k, v.as_str())));
    let t0 = now_stamp(SystemTime::now());
    // read as it runs (468 T25, `stream`): a red one pass fixes owes the batch's fix-up before this gate ends
    let watch = stream::Watch {
        id: s.id,
        tree: s.tree,
        todo,
        n,
        halving: false,
        attempt: &attempt,
        t0: &t0,
        spec,
        mixed: args.mixed,
        also: &[],
        beside: true,
    };
    let done = in_tree(s.tree, &["--no-print-directory", "done"], &env)
        .stdout(file)
        .stderr(err)
        .spawn()
        .and_then(|child| stream::wait(l, &watch, child))
        .map_or(-1, |x| x.code().unwrap_or(-1));
    let t1 = now_stamp(SystemTime::now());
    let minutes = (((l.now)() - began) / 6.0).round() / 10.0;
    // a gate beside the tree's lock or the disk floor refused (464 T88, `gate_lock`; 477 T755, `disk_floor`) is read neither green
    // nor red: the attempt's landing gates afresh
    let output = std::fs::read_to_string(&attempt).unwrap_or_default();
    let refused = done != 0
        && (super::super::gate_lock::refusal(&output).is_some()
            || super::super::disk_floor::refusal(&output).is_some());
    // MAIN TOOK EVERY CHANGE while it ran (468 T166, `stream::overtaken`, which stopped it): read neither green nor red, and the
    // batch ended as superseded at once, as a batch awaiting its fix-up is (`fixup/stuck.rs`) - its review owed no more
    let over = stream::overtaken(l, todo, None);
    let mut line = json!({"batch": s.id, "n": n, "head": head(s.tree), "done": done, "t0": t0, "t1": t1, "minutes": minutes,
                "attempt": attempt.to_string_lossy()});
    if refused || over {
        line["dropped"] = json!(true);
    }
    if over {
        line["superseded"] = json!(true);
    }
    l.append(BESIDE, &line)?;
    let batch = over
        .then(|| {
            log::batches(&log::read(l.common))
                .into_iter()
                .rev()
                .find(|x| x.id == s.id)
        })
        .flatten();
    batch.map_or(Ok(()), |b| {
        fixup::stuck::superseded_after(l, &b, Some(minutes)).map(|_| ())
    })
}

// The file name of the gate beside batch `id`'s review, attempt `n`, or beside its fix-up `fixup`'s check ([`beside_if`]).
fn beside_name(id: &str, n: usize, fixup: Option<&str>) -> String {
    fixup.map_or_else(
        || format!("{id}.{BESIDE}-{n}.log"),
        |c| format!("{id}.{BESIDE}-{n}.{FIXUP}-{}.log", &c[..c.len().min(10)]),
    )
}

// The candidate's commit in `tree`.
fn head(tree: &Path) -> String {
    super::super::git(tree, &["rev-parse", "HEAD"])
        .1
        .trim()
        .to_owned()
}

// The gate beside the review that attempt `n` of `s` may read: the batch's last `beside` line, where it is of attempt `n` (no `run`
// line has read it), over the tree the attempt gates (its `head` the candidate's now - a gate over a tree since moved is never
// read: SC-008's "exactly what lands") and not dropped.
fn standing(l: &Lane, s: &Snap, n: usize) -> Option<Value> {
    let lines = log::read(l.common);
    let last = lines
        .iter()
        .rev()
        .find(|x| x["event"] == BESIDE && x["batch"] == s.id)?;
    (last["n"] == n && last["dropped"] != true && last["head"] == head(s.tree).as_str())
        .then(|| last.clone())
}

// A green review's (or check's) attempt: where the gate beside it was red, that red read as `make land`'s ([`gated`], no landing
// run, which would gate the same tree again); else the landing, which gates and pushes.
fn land_or_beside(l: &Lane, s: &Snap, todo: &[&HandIn], n: usize) -> Result<Ask, String> {
    match standing(l, s, n) {
        Some(b) if b["done"] != 0 => {
            gated(l, s, todo, &State::Green, n).map(|a| Ask::Red(Box::new(a)))
        }
        b => Ok(Ask::Land(b.and_then(|b| b["n"].as_u64()))),
    }
}

// The `open` findings of batch `id` but those on a change the batch ejected (464 T32: an ejection taken before a bisection, which a
// later attempt's fix-up is not asked to answer - as [`spent`] holds them).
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

// THE REVIEW'S CHANGES EJECTED BEFORE A BISECTION (464 T20, T32): a red whose review units the gate's red leaves unplaced or on
// several changes, and that no fix-up took, is not bisected while a finding names a change of the set - a bisection gates prefixes
// and reads no review unit, so it pushed one with the finding open (batch lane-15, 2026-11-29) - but each such change ejected first,
// its review units its own, and the rest run again. None such: the bisection goes on as before.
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

// THE FIX-UP CHECK OWED (the module's doc) for the fix-up's `commit`: its bundle and ONE `owed` line - none where one names it already.
pub(in crate::runner::run) fn check_owed(l: &Lane, s: &Snap, commit: &str) -> Result<(), String> {
    if said(l.common, s.id, Some(commit)) {
        return Ok(());
    }
    let file = crate::review::write_check(l.common, s.tree, s.id, commit)?;
    let line = format!(
        "lane: batch {} (develop's snapshot {}) waits - its fix-up {} is owed its check before it answers any tier review finding (464 T28, FR-004): {} - the lane's runner takes the batch at its next poll (make lane-start where none runs)",
        s.id,
        l7r_gate_land::land::branches::short(s.d),
        l7r_gate_land::land::branches::short(commit),
        crate::review::check_dispatch(l.common, &file, s.id, commit)
    );
    let at = file.to_string_lossy().into_owned();
    let prompt = crate::review::check_prompt(l.common, &file, s.id, commit);
    let fields = json!({"batch": s.id, "line": line, FIELD: at, FIXUP: commit});
    moved(l, s.id, &prompt, fields, &at)
}

// THE OWED LINE, MOVED WHERE THE RUNNER DISPATCHES (468 T78, `crate::dispatch`): the agent started on `prompt` where the clone's
// `lane-dispatch` knob is `runner`, its line `fields` written moved and the dispatch logged as a move; else the line as it stood,
// the session's wake.
fn moved(l: &Lane, id: &str, prompt: &str, mut fields: Value, at: &str) -> Result<(), String> {
    let sent = crate::dispatch::moved(l.common, l.env, id, prompt, &mut fields);
    l.append("owed", &fields)?;
    crate::dispatch::logged(l.common, id, sent.as_ref(), at)
}

// RED WITH THE FIX-UP SPENT (the module's doc): the `open` findings on a change of `todo` gated and placed, to be ejected; none
// such, the attempt lands; one the candidate holds that no ejection takes out, [`Ask::Spent`] (468 T157: it stopped the runner).
fn spent(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    open: &[(String, tier_review::Class)],
    n: usize,
) -> Result<Ask, String> {
    let log = tier_review::read(l.common);
    let lane = log::read(l.common);
    let (mut live, mut stuck): (Vec<(String, tier_review::Class)>, _) = (Vec::new(), Vec::new());
    for (id, class) in open {
        let commit = commit_of(&log, s.id, id).unwrap_or_default();
        let one = std::collections::BTreeSet::from([commit.clone()]);
        if todo.iter().any(|h| h.commit == commit) {
            live.push((id.clone(), *class));
        } else if !l7r_shared::lane_log::less_ejected(one, &lane).is_empty()
            && super::super::git(s.tree, &["merge-base", "--is-ancestor", &commit, "HEAD"]).0
                == Some(0)
        {
            stuck.push((id.clone(), *class));
        }
    }
    if !stuck.is_empty() {
        // the gate beside the fix-up's check dropped, read neither green nor red (FR-012, 464 T66)
        l.append(BESIDE, &json!({"batch": s.id, "n": n, "dropped": true}))?;
        return Ok(Ask::Spent(stuck));
    }
    if live.is_empty() {
        return land_or_beside(l, s, todo, n);
    }
    gated(l, s, todo, &State::Red(live), n).map(|a| Ask::Red(Box::new(a)))
}

// The commit batch `id`'s finding `fid` is on.
fn commit_of(log: &[Value], id: &str, fid: &str) -> Option<String> {
    let line = log
        .iter()
        .find(|x| x["event"] == "finding" && x["batch"] == id && x["id"] == fid)?;
    line["commit"].as_str().map(str::to_owned)
}

// THE DROPPED FIX-UP VOIDED (the module's doc): where a cut's candidate could not take batch `id`'s fix-up `commit` again, its
// `fixed` line answers nothing.
//
// # Errors
//
// The findings log that cannot be written.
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

// The owed review's bundle and its ONE `owed` line - none where the batch already has one (a resume).
pub(in crate::runner::run) fn owed(l: &Lane, s: &Snap) -> Result<(), String> {
    if said(l.common, s.id, None) {
        return Ok(());
    }
    let (file, count, _, _) = crate::review::write_bundle(l.common, s.tree, s.id, &[])?;
    let at = file.to_string_lossy().into_owned();
    let line = format!(
        "lane: batch {} (develop's snapshot {}) waits - its tier review is owed (review-tier develop-to-main, FR-012), {count} change(s) bundled at {at}: {} - the lane's runner takes the batch at its next poll (make lane-start where none runs)",
        s.id,
        l7r_gate_land::land::branches::short(s.d),
        crate::review::review_dispatch(l.common, &file, s.id)
    );
    let prompt = crate::review::review_prompt(l.common, &file, s.id);
    moved(
        l,
        s.id,
        &prompt,
        json!({"batch": s.id, "line": line, FIELD: at}),
        &at,
    )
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
    if b.state == log::BatchState::Fixing {
        let review = b
            .lines
            .iter()
            .rev()
            .find(|x| x["event"] == "owed" && x[FIELD].is_string());
        return review.is_some_and(|x| x[FIXUP].is_null())
            && tier_review::state(&tier_review::read(common), &b.id) == State::Owed;
    }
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

// THE REPLY'S UNITS FOR A FIX-UP OWED BESIDE THE REVIEW (468 T30): batch `b` awaiting its fix-up, its last `owed` line holding a
// review the review's own (no fix-up check owed yet, as [`waits`] reads it) and the reply recorded RED - its open findings but
// those on a change the batch ejected ([`unejected`]), as units (`review <id> <class>`); none otherwise.
#[must_use]
pub(in crate::runner::run) fn reply_units(common: &Path, b: &Batch) -> Vec<String> {
    let review = b
        .lines
        .iter()
        .rev()
        .find(|x| x["event"] == "owed" && x[FIELD].is_string())
        .filter(|_| b.state == log::BatchState::Fixing);
    if !review.is_some_and(|x| x[FIXUP].is_null()) {
        return Vec::new();
    }
    match tier_review::state(&tier_review::read(common), &b.id) {
        State::Red(open) => State::Red(unejected(common, &b.id, open)).units(),
        _ => Vec::new(),
    }
}

// THE STEP'S ASK of the open batch `b` (the lane's tree's lock the step's): where it was held for its review and the reply is now
// recorded, its remaining changes run; true where it ran.
//
// # Errors
//
// The run's own.
pub(in crate::runner::run) fn poll(l: &Lane, b: &Batch) -> Result<bool, String> {
    if b.state != log::BatchState::Reviewing || waits(l.common, b) {
        return Ok(false);
    }
    // the batch reads `gating` from here, its attempt under way (464 T82: lane-26 read `awaiting its tier review` through its gate)
    l.append("taken", &json!({"batch": b.id, "why": "review"}))?;
    let left = super::super::super::remaining(b, &std::collections::BTreeSet::new());
    super::again(l, b, &left).map(|()| true)
}

// Each open finding of batch `id` as its unit, with the index among `todo` of the change it names where `todo` holds it.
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

// THE BATCH'S OWN TIER-REVIEW ROW IS THE REVIEW'S (464 T113, T127): while batch `id`'s review is red (`tier_review::state`, read
// here, not from the row's text) its findings ride as the review's units ([`placements`]), so the plan gate's row naming batch `id`
// is dropped from `reds`, whatever of its wording the first pass's cut left - never a refusal naming no change, which stopped
// lane-28, lane-31, lane-32 and lane-36 (2026-11-30) - and a first pass whose exit `first` that row alone refused reads as clean, 0.
fn without_own_row(common: &Path, reds: &mut Vec<attribute::Red>, id: &str, first: i32) -> i32 {
    let red = matches!(
        tier_review::state(&tier_review::read(common), id),
        State::Red(_)
    );
    if red && attribute::drop_own_review_row(reds, id) && !reds.iter().any(attribute::Red::is_row) {
        0
    } else {
        first
    }
}

// [`gated`]'s stop where its first pass (`first`) or its `make done` ended with no exit code (moved out of it for clippy's
// `too_many_lines`): the runner stopped, the batch open.
fn no_exit(l: &Lane, id: &str, n: usize, first: bool, at: &str) -> Result<Attempt, String> {
    let what = if first {
        "make land's first pass"
    } else {
        "make done"
    };
    stopped(
        l,
        id,
        format!("lane: batch {id}: {what} ended with no exit code at attempt {n} (it could not start, or was killed) - the runner stopped, the batch open: {at}"),
    )
}

// THE CANDIDATE GATED ALONE (`make done`, nothing pushed) while the review is red, attempt `n`: its `run` line, and its red as
// `make land`'s is read, with the review's units added (the module's doc). THE LANDING'S FIRST PASS RUNS BESIDE IT (464 T67:
// `make land` with [`FIRST_PASS`], ahead of the gate in the same attempt file): a refusal is read as `make land`'s is
// (`read_refusal`) - a row naming no change stops the runner, a hold waits, a named row routes its change - at the attempt the
// fix-up is owed from, not the one after it. WHY: batch lane-24 met an open arbiter fix, two `Built here` hosts and an audit entry
// only at attempts 2 and 3, its one fix-up spent (2026-11-29). Both always run, so one attempt reports every red.
fn gated(l: &Lane, s: &Snap, todo: &[&HandIn], red: &State, n: usize) -> Result<Attempt, String> {
    let began = (l.now)();
    let args = LandArgs::of(s.tree, s.id, todo)?;
    let (spec, mixed) = (args.spec.as_str(), args.mixed);
    let spec_dir = format!("specs/{spec}");
    let (attempt, file, err) = attempt_file(l, s.id, n)?;
    let told = told(l, s, todo, n);
    let mut env = vec![
        ("SPECIFY_FEATURE", spec),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("L7R_LANE_BATCH", s.id),
    ];
    env.extend(told.iter().map(|(k, v)| (*k, v.as_str())));
    let clone = |f: &std::fs::File| crate::snapshot::at(&attempt, f.try_clone());
    let (file2, err2) = (clone(&file)?, clone(&err)?);
    let beside = standing(l, s, n);
    let t0 = beside
        .as_ref()
        .and_then(|b| b["t0"].as_str().map(str::to_owned))
        .unwrap_or_else(|| now_stamp(SystemTime::now()));
    let first = args
        .command(s.tree, s.id, &[(FIRST_PASS, "1")])
        .stdout(file)
        .stderr(err)
        .status()
        .map_or(-1, |x| x.code().unwrap_or(-1));
    // a gate run now is read as it runs (468 T25, `stream`), a red review's units owed beside its first red
    let also = red.units();
    let watch = stream::Watch {
        id: s.id,
        tree: s.tree,
        todo,
        n,
        halving: false,
        attempt: &attempt,
        t0: &t0,
        spec,
        mixed,
        also: &also,
        beside: false,
    };
    let done = gate_done(beside.as_ref(), (l, &watch), &env, file2, err2);
    let t1 = now_stamp(SystemTime::now());
    let at = attempt.to_string_lossy().into_owned();
    if first == -1 || done == -1 {
        return no_exit(l, s.id, n, first == -1, &at);
    }
    let output = std::fs::read_to_string(&attempt).unwrap_or_default();
    let events = log::lines_of(&log_path_in(s.tree, spec, l.env));
    let mut reds = attribute::reds(&events, (&t0, &t1), s.tree, &output);
    let pass = without_own_row(l.common, &mut reds, s.id, first);
    let code = if done == 0 { pass } else { done };
    let Read {
        mut units,
        mut one_pass,
        mut verdict,
        own,
        stray,
        refused,
    } = if code == 0 {
        Read::green()
    } else {
        Read::of(l, s, todo, mixed, &reds)
    };
    let rides = placements(l.common, s.id, red, todo);
    let placed = rides.iter().filter_map(|(i, u)| i.map(|i| (i, u.clone())));
    units.extend(also.iter().cloned());
    one_pass.extend(also.iter().cloned());
    place(&mut verdict, placed);
    // the run's own minutes: a gate beside the review it took keeps its minutes on its `beside` line, and the run names its `n` in
    // `took` (468 T215: lane-211's run n=1 read 2.2 minutes, 1.9 of them its beside gate's, and was filed as a second gate)
    let minutes = (((l.now)() - began) / 6.0).round() / 10.0;
    let set: Vec<String> = todo
        .iter()
        .map(|h| super::super::short(&h.commit))
        .collect();
    let mut line = json!({"batch": s.id, "n": n, "set": set, "code": code, "minutes": minutes, "attempt": at, "red": units,
                "gate": "done", "first_pass": first, FIELD: also});
    if let Some(b) = &beside {
        line[TOOK] = b["n"].clone();
    }
    l.append("run", &line)?;
    let red = Redden {
        n,
        attempt: at,
        units,
        one_pass,
        verdict,
        review: rides,
        own,
        stray,
        lint: super::super::fixup::head::of(&reds),
    };
    red_of(l, s, (n, code), &output, refused, red)
}

// The gated attempt `n`'s `red` read where its gate exited `code` with `output`: a refusal of the tree's gate lock or of the disk
// floor is no red, else the red, or its first-pass refusal `refused` read as `make land`'s is.
fn red_of(
    l: &Lane,
    s: &Snap,
    (n, code): (usize, i32),
    output: &str,
    refused: attribute::Refusal,
    red: Redden,
) -> Result<Attempt, String> {
    // the gate lock's refusal is no red (464 T88, `gate_lock`): its holder waited out, the attempt run again
    if let Some(line) = (code != 0)
        .then(|| super::super::gate_lock::refusal(output))
        .flatten()
    {
        super::super::gate_lock::wait(l, s.id, n, s.tree, line, &red.attempt)?;
        return Ok(Attempt::Waited);
    }
    // and so is the disk floor's (477 T755): the runner stopped, the batch open
    if let Some(line) = (code != 0)
        .then(|| super::super::disk_floor::refusal(output))
        .flatten()
    {
        return super::super::disk_floor::stop(l, s.id, n, line, &red.attempt);
    }
    if matches!(refused, attribute::Refusal::None) {
        return Ok(Attempt::Red(red));
    }
    read_refusal(l, (s.id, s.tree), (n, false), output, refused, red)
}

// What snapshot `s`'s gate of attempt `n` over `todo` is told (468 T203): `fixup::across::told`.
fn told(l: &Lane, s: &Snap, todo: &[&HandIn], n: usize) -> Vec<(&'static str, String)> {
    let shas: Vec<&str> = todo.iter().map(|h| h.commit.as_str()).collect();
    fixup::across::told(l, s.id, s.tree, &shas, n)
}

// The gate beside the review read where it stands (464 T66), its output after the first pass's; else `make done` run now in
// the watched tree, read as it runs (468 T25, `stream::wait`) - its exit code, -1 where it has none.
fn gate_done(
    beside: Option<&Value>,
    (l, watch): (&Lane, &stream::Watch),
    env: &[(&str, &str)],
    mut out: std::fs::File,
    err: std::fs::File,
) -> i32 {
    match beside {
        Some(b) => {
            let kept = std::fs::read(b["attempt"].as_str().unwrap_or_default()).unwrap_or_default();
            let _ = std::io::Write::write_all(&mut out, &kept);
            b["done"]
                .as_i64()
                .and_then(|c| i32::try_from(c).ok())
                .unwrap_or(-1)
        }
        None => in_tree(watch.tree, &["--no-print-directory", "done"], env)
            .stdout(out)
            .stderr(err)
            .spawn()
            .and_then(|child| stream::wait(l, watch, child))
            .map_or(-1, |x| x.code().unwrap_or(-1)),
    }
}

// A red attempt's reading: its units, those one fix-up pass fixes, the changes they are placed on, the fix-up's own and the stray
// ones, and the first pass's refusal.
struct Read {
    units: Vec<String>,
    one_pass: Vec<String>,
    verdict: Verdict,
    own: Vec<String>,
    stray: Verdict,
    refused: attribute::Refusal,
}

impl Read {
    // A green attempt's: nothing red, nothing refused.
    fn green() -> Self {
        Self {
            units: Vec::new(),
            one_pass: Vec::new(),
            verdict: Verdict::Placed(Vec::new()),
            own: Vec::new(),
            stray: Verdict::Placed(Vec::new()),
            refused: attribute::Refusal::None,
        }
    }

    // The reds `reds` of the set `todo` read against its changes.
    fn of(l: &Lane, s: &Snap, todo: &[&HandIn], mixed: bool, reds: &[attribute::Red]) -> Self {
        let changes: Vec<_> = todo.iter().map(|h| change_of(s.tree, h, mixed)).collect();
        Self {
            units: reds.iter().map(|r| r.unit.clone()).collect(),
            one_pass: fixup::one_pass(reds),
            verdict: attribute::attribute(reds, &changes),
            own: fixup::own(l, s.id, s.tree, reds, &changes),
            stray: fixup::stray(reds, &changes),
            refused: attribute::refusal(reds, &changes),
        }
    }
}

// The review's units placed on the changes their findings name (`placed`, each with its index in the set), beside the gate's.
fn place(verdict: &mut Verdict, placed: impl Iterator<Item = (usize, String)>) {
    match verdict {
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
}
