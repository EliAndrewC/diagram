// The tier review as the snapshot batch asks for it. `main` moves only on a green batch, its review included. So at `review-tier`
// `develop-to-main` each attempt of a snapshot batch, before anything runs, asks for the batch's review and acts on its state
// (`l7r_gate_reviews::reviews::tier_review::state`):
//
// - Owed (no reply recorded). The bundle is written (`crate::review::write_bundle`, `l7r-lane/reviews/<batch>.md`), and one `owed`
//   line, carrying `review` (the bundle's path), names the one `tier-cycle` dispatch: that agent runs `spec-fidelity` on the bundle
//   and the `make tier-review DO=record` that records its reply, and writes the ledger row. The run ends with the batch open, after
//   the gate has run beside the review ([`beside_gate`]): `make done` over the candidate, pushing nothing, its result kept on a
//   `beside` line and read once the reply is recorded ([`step::standing`], [`gated`]), so that one fix-up is asked for with both
//   sets of reds. While the review is owed a step and a resume pass the batch by ([`waits`]), and `make lane-wait` reads it as
//   neither dead nor stalled; once a reply is recorded the next step takes it ([`poll`]). `make land` waits for the review because
//   it gates and pushes in one run, and would push a batch that the review has not read.
// - Red (a finding open). The candidate is gated alone ([`gated`]: `make done`, nothing pushed; the `run` line's `gate` is `done`
//   and its `review` the units). The review's units (`review <id> <class>`, `State::units`) join the gate's as reds that the
//   batch's one fix-up fixes in one pass, and are placed on the changes their findings name; then the snapshot run reads the red as
//   any other (`fixup::owed` first). A gate red of another kind is handled as it is without a review, and the review is asked again
//   at the next attempt. A gate red placed on no change still goes to that fix-up where every red is one pass's. A red that no
//   fix-up takes, and that would be bisected, first ejects each change a finding names ([`first_out`]). In a later attempt a
//   finding on an ejected change holds nothing ([`step::next`]).
// - The fix-up's commit has arrived at the batch's ref (`Fix::commit`). It answers nothing by itself: its check is owed. The bundle
//   is written (`crate::review::write_check`: the open findings, then the fix-up's own Decisions list and diff), and one `owed`
//   line, carrying `review` and `fixup` (the commit), names the one dispatch and the `make tier-review DO=fixed ... REPLY=` that
//   records it, both run by a `tier-cycle` agent. The batch is held as for an owed review ([`waits`], [`poll`]), the second gate
//   run beside the check as the first was beside the review. Once the reply is recorded, a finding it answered is fixed; one it
//   left open, or filed on the fix-up's own commit, stays red.
// - Red with the fix-up spent ([`step::next`]). An open finding on a change of the set is gated as above and placed on that change,
//   which the run then ejects (`fixup::owed` asks for no second fix-up); the gate beside the check is the one read for it. A
//   finding on a change already ejected, or on one a hold-out left out of the candidate, holds nothing. One on a commit the
//   candidate holds that no ejection takes out (the fix-up's own, a review-only change) ends the batch, nothing landed and nothing
//   ejected: it is filed as the batch's one repair, the next snapshot is held until that repair is on `develop` (`super::spent`),
//   and the gate beside the check is dropped (a `beside` line `dropped`).
// - A fix-up that is dropped, for its own red or because the candidate formed again could not take it ([`dropped`]). Its commit is
//   voided (`tier_review::void`), so its `fixed` line answers nothing and the next ask reads the findings it answered as red, the
//   fix-up spent. Those filed on the fix-up itself are moot.
// - Green: the attempt lands, on the green gate beside the review where one stands. Where that gate was red, its red is read and
//   nothing lands.

use std::path::Path;
use std::time::SystemTime;

use l7r_event_log::guards::event_log_hooks::now_stamp;
use l7r_gate_reviews::reviews::tier_review::{self, State};
use l7r_lane::lane_log;
use l7r_lane_facts::knobs::ReviewTier;
use l7r_text::layout::log_path_in;
use serde_json::{json, Value};

use super::super::attempt::{stopped_by, Stop};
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
use l7r_gate_land_run::FIRST_PASS;

pub(in crate::run) mod gate;
// the review's decider and its wait are `l7r_gate_lane_batch`'s, whose fix-up reads the wait too
pub(in crate::run) use crate::run::snapshot_base::{reply_units, step, waits};

pub(in crate::run) use gate::first_out;
use gate::{After, Read};
use step::{Arrived, Beside, Desc, Do, Fin, Found, Open, Outcome};

// What the attempt does after asking the review.
pub(in crate::run) enum Ask {
    // Owed: its line written, the batch held open.
    Owed,
    // Green: run the attempt - with the `n` of the green gate beside the review it stands on (`make land` on its stamp, the push
    // checks alone), its `run` line's `took`.
    Land(Option<u64>),
    // Red: the candidate gated alone, its red with the review's units for the run's reading - or its first pass's refusal, read as
    // `make land`'s is.
    Red(Box<Attempt>),
    // Spent: stopping findings open on a commit no ejection takes out, the fix-up spent - the batch ends, nothing landed and
    // nothing ejected, and these findings are filed as its one repair (`super::spent`).
    Spent(Found),
}

// Whether the clone `common` asks the review at this tier.
pub(in crate::run) fn asked_here(common: &Path) -> bool {
    tier_review_at(common) == ReviewTier::DevelopToMain
}

// The review tier of the clone. A record that does not read is `builder`, so the review is not asked here.
fn tier_review_at(common: &Path) -> ReviewTier {
    l7r_lane_facts::knobs::review_tier(common).unwrap_or(ReviewTier::Builder)
}

// The ask (the module's doc) of attempt `n` of the snapshot `s` over `todo`: decided by [`step::next`], each call made by [`act`].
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
        // read neither green nor red
        Do::Drop => l
            .append(BESIDE, &json!({"batch": s.id, "n": n, "dropped": true}))
            .map(|()| Outcome::Dropped),
    }
}

// The gate beside the owed review or check, run where its `owed` line was freshly written: `make done` over the candidate as it
// stands, attempt `n`, pushing nothing. Its exit, span and output are kept on one `beside` line (`head` the tree it gated) for the
// reply's step to read ([`standing`]). A review and a gate each take minutes, so the gate runs while the reviewer reads. It is
// `make done` alone because `make land` gates and pushes in one run; the landing's first pass, which reads state outside the tree,
// is still asked afresh by [`gated`].
//
// Its file is `<batch>.beside-<n>.log`, and beside a fix-up's check (`fixup` that commit) `<batch>.beside-<n>.fixup-<commit's first
// 10>.log`. The two can have the same `n`: a gate beside the review that turns red owes the fix-up while it still runs, so the
// batch's next attempt keeps its `n`. Under one name the second gate would write over the red gate's log, which that fix-up's
// `fixup` line names.
pub(in crate::run) fn beside_gate(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    (n, fixup): (usize, Option<&str>),
) -> Result<(), String> {
    let began = (l.now)();
    let args = LandArgs::of(s.tree, s.id, todo)?;
    let spec = args.spec.as_str();
    let spec_dir = l7r_gate_core::spec_dir::rel(s.tree, spec);
    let (attempt, file, err) = attempt_named(l, &beside_name(s.id, n, fixup))?;
    // its attempt and, after the fix-up, what it keeps (`fixup::across::told`)
    let told = told(l, s, todo, n);
    let mut env = vec![
        ("SPECIFY_FEATURE", spec),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("L7R_LANE_BATCH", s.id),
    ];
    env.extend(told.iter().map(|(k, v)| (*k, v.as_str())));
    let t0 = now_stamp(SystemTime::now());
    // read as it runs (`stream`): a red one pass fixes owes the batch's fix-up before this gate ends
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
    // a gate beside that the tree's lock (`gate_lock`) or the disk floor (`disk_floor`) refused is read neither green nor red: the
    // attempt's landing gates afresh
    let output = std::fs::read_to_string(&attempt).unwrap_or_default();
    // where main took every change while it ran (`stream::overtaken`, which stopped it), the gate is read neither green nor red,
    // and the batch ends as superseded at once, as a batch awaiting its fix-up does (`fixup/stuck.rs`): its review is owed no more
    let over = stream::overtaken(l, todo, None);
    let mut line = json!({"batch": s.id, "n": n, "head": head(s.tree), "done": done, "t0": t0, "t1": t1, "minutes": minutes,
                "attempt": attempt.to_string_lossy()});
    for mark in gate::marks(done, &output, over) {
        line[mark] = json!(true);
    }
    l.append(BESIDE, &line)?;
    overtook(l, s.id, over, &|b| {
        fixup::stuck::superseded_after(l, b, Some(minutes))
    })
}

// Batch `id` ended as superseded (`end`) where main took its every change while the gate beside its review ran (`over`); else
// nothing, the batch still waiting on its review.
fn overtook(
    l: &Lane,
    id: &str,
    over: bool,
    end: &dyn Fn(&Batch) -> Result<bool, String>,
) -> Result<(), String> {
    let of = || log::batches(&log::read(l.common));
    let batch = over.then(|| of().into_iter().rev().find(|x| x.id == id));
    batch.flatten().map_or(Ok(()), |b| end(&b).map(|_| ()))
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

// The fix-up check owed (the module's doc) for the fix-up's `commit`: its bundle and its one `owed` line, asked where none names it
// already ([`step::next`]).
fn check_owed(l: &Lane, s: &Snap, commit: &str) -> Result<(), String> {
    let file = crate::review::write_check(l.common, s.tree, s.id, commit)?;
    let line = format!(
        "lane: batch {} (develop's snapshot {}) waits - its fix-up {} is owed its check before it answers any tier review finding (464 T28, FR-004): {} - the lane's runner takes the batch at its next poll (make lane-start where none runs)",
        s.id,
        l7r_gate_land_base::branches::short(s.d),
        l7r_gate_land_base::branches::short(commit),
        crate::review::check_dispatch(l.common, &file, s.id, commit)
    );
    let at = file.to_string_lossy().into_owned();
    let prompt = crate::review::check_prompt(l.common, &file, s.id, commit);
    let fields = json!({"batch": s.id, "line": line, FIELD: at, FIXUP: commit});
    moved(l, s.id, &prompt, fields, &at)
}

// The owed line, moved where the runner dispatches (`crate::dispatch`). Where the clone's `lane-dispatch` knob is `runner`, the
// agent is started on `prompt`, its line `fields` written as moved and the dispatch logged as a move; else the line stands as it is
// and wakes the session.
fn moved(l: &Lane, id: &str, prompt: &str, mut fields: Value, at: &str) -> Result<(), String> {
    let sent = crate::dispatch::moved(l.common, l.env, id, prompt, &mut fields);
    l.append("owed", &fields)?;
    crate::dispatch::logged(l.common, id, sent.as_ref(), at)
}

// The dropped fix-up voided (the module's doc): where batch `id`'s fix-up `commit` was dropped from the candidate, its `fixed` line
// answers nothing.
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

// The owed review's bundle and its one `owed` line, asked where the batch has none yet ([`said`]).
pub(in crate::run) fn owed(l: &Lane, s: &Snap) -> Result<(), String> {
    let (file, count, _, _) = crate::review::write_bundle(l.common, s.tree, s.id, &[])?;
    let at = file.to_string_lossy().into_owned();
    let line = format!(
        "lane: batch {} (develop's snapshot {}) waits - its tier review is owed (review-tier develop-to-main, FR-012), {count} change(s) bundled at {at}: {} - the lane's runner takes the batch at its next poll (make lane-start where none runs)",
        s.id,
        l7r_gate_land_base::branches::short(s.d),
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

// The step's ask of the open batch `b` (the lane's tree's lock the step's): where it was held for its review and the reply is now
// recorded, its remaining changes run; true where it ran.
//
// # Errors
//
// The run's own.
pub(in crate::run) fn poll(l: &Lane, b: &Batch) -> Result<bool, String> {
    if b.state != log::BatchState::Reviewing || waits(l.common, b) {
        return Ok(false);
    }
    // the batch reads `gating` from here, its attempt under way, and not still as awaiting its review
    l.append("taken", &json!({"batch": b.id, "why": "review"}))?;
    let left = crate::left::remaining(b, &std::collections::BTreeSet::new());
    super::again(l, b, &left).map(|()| true)
}

// The candidate gated alone (`make done`, nothing pushed) while the review is red, attempt `n`: its `run` line, and its red read as
// `make land`'s is, with the review's units added (the module's doc).
//
// The landing's first pass runs before it, in the same attempt file (`make land` with [`FIRST_PASS`]). A refusal is read as `make
// land`'s is (`read_refusal`): a row naming no change goes to the batch's one fix-up where that can mend it, and otherwise ends the
// batch, waits on `develop` or stops the runner; a hold waits; a named row routes its change. Both always run, so that one attempt
// reports every red: a refusal met only at a later attempt would find the batch's one fix-up already spent.
fn gated(l: &Lane, s: &Snap, todo: &[&HandIn], red: &State, n: usize) -> Result<Attempt, String> {
    let began = (l.now)();
    let args = LandArgs::of(s.tree, s.id, todo)?;
    let (spec, mixed) = (args.spec.as_str(), args.mixed);
    let spec_dir = l7r_gate_core::spec_dir::rel(s.tree, spec);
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
    // a gate run now is read as it runs (`stream`), a red review's units owed beside its first red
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
    exited(l, s.id, n, (first, done), &at)?;
    let output = std::fs::read_to_string(&attempt).unwrap_or_default();
    let events = log::lines_of(&log_path_in(s.tree, spec, l.env));
    // a hooks-test killed before its summary still names its red suites
    let output = output + &stream::hook_reds(l.common, (s.id, n), &t0);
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
        let blamed = last_wrote::narrowed(s.tree, &reds, &changes, &commits);
        Read::of(&reds, &changes, &blamed, own)
    };
    let mut read = read.with(&rides);
    fixup::not_whole(&mut read.units, &mut read.one_pass, &reds, &output);
    // the run's own minutes: a gate beside the review it took keeps its minutes on its `beside` line, and the run names its `n` in
    // `took`, so that no gate is counted twice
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
        reds,
    };
    let at = red.attempt.clone();
    let wait = |stop: &Stop| stopped_by(l, (s.id, s.tree), n, stop, &at);
    come_to(l, (s.id, s.tree), (code, &output), read.refused, red, &wait)
}

// What the gated attempt `red`, its make's exit `code` and `output`, comes to ([`gate::after`]): a refusal of the gate lock or the
// disk floor is no red and is answered by `wait`; a first-pass refusal is read as `make land`'s is.
fn come_to(
    l: &Lane,
    of: (&str, &Path),
    (code, output): (i32, &str),
    refused: attribute::Refusal,
    red: Redden,
    wait: &dyn Fn(&Stop) -> Result<Attempt, String>,
) -> Result<Attempt, String> {
    match gate::after(code, output, &refused) {
        After::Stopped(stop) => wait(&stop),
        After::Red => Ok(Attempt::Red(red)),
        After::Refused => read_refusal(l, of, (red.n, false), output, refused, red),
    }
}

// The runner stopped, batch `id` open, where a `make` of its attempt `n` (its file `at`) ended with no exit code: the first pass's
// and the gate's are `codes`.
fn exited(l: &Lane, id: &str, n: usize, codes: (i32, i32), at: &str) -> Result<(), String> {
    let Some(what) = gate::no_exit(codes.0, codes.1) else {
        return Ok(());
    };
    stopped(l, id, format!("lane: batch {id}: {what} ended with no exit code at attempt {n} (it could not start, or was killed) - the runner stopped, the batch open: {at}"))
}

// What snapshot `s`'s gate of attempt `n` over `todo` is told: `fixup::across::told`.
fn told(l: &Lane, s: &Snap, todo: &[&HandIn], n: usize) -> Vec<(&'static str, String)> {
    let shas: Vec<&str> = todo.iter().map(|h| h.commit.as_str()).collect();
    fixup::across::told(l, s.id, s.tree, &shas, n)
}

// The gate beside the review read where it stands, its output after the first pass's; else `make done` run now in the watched tree,
// read as it runs (`stream::wait`). Returns its exit code, -1 where it has none.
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

#[cfg(test)]
mod tests;
