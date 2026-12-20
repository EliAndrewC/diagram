// THE TIER REVIEW ASKED BY THE SNAPSHOT BATCH (feature 464 T09; FR-012 as amended 2026-11-28, late evening: "`main` moves only on a
// green batch, the review included"): at `review-tier` `develop-to-main` each attempt of a snapshot batch, before anything runs,
// asks the batch's review as the lane crate's `review` records it (`l7r_gate_reviews::reviews::tier_review::state`):
//
// - OWED (no reply recorded): the bundle written (`crate::review::write_bundle`, `l7r-lane/reviews/<batch>.md`) and ONE `owed` line
//   naming the ONE `tier-cycle` dispatch (464 T84: it runs `spec-fidelity` on the bundle and the `make tier-review DO=record` that
//   records its reply, and writes the ledger row), the line carrying `review`
//   (the bundle's path); the run ends with the batch OPEN - THE GATE RUN BESIDE IT (464 T66, [`beside_gate`]): `make done` over the
//   candidate after the `owed` line, pushing nothing, its result kept on a `beside` line and read once the reply is recorded
//   ([`step::standing`], [`gated`]), so one fix-up is asked with both sets of reds. While it is owed a step and a resume pass the batch by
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
//   hold nothing ([`step::next`]).
// - The fix-up's commit, ARRIVED at the batch's ref (`Fix::commit`), answers NOTHING YET (464 T28, the tier review's 5bd10f8d1c):
//   its CHECK is owed - the bundle written (`crate::review::write_check`: the open findings, then the fix-up's own Decisions list
//   and diff) and ONE `owed` line carrying `review` and `fixup` (the commit), naming the ONE dispatch and the `make tier-review
//   DO=fixed ... REPLY=` that records it, both run by that `tier-cycle` agent; the batch held as an owed review is ([`waits`],
//   [`poll`]), the second gate run beside the
//   check as the first beside the review (464 T66). The reply recorded, a finding it
//   ANSWERED is fixed; one it left OPEN, or filed on the fix-up's own commit, stays red.
// - RED WITH THE FIX-UP SPENT ([`step::next`]): an open finding is the red the fix-up's gate repeats (FR-004) - a finding on a change of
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

use l7r_base::layout::log_path_in;
use l7r_gate_reviews::reviews::tier_review::{self, State};
use l7r_lane::lane_log;
use l7r_lane::tiers::ReviewTier;
use l7r_queue::guards::event_log_hooks::now_stamp;
use serde_json::{json, Value};

use super::super::attempt::stopped_by;
use super::super::seam::drive;
use super::super::{
    attempt_file, attempt_named, change_of, fixup, in_tree, last_wrote, read_refusal, stopped,
    stream, Attempt, Change, HandIn, LandArgs, Lane, Redden,
};
use super::red::Snap;
use crate::attribute;
use crate::lines::{BESIDE, FIELD, FIXUP, TOOK};
use crate::log::{self, Batch};
use crate::place::Place;
use l7r_gate_land::land::FIRST_PASS;

pub(in crate::run) mod gate;
pub(in crate::run) mod step;

pub(in crate::run) use gate::first_out;
use gate::{After, Read};
use step::{Arrived, Beside, Desc, Do, Fin, Found, Open, Outcome};

// What the attempt does after asking the review.
pub(in crate::run) enum Ask {
    // Owed: its line written, the batch held open.
    Owed,
    // Green: run the attempt - with the `n` of the green gate beside the review it stands on (`make land` on its stamp, the push
    // checks alone), its `run` line's `took` (468 T215).
    Land(Option<u64>),
    // Red: the candidate gated alone, its red with the review's units for the run's reading - or its first pass's refusal, read
    // as `make land`'s is (464 T67).
    Red(Box<Attempt>),
    // Spent (468 T157): stopping findings open on a commit no ejection takes out, the fix-up spent - the batch ends,
    // nothing landed and nothing ejected, and these findings are filed as its one repair (`super::spent`).
    Spent(Found),
}

// Whether the clone `common` asks the review at this tier.
pub(in crate::run) fn asked_here(common: &Path) -> bool {
    tier_review_at(common) == ReviewTier::DevelopToMain
}

// The review tier of the clone: a record that does not read is `builder`, the review asked as before the amendment (and so not here).
fn tier_review_at(common: &Path) -> ReviewTier {
    l7r_lane::tiers::review_tier(common).unwrap_or(ReviewTier::Builder)
}

// THE ASK (the module's doc) of attempt `n` of the snapshot `s` over `todo`: decided by [`step::next`] (491 T04), each call made by
// [`act`].
//
// # Errors
//
// The bundle or a line that could not be written, a gate that could not start, a log that could not be written.
pub(in crate::run) fn ask(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    fix: &fixup::Fix,
    n: usize,
) -> Result<Ask, String> {
    if !asked_here(l.common) {
        return Ok(Ask::Land(None));
    }
    let desc = read(l, s, todo, fix, n);
    Ok(match drive(&desc, step::next, |a| act(l, s, todo, n, a))? {
        Fin::Owed => Ask::Owed,
        Fin::Land(took) => Ask::Land(took),
        Fin::Gate(red) => Ask::Red(Box::new(gated(l, s, todo, &red, n)?)),
        Fin::Spent(found) => Ask::Spent(found),
    })
}

// THE READER of the step's description: the findings log's review of the batch, the lane's log's lines of it, the fix-up, and where
// each open finding's commit stands.
fn read(l: &Lane, s: &Snap, todo: &[&HandIn], fix: &fixup::Fix, n: usize) -> Desc {
    let findings = tier_review::read(l.common);
    let lane = log::read(l.common);
    let state = tier_review::state(&findings, s.id);
    let held = |c: &String| {
        let args = ["merge-base", "--is-ancestor", c.as_str(), "HEAD"];
        super::super::git(s.tree, &args).0 == Some(0)
    };
    let stands = |(id, class): &(String, tier_review::Class)| {
        let on = step::commit_of(&findings, s.id, id);
        let is = |f: &dyn Fn(&String) -> bool| on.as_ref().is_some_and(f);
        Open {
            id: id.clone(),
            class: *class,
            change: is(&|c| todo.iter().any(|h| h.commit == *c)),
            ejected: is(&|c| lane_log::ejected(c, &lane)),
            // asked of git only where it decides: the fix-up spent
            held: fix.spent && is(&held),
        }
    };
    let open = match &state {
        State::Red(open) => open.iter().map(stands).collect(),
        _ => Vec::new(),
    };
    Desc {
        said: step::said(&lane, s.id, None),
        fix: fix.commit.as_ref().map(|c| Arrived {
            commit: c.clone(),
            checked: tier_review::checked(&findings, s.id, c),
            said: step::said(&lane, s.id, Some(c)),
        }),
        spent: fix.spent,
        open,
        beside: standing(l, s, n).map(|b| Beside {
            n: b["n"].as_u64(),
            red: b["done"] != 0,
        }),
        state,
    }
}

// THE ACTOR: one call, its outcome; no `if` over the repository's state.
fn act(l: &Lane, s: &Snap, todo: &[&HandIn], n: usize, a: Do) -> Result<Outcome, String> {
    match a {
        Do::Say(None) => owed(l, s).map(|()| Outcome::Said(None)),
        Do::Say(Some(fixup)) => check_owed(l, s, &fixup).map(|()| Outcome::Said(Some(fixup))),
        Do::Beside(of) => beside_gate(l, s, todo, (n, of.as_deref())).map(|()| Outcome::Gated),
        // read neither green nor red (FR-012, 464 T66)
        Do::Drop => l
            .append(BESIDE, &json!({"batch": s.id, "n": n, "dropped": true}))
            .map(|()| Outcome::Dropped),
    }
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
pub(in crate::run) fn beside_gate(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    (n, fixup): (usize, Option<&str>),
) -> Result<(), String> {
    let began = (l.now)();
    let args = LandArgs::of(s.tree, s.id, todo)?;
    let spec = args.spec.as_str();
    let spec_dir = l7r_gate_core::spec_dir::rel(s.tree, &spec);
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
    // MAIN TOOK EVERY CHANGE while it ran (468 T166, `stream::overtaken`, which stopped it): read neither green nor red, and the
    // batch ended as superseded at once, as a batch awaiting its fix-up is (`fixup/stuck.rs`) - its review owed no more
    let over = stream::overtaken(l, todo, None);
    let mut line = json!({"batch": s.id, "n": n, "head": head(s.tree), "done": done, "t0": t0, "t1": t1, "minutes": minutes,
                "attempt": attempt.to_string_lossy()});
    for mark in gate::marks(done, &output, over) {
        line[mark] = json!(true);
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

// The file name of the gate beside batch `id`'s review, attempt `n`, or beside its fix-up `fixup`'s check ([`beside_gate`]).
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

// The gate beside the review that attempt `n` of `s` may read ([`step::standing`]), the candidate's commit its tree's now.
fn standing(l: &Lane, s: &Snap, n: usize) -> Option<Value> {
    step::standing(&log::read(l.common), s.id, n, &head(s.tree)).cloned()
}

// THE FIX-UP CHECK OWED (the module's doc) for the fix-up's `commit`: its bundle and ONE `owed` line, asked where none names it already ([`step::next`]).
fn check_owed(l: &Lane, s: &Snap, commit: &str) -> Result<(), String> {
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

// THE DROPPED FIX-UP VOIDED (the module's doc): where a cut's candidate could not take batch `id`'s fix-up `commit` again, its
// `fixed` line answers nothing.
//
// # Errors
//
// The findings log that cannot be written.
pub(in crate::run) fn dropped(l: &Lane, id: &str, commit: Option<&str>) -> Result<(), String> {
    match commit {
        Some(c) if asked_here(l.common) => {
            tier_review::void(l.common, &l7r_gate_core::record::repo::utc_now(), id, c)
        }
        _ => Ok(()),
    }
}

// The owed review's bundle and its ONE `owed` line, asked where the batch has none yet ([`said`]).
pub(in crate::run) fn owed(l: &Lane, s: &Snap) -> Result<(), String> {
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

// Whether batch `id` already has its `owed` line for the review: a batch taken again writes no second.
pub(in crate::run) fn said(common: &Path, id: &str) -> bool {
    step::said(&log::read(common), id, None)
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
    use log::BatchState::{Fixing, Reviewing};
    matches!(b.state, Fixing | Reviewing) && step::waiting(b, &tier_review::read(common))
}

// THE REPLY'S UNITS FOR A FIX-UP OWED BESIDE THE REVIEW (468 T30): batch `b` awaiting its fix-up, its last `owed` line holding a
// review the review's own (no fix-up check owed yet, as [`waits`] reads it) and the reply recorded RED - its open findings but
// those on a change the batch ejected (464 T32), as units (`review <id> <class>`); none otherwise.
#[must_use]
pub(in crate::run) fn reply_units(common: &Path, b: &Batch) -> Vec<String> {
    step::reply(b, &tier_review::read(common), &log::read(common))
}

// THE STEP'S ASK of the open batch `b` (the lane's tree's lock the step's): where it was held for its review and the reply is now
// recorded, its remaining changes run; true where it ran.
//
// # Errors
//
// The run's own.
pub(in crate::run) fn poll(l: &Lane, b: &Batch) -> Result<bool, String> {
    if b.state != log::BatchState::Reviewing || waits(l.common, b) {
        return Ok(false);
    }
    // the batch reads `gating` from here, its attempt under way (464 T82: lane-26 read `awaiting its tier review` through its gate)
    l.append("taken", &json!({"batch": b.id, "why": "review"}))?;
    let left = crate::left::remaining(b, &std::collections::BTreeSet::new());
    super::again(l, b, &left).map(|()| true)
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
    let spec_dir = l7r_gate_core::spec_dir::rel(s.tree, &spec);
    let (attempt, file, err) = attempt_file(l, s.id, n)?;
    let told = told(l, s, todo, n);
    let mut env = vec![
        ("SPECIFY_FEATURE", spec),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("L7R_LANE_BATCH", s.id),
    ];
    env.extend(told.iter().map(|(k, v)| (*k, v.as_str())));
    let clone = |f: &std::fs::File| crate::tier::at(&attempt, f.try_clone());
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
    if let Some(what) = gate::no_exit(first, done) {
        let line = format!("lane: batch {}: {what} ended with no exit code at attempt {n} (it could not start, or was killed) - the runner stopped, the batch open: {at}", s.id);
        return stopped(l, s.id, line);
    }
    let output = std::fs::read_to_string(&attempt).unwrap_or_default();
    let events = log::lines_of(&log_path_in(s.tree, spec, l.env));
    let mut reds = attribute::reds(&events, (&t0, &t1), &Place::read(s.tree, &events), &output);
    // the batch's review as it stands now, read after the gate: its findings the review's own row names
    let findings = tier_review::read(l.common);
    let open = matches!(tier_review::state(&findings, s.id), State::Red(_));
    let code = gate::code(open, &mut reds, s.id, (first, done));
    let commits: Vec<&str> = todo.iter().map(|h| h.commit.as_str()).collect();
    let rides = gate::placements(&findings, s.id, red, &commits);
    let read = if code == 0 {
        Read::green()
    } else {
        let changes: Vec<Change> = todo.iter().map(|h| change_of(s.tree, h, mixed)).collect();
        let own = fixup::own(l, s.id, s.tree, &reds, &changes);
        let mut read = Read::of(&reds, &changes, own);
        // a failing line's file is its last writer's alone (494 T74)
        let changes = last_wrote::narrowed(s.tree, &reds, &changes, &commits);
        read.refused = attribute::refusal(&reds, &changes);
        read
    };
    let read = read.with(&rides);
    // the run's own minutes: a gate beside the review it took keeps its minutes on its `beside` line, and the run names its `n` in
    // `took` (468 T215: lane-211's run n=1 read 2.2 minutes, 1.9 of them its beside gate's, and was filed as a second gate)
    let minutes = (((l.now)() - began) / 6.0).round() / 10.0;
    let set: Vec<String> = todo
        .iter()
        .map(|h| super::super::short(&h.commit))
        .collect();
    let mut line = json!({"batch": s.id, "n": n, "set": set, "code": code, "minutes": minutes, "attempt": at, "red": read.units,
                "gate": "done", "first_pass": first, FIELD: also});
    if let Some(b) = &beside {
        line[TOOK] = b["n"].clone();
    }
    l.append("run", &line)?;
    let red = Redden {
        n,
        attempt: at,
        units: read.units,
        one_pass: read.one_pass,
        verdict: read.verdict,
        review: rides,
        own: read.own,
        stray: read.stray,
        lint: fixup::head::of(&reds),
    };
    // a refusal of the gate lock or the disk floor is no red; a first-pass refusal is read as `make land`'s is
    match gate::after(code, &output, &read.refused) {
        After::Stopped(stop) => stopped_by(l, (s.id, s.tree), n, &stop, &red.attempt),
        After::Red => Ok(Attempt::Red(red)),
        After::Refused => read_refusal(l, (s.id, s.tree), (n, false), &output, read.refused, red),
    }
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
