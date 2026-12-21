// THE CORRECTNESS TIER'S STEP (feature 461 T135, plan D20; FR-012): what the second runner (`runner::check`) does each poll.
//
// 1. Its tree, `<clone>-check` (`builder-tree check`, made once by the pool under the reserved holder `check`), brought to
//    `staging`'s tip, clean, and main taken into `staging` there (`land`'s `take_main`, plan D18), after a fetch whose failure
//    is no stop (the last fetched `origin/main` is taken). A merge the carry's rules cannot finish is filed by the taking itself,
//    once a tip of main, as an `integrate` entry; the step goes on over `staging` as it stands.
// 2. Where `staging`'s tip S is not `develop`'s and `check-tier-wait-s` has passed since S was first seen, S is FROZEN: a
//    `snapshot` line (`id` `check-<n>`, `snapshot` S, `develop`, `changes` - the first-parent chain `develop`..S, oldest first,
//    the merges that took main among them). A hand-in that arrives during the run is not in S; it is in the next snapshot.
// 3. The tree brought to S, and `check-tier-checks` run there, each `make --no-print-directory check-tier <target>`, every
//    target's output in the attempt's ONE file (`l7r-lane/attempts/check-<n>.log`, never overwritten): the goal `check-tier`
//    first, so the checks' own Phase lines carry `make=check-tier` (`l7r_base::make::outermost_goal` reads a run's first
//    goal), which T141 books as a category of its own; the goal itself does nothing. Every target runs, a red one too, so the
//    `run` line names each red target.
// 4. GREEN: `develop` moved to S by the swap (`branches::advance`, forward only: S holds `develop`, because nothing else writes
//    it) and a `moved` line - and NO `owed` line (FR-012: "a green move to `develop` is no wake"). RED: the
//    red is placed from the record, else bisected by prefix, and its change ejected from `staging` by a revert, ONE `owed` line an
//    ejection (plan D21 steps 1 and 2, 461 T137: `red.rs`), and the snapshot is run again at once over `staging` as the ejection
//    left it - so `develop` is not left behind while a red waits on its repair. A red `develop` shows alone ejects and bisects no
//    change: its one repair is owed and the next snapshot holds every staging change (468 T156, `red.rs` step 4). A red of a [`REPORTED`] check (lint-changed, 464
//    T153) is no red: named under `reported` on the `run` and `moved` lines, `develop` moved over it. A snapshot that ended red with nothing ejected (a
//    merge that took main, a change that cannot be ejected) is not run again: the tier waits for `staging` to move.
//
//    Each move of `develop` starts the tools' refresh at once (464 T71, `Tier::refresh`; [`tools`] in production), so develop's
//    new tools build begins as it moves, not at the next gate call in the clone or a runner's query.
//
//    After the direct route (step 5), each move writes its `promoted` line ([`promoted`]) and ticks nothing (486 T06, plan D3): a
//    task's box is ticked inside the hand-in that carries its work (486 T05), so `develop` holds the tick with the work.
//
// 3a. Beside the checks, the snapshot is asked for a task id on a second task line that `develop` did not have (464 T131,
//    `l7r_gate_land_base::taken_ids`: spec-lint's check 7, which only the landing gate asked under the tiers): one is red (the
//    unit [`TAKEN`] on the `run` line) with ONE `owed` line naming each id, `develop` unmoved and nothing ejected - an ejection's
//    revert keeps `specs/`, so it could not take the line out; the snapshot is not run again until `staging` moves (the fix filed).
//
// 2a. A `[blocking]` hand-in behind other changes is TAKEN FIRST (468 T44, `first.rs`): the prefix through it is run as the
//    snapshot before the whole tip (its `snapshot` line's `first` naming it), so `develop` and main take the fix before any prefix
//    lacking it is bisected; the whole tip is run after it, in the same step.
//
// 2b. A HAND-IN BUILT ON A CHANGE EJECTED SINCE WAITS (470 T36, `waits.rs`): where a hand-in's `done` line names (`built_on`) a
//    change `staging` has reverted, and that change's repair is not yet on `staging`, the snapshot is cut short of it (and of the
//    ejected change and its revert), one `waits` line said once; nothing is run where nothing is left before the cut. A red change
//    whose revert could not be made holds it the same way until its repair is in (497 T61, `unreverted.rs`).
//
// 2c. A POLL WHERE NOTHING MOVED RESTS (494 T52, `rest.rs`): after a step that ran nothing, the runner's polls skip it until a branch
//    tip or a log moves.
//
// 4a. A green that does not merge with the filings `develop` took meanwhile is KEPT (489 T99, `kept.rs`): what conflicts is owed on
//    one line, and the promotion is tried again on the same run once `develop` moves.
//
// 5. A move over a `[blocking]` task's hand-in fast-forwards main to `develop`'s new tip at once (461 T232, `direct.rs`), one
//    `direct` line; where main is not an ancestor of it, the line says why and the batch lands it as before.
//
// 6. AT `review-tier` `staged-to-develop` (483 T55, `review.rs`): each snapshot's tier review is owed at its `snapshot` line, its
//    checks the gate beside it; green checks are held (`review-held`) until the review is green, a red review ejects the changes its
//    findings name, and no green bisection prefix moves `develop`.
//
// Every line carries `"tier": "check"` (D8), which the lane's wake (`wake.rs`) and its batches leave out of the lane's own reading.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use l7r_event_log::guards::event_log_hooks::now_stamp;
use l7r_gate_land_base::branches::{self, DEVELOP, STAGING};
use l7r_gate_land_carry::take_main::{take_main, Took};
use l7r_gate_land_filing::fast_track::{promote, Unmoved};
use serde_json::{json, Value};

use crate::log;
use crate::tier::{at, line, lines, TAKEN};

mod carry;
pub mod direct;
mod first;
mod kept;
pub mod promoted;
mod red;
mod rest;
mod reverts;
mod review;
mod unreverted;
pub mod waits;

pub use rest::{polled, Rest};
pub use reverts::REVERTS;

// The goal every check of the tier is run under, first (the module's doc, step 3): the Makefile's do-nothing `check-tier`.
pub const GOAL: &str = "check-tier";
// The `why` of a red snapshot's `owed` line.
pub const RED: &str = l7r_lane::lane_log::promotion::RED;

// THE CHECKS WHOSE RED IS REPORTED, NEVER EJECTED (464 T153): lint-changed's red is named under `reported` on the `run` and `moved`
// lines and kept in the attempt file, `develop` moved over it, so the develop-to-main batch's landing gate lints it again and its one
// fix-up (461 FR-004) mends it, blocking no builder. The GM for feature 462 (request.md): "any amount of time that we spend fixing
// lint errors in the builders affects our task throughput ... Whereas adding more rounds to the lengthier step of having to land
// develop branch changes on main is not something that blocks future tasks"; 464 T101 had ejected a lint red at the hand-in.
pub const REPORTED: [&str; 1] = ["lint-changed"];
// The Phase steps of the [`REPORTED`] checks (464 T150): a red snapshot's placement reads none of their lines, so a lint red - the
// base's own debt among them (r65, 464 T104, ejected on rust/guard's lint at check-235, 2026-11-30 05:12Z) - charges no change
// beside a test red, as it charges none alone.
pub const REPORTED_STEPS: [&str; 1] = ["lint"];

// What one step reads and calls, handed in so a test drives it.
pub struct Tier<'a> {
    // The clone's git common directory.
    pub common: &'a Path,
    // Seconds since the epoch.
    pub now: &'a dyn Fn() -> f64,
    // `check-tier-wait-s`: the seconds a new tip of `staging` waits before it is frozen.
    pub wait_s: f64,
    // `check-tier-checks`: the make targets run on a snapshot, in order.
    pub checks: &'a [String],
    // The tier's tree brought to a commit (`""`: `staging`'s tip), its path: `builder-tree check` in production.
    pub tree: &'a dyn Fn(&str) -> Result<PathBuf, String>,
    // One check run: `make ... check-tier <target>` in the tree, its output appended to the attempt file; its exit.
    pub make: &'a dyn Fn(&Path, &str, &Path) -> i32,
    // The direct route's push of a commit to main (461 T232, `direct.rs`): [`direct::push`] in production.
    pub push: &'a dyn Fn(&Path, &str) -> Result<(), String>,
    // The mirror refreshed after a direct push (464 T106's `mirror_refresh`): [`direct::mirror`] in production.
    pub mirror: &'a dyn Fn(&Path) -> Result<(), String>,
    // The tools' refresh started each time the tier moves `develop` (464 T71), given the clone's git common directory: [`tools`] in
    // production.
    pub refresh: &'a dyn Fn(&Path),
    // The runner's environment, naming the programs a repair's headless builder is briefed and started with (468 T98,
    // `crate::dispatch::builder::tier`): the process's own in production.
    pub env: &'a dyn Fn(&str) -> Option<String>,
}

// The tip of `staging` the tier last saw move, and when: the wait's clock.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    pub tip: String,
    pub since: f64,
}

// `sha` already ran red as a snapshot: a `run` line of the tier naming it with a code not 0, or a hold its tier review ended spent
// (483 T55, `review.rs`).
fn ran_red(own: &[Value], sha: &str) -> bool {
    own.iter()
        .any(|l| l["event"] == "run" && l["snapshot"] == sha && l["code"] != 0)
        || review::spent_on(own, sha)
}

// The first-parent chain `from`..`to`, oldest first.
fn chain(tree: &Path, from: &str, to: &str) -> Vec<String> {
    crate::git::git(
        tree,
        &[
            "rev-list",
            "--first-parent",
            "--reverse",
            &format!("{from}..{to}"),
        ],
    )
    .unwrap_or_default()
    .lines()
    .map(str::to_owned)
    .collect()
}

// One step of the correctness tier (the module's doc): true where it ran a snapshot.
//
// # Errors
//
// The tree that could not be brought, main that could not be taken (a tree not clean, a missing ref), `staging` or `develop`
// missing, `develop` moved by another writer, or a line that could not be written - each naming it.
pub fn step(t: &Tier, seen: &mut Option<Seen>) -> Result<bool, String> {
    fetch(t);
    pass(t, seen)
}

// `origin/main` brought up to date; a fetch that fails is no stop (the module's doc, step 1).
fn fetch(t: &Tier) {
    let _ = crate::git::git(t.common, &["fetch", "-q", "origin", "main"]);
}

// [`step`] over the `origin/main` last fetched.
fn pass(t: &Tier, seen: &mut Option<Seen>) -> Result<bool, String> {
    let tree = (t.tree)("")?;
    let now = l7r_gate_core::record::repo::utc_now();
    match take_main(&tree, &now) {
        Ok(Took::Held | Took::Merged { .. }) => {}
        Ok(Took::Conflict {
            main,
            files,
            repair,
        }) => conflict(t, &main, &files, &repair)?,
        Err(e) => return Err(format!("the correctness tier could not take main: {e}")),
    }
    let tip = |name: &str| {
        branches::tip(&tree, name)?.ok_or_else(|| {
            format!("{name} names no commit - make tiers-init makes the tiers' branches")
        })
    };
    // 483 T55: a snapshot held for its tier review is read before any other - it waits, or ends (moved, ejected, its repair filed)
    match review::poll(t)? {
        review::Poll::None => {}
        review::Poll::Wait => return Ok(false),
        review::Poll::Ended => {
            *seen = None;
            return Ok(true);
        }
    }
    let (s, d) = (tip(STAGING)?, tip(DEVELOP)?);
    if s == d {
        *seen = None;
        return Ok(false);
    }
    let own = lines(t.common);
    if ran_red(&own, &s) {
        return Ok(false);
    }
    if seen.as_ref().is_none_or(|x| x.tip != s) {
        *seen = Some(Seen {
            tip: s.clone(),
            since: (t.now)(),
        });
    }
    let since = seen.as_ref().map_or(0.0, |x| x.since);
    if (t.now)() - since < t.wait_s {
        return Ok(false);
    }
    let (mut own, mut s, mut d) = (own, s, d);
    // each run again follows an ejection, which takes a change of the chain out, or a blocking hand-in's prefix taken first (468
    // T44), at most once a change: twice the chain's length bounds them
    let mut ran = false;
    for _ in 0..=2 * chain(&tree, &d, &s).len() {
        let first = first::blocking(t.common, &tree, &own, &d, &s);
        let whole = first.as_ref().map_or(s.as_str(), |(c, _)| c.as_str());
        // 470 T36: a hand-in built on a change ejected since, its repair not yet on staging, holds the snapshot short of it
        // 477 T500: a cut carried through a stuck revert's repairs or past a commit `make tier-carry` names, and never run again red
        let cut = waits::cut(t.common, &tree, &own, &d, whole)?
            .map(|c| carry::past(t.common, &tree, &own, &d, whole, &c));
        let (at, first) = match cut {
            Some(cut) if (cut == d || ran_red(&own, &cut)) && !ran => return Ok(false),
            Some(cut) if cut == d || ran_red(&own, &cut) => break,
            Some(cut) => (cut, None),
            None => (whole.to_owned(), first.map(|(_, x)| x)),
        };
        // 489 T99: a green kept over a conflict waits for develop to move, then is promoted on the run it has
        if let Some(held) = kept::standing(&own, &at) {
            if held["stands"] == d.as_str() {
                return Ok(ran);
            }
            return kept::again(t, held).map(|()| true);
        }
        ran = true;
        if !run(t, &own, &at, &d, first.as_deref())? && first.is_none() {
            return Ok(true);
        }
        own = lines(t.common);
        // a snapshot held for its review (483 T55): nothing more is run until its reply is read
        if review::standing(&own).is_some() {
            return Ok(true);
        }
        let tree = (t.tree)("")?;
        (s, d) = (tip_of(&tree, STAGING)?, tip_of(&tree, DEVELOP)?);
        if s == d || ran_red(&own, &s) {
            break;
        }
    }
    *seen = None;
    Ok(true)
}

// A TAKING OF MAIN STOPPED IN CONFLICT (468 T150): its repair - the `integrate` entry `why` `main` the taking filed - owed on ONE
// line of the tier's through the tier's repair builder ([`crate::dispatch::builder::tier::owe`]), so at `lane-dispatch=runner` its
// builder is started headless as a red snapshot's is (468 T98); none where a line of the tier's already names that repair (the
// conflict meets every step until the repair lands). 2026-12-04 06:36Z r204 was filed and started by neither runner, the session
// briefing it by hand. Its `id` is `take-main-<main>`, no snapshot's: the builder's marker and output file are named by it.
fn conflict(t: &Tier, main: &str, files: &[String], repair: &str) -> Result<(), String> {
    let owed = lines(t.common)
        .iter()
        .any(|l| l["event"] == "owed" && l["repair"] == repair);
    if owed {
        return Ok(());
    }
    let id = format!("take-main-{}", branches::short(main));
    let said = format!(
        "lane: the correctness tier could not take origin/main {} into staging - the merge stops in {} - filed as integrate repair {repair}; staging and develop stand without it until the repair is handed in",
        branches::short(main),
        files.join(", ")
    );
    let fields = json!({"id": id, "main": main, "why": "main", "repair": repair, "line": said});
    crate::dispatch::builder::tier::owe(t.common, t.env, &fields).map(|_| ())
}

fn tip_of(tree: &Path, name: &str) -> Result<String, String> {
    branches::tip(tree, name)?.ok_or_else(|| {
        format!("{name} names no commit - make tiers-init makes the tiers' branches")
    })
}

// Steps 2 to 4 over the snapshot `s` of `develop` `d`: true where a red's ejection moved `staging`, to be run again.
// `first`: the blocking hand-in whose prefix `s` is, taken first (468 T44), named on the `snapshot` line as `first`.
#[expect(
    clippy::too_many_lines,
    reason = "steps 2 to 4 of one snapshot in their order, each outcome read in place (468 T44)"
)]
fn run(t: &Tier, own: &[Value], s: &str, d: &str, first: Option<&str>) -> Result<bool, String> {
    let began = (t.now)();
    let nth = own.iter().filter(|l| l["event"] == "snapshot").count() + 1;
    let id = format!("check-{nth}");
    let tree = (t.tree)(s)?;
    let changes = chain(&tree, d, s);
    let mut said = json!({"id": id, "snapshot": s, "develop": d, "changes": changes});
    if let Some(f) = first {
        said["first"] = Value::from(f);
    }
    line(t.common, "snapshot", &said)?;
    // 483 T55: at staged-to-develop its tier review owed now, the checks below the gate beside it
    let asked = review::owe(t, &id, s, &tree, &changes)?;
    let attempt = t
        .common
        .join(log::DIR)
        .join(crate::ask::ATTEMPTS)
        .join(format!("{id}.log"));
    std::fs::create_dir_all(attempt.parent().unwrap_or(t.common))
        .and_then(|()| std::fs::File::create(&attempt).map(drop))
        .map_err(|e| format!("lane: {}: {e}", attempt.display()))?;
    let t0 = now_stamp(SystemTime::now());
    let mut red = Vec::new();
    let mut reported = Vec::new();
    let mut code = 0;
    // 501 T04: the minutes before the first check (the tree brought, the chain read, a review owed) and each check's own
    let setup = minutes_since(t, began);
    let mut ran = Vec::new();
    for target in t.checks {
        let (exit, said) = timed(t, &tree, target, &attempt);
        ran.push(said);
        if exit != 0 && REPORTED.contains(&target.as_str()) {
            reported.push(target.clone());
        } else if exit != 0 {
            red.push(target.clone());
            if code == 0 {
                code = exit;
            }
        }
    }
    // a task id on a second task line that `develop` did not have (464 T131): no check's red, so placed on no change and ejected by
    // no revert (an ejection keeps `specs/`) - the snapshot held red, one owed line naming each id
    let taken = l7r_gate_land_base::taken_ids::introduced(&tree, d, s)?;
    if !taken.is_empty() {
        append_to(&attempt, &format!("== {TAKEN} ==\n{}\n", taken.join("\n")))?;
        red.push(TAKEN.to_owned());
        if code == 0 {
            code = 1;
        }
    }
    // a lane eject still reverting a hand-in develop holds (477 T481): held as a taken id is, one owed line, nothing ejected
    let reading = reverts::standing(&tree, d, s, &changes);
    // an eject a later repair of its task cancels (477 T551): its net change against develop, information alone
    if !reading.repaired.is_empty() {
        append_to(
            &attempt,
            &format!(
                "== {REVERTS}: cancelled by a repair (information) ==\n{}\n",
                reading.repaired.join("\n")
            ),
        )?;
    }
    let reverting = reading.held.clone();
    if !reverting.is_empty() {
        append_to(
            &attempt,
            &format!("== {REVERTS} ==\n{}\n", reverting.join("\n")),
        )?;
        red.push(REVERTS.to_owned());
        code = if code == 0 { 1 } else { code };
    }
    let t1 = now_stamp(SystemTime::now());
    let minutes = (((t.now)() - began) / 6.0).round() / 10.0;
    let at = attempt.to_string_lossy().into_owned();
    line(
        t.common,
        "run",
        &json!({"id": id, "snapshot": s, "code": code, "red": red, "reported": reported, "minutes": minutes,
                "setup_minutes": setup, "checks": ran, "attempt": at}),
    )?;
    if !taken.is_empty() {
        let said = format!(
            "lane: the correctness tier's snapshot {id} ({}) puts a task id on a second task line, which the landing gate refuses (spec-lint's 'task id ... is taken'): {} - develop stays at {}; remove the second line in the coordinator's tree, {}, and make file-staged MSG=\"<subject>\"",
            branches::short(s),
            taken.join("; "),
            branches::short(d),
            l7r_base::layout::Layout::from_common(t.common)
                .coordinator()
                .display()
        );
        line(
            t.common,
            "owed",
            &json!({"id": id, "snapshot": s, "why": TAKEN, "line": said}),
        )?;
        red.retain(|r| r != TAKEN);
    }
    if !reverting.is_empty() {
        // 477 T637: said once a state, then hourly
        let state = reverts::state(t.common, d, &reading);
        let at = (t.now)();
        if !reverts::quiet(own, &state, at) {
            let said = reverts::said(&id, s, d, &reverting);
            line(
                t.common,
                "owed",
                &json!({"id": id, "snapshot": s, "why": REVERTS, "line": said, "state": state, "said_at": at}),
            )?;
        }
        red.retain(|r| r != REVERTS);
    }
    if (!taken.is_empty() || !reverting.is_empty()) && red.is_empty() {
        return Ok(false);
    }
    if code != 0 {
        let snap = red::Snap {
            id: &id,
            s,
            d,
            tree: &tree,
            attempt: &attempt,
            span: (&t0, &t1),
            red: &red,
            chain: &changes,
        };
        return red::red(t, &snap);
    }
    green(t, &tree, (&id, s, d), &changes, (minutes, &reported), asked)
}

// A GREEN SNAPSHOT'S END (step 4) of snapshot `id` (`s`, over `develop` `d`, its chain `changes`) in `tree`: held for its review where
// one is owed and not yet green, else `develop` moved ([`moved_to`]); `asked`, its review owed already. Its checks' own run, or a red
// run again green (501 T03, `red/stray.rs`): false, nothing to run again.
//
// # Errors
//
// The review's bundle or a line that could not be written, or [`moved_to`]'s.
fn green(
    t: &Tier,
    tree: &Path,
    (id, s, d): (&str, &str, &str),
    changes: &[String],
    (minutes, reported): (f64, &[String]),
    asked: bool,
) -> Result<bool, String> {
    // 483 T55: the knob read again before develop moves - a snapshot frozen before a switch to staged-to-develop owes its review now
    let asked = asked || review::owe(t, id, s, tree, changes)?;
    // green checks wait for a review not yet green, develop left where it stands
    if asked && !review::green(t.common, id) {
        return review::hold(t.common, id, s).map(|()| false);
    }
    moved_to(t, tree, (id, s, d), (minutes, reported), asked)
}

// A GREEN SNAPSHOT'S MOVE (step 4) of snapshot `id` (`s`, over `develop` `d`) in `tree` - its run's `minutes` and `reported` checks
// named on the `moved` line - after its checks, or after the tier review it was held for (483 T55, `review.rs`; `reviewed`, the
// line's `review` naming it): false, nothing to run again.
//
// # Errors
//
// `develop` moved by another writer, a line that could not be written, the direct route's or the ticks' own.
fn moved_to(
    t: &Tier,
    tree: &Path,
    (id, s, d): (&str, &str, &str),
    (minutes, reported): (f64, &[String]),
    reviewed: bool,
) -> Result<bool, String> {
    // develop where it stands now: a spec-only filing may have put its lines there while the snapshot ran (468 T192)
    let now = review::develop_now(tree, d)?;
    match promote(tree, s, d, &now)? {
        Ok(to) => {
            let mut said = json!({"id": id, "snapshot": s, "from": d, "minutes": minutes, "reported": reported});
            if to != s {
                said["to"] = Value::from(to.as_str());
            }
            if reviewed {
                said[review::WHY] = Value::from(id);
            }
            line(t.common, "moved", &said)?;
            (t.refresh)(t.common);
            direct::after(t, tree, id, d, &to)?;
            // PROCESS: TASK_TICK_BRANCH.promotion_ticks_nothing
            // the promotion's line, no tick (486 T06, `promoted.rs`)
            promoted::said(t, tree, id, (d, &to)).map(|()| false)
        }
        Err(Unmoved::Conflict { stands, why }) => {
            kept::keep(t, (id, s, d), (minutes, reported), reviewed, (&stands, &why)).map(|()| false)
        }
        Err(Unmoved::Moved(stands)) => Err(format!(
            "develop was moved by another writer (to {}) while snapshot {id} ran - the correctness tier is its one writer",
            branches::short(&stands)
        )),
    }
}

// ONE CHECK TIMED (501 T04): `target` run by the tier's `make` in `tree` into `attempt` - its exit, and the entry a `run` line's
// `checks` names it by: the target, its exit and its minutes to the hundredth. Why: a `run` line named only its red checks and the
// whole run's minutes, so the rise of the promotion's daily median from about 1 minute (12-10 to 12-16) to 5.2 (12-20) could not be
// placed on any check (a measure-reader over lane.jsonl, 2026-12-21, 3649 runs).
pub(crate) fn timed(t: &Tier, tree: &Path, target: &str, attempt: &Path) -> (i32, Value) {
    let began = (t.now)();
    let exit = (t.make)(tree, target, attempt);
    let said = json!({"target": target, "code": exit, "minutes": minutes_since(t, began)});
    (exit, said)
}

// The minutes from `began` to the tier's clock now, to the hundredth.
pub(crate) fn minutes_since(t: &Tier, began: f64) -> f64 {
    (((t.now)() - began) / 0.6).round() / 100.0
}

// The production check run (the module's doc, step 3): `make --no-print-directory check-tier <target>` in `tree`, its standard
// streams appended to `attempt` after a header line, the caller's make and session variables removed (`lane_batch::run::STRIPPED`).
// A make that cannot start is -1.
#[must_use]
pub fn make(tree: &Path, target: &str, attempt: &Path) -> i32 {
    let open = || {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(attempt)
    };
    // the file and its second handle, for stderr, got together: a clone that fails is the open's -1 (464 T42: one exit, one line)
    let Some((mut out, err)) = open().and_then(|o| o.try_clone().map(|e| (o, e))).ok() else {
        return -1;
    };
    let _ = writeln!(out, "== make {GOAL} {target} ==");
    let mut c = command(tree, target);
    c.stdout(out).stderr(err);
    c.status().map_or(-1, |s| s.code().unwrap_or(-1))
}

// The check run's `make` in `tree`, its streams the caller's to set.
#[must_use]
pub fn command(tree: &Path, target: &str) -> std::process::Command {
    let mut c = std::process::Command::new("make");
    // a target's words each an argument (464 T103: the probe of `develop` alone is `rust-test CRATE=<dir>`)
    c.args(["--no-print-directory", GOAL])
        .args(target.split_whitespace())
        .current_dir(tree)
        .stdin(std::process::Stdio::null());
    for k in crate::ask::STRIPPED {
        c.env_remove(k);
    }
    // the tier's builds, on the critical path, take the critical slot (477 T676, `l7r_gate_rustc`'s `slot/critical.rs`)
    c.env(l7r_gate_rustc::rustc::BUILD_CRITICAL, "1");
    c
}

// THE TOOLS' REFRESH STARTED WHEN `develop` MOVES (464 T71, 464 T62's candidate): `bash <clone>/scripts/hooks/lib/tool-source.sh check
// <clone>`, its `tools_check` - the refresh of develop's tip started detached where it is neither the good build's nor the failed
// one's, nothing off the staged tiers. Before, the refresh began only at the next gate call in the clone or a runner's query, so a
// tooling fix `develop` took waited on some session's next command. The clone's own copy of the script, not the tier's tree's,
// which the next snapshot checks out under a running bash. Waited on only for the script's own return (it detaches the build); a
// script missing or failing is no stop - the next gate call starts the refresh, as before.
//
// "The clone" is the layout resolver's switch home (463 T068): today's clone, the coordinator's tree in the develop branch layout,
// the tree whose `docs/settings/switches.json` `tools_check` reads (463 T071's `tools_clone_of`), never the main checkout.
pub fn tools(common: &Path) {
    let clone = &l7r_base::layout::Layout::from_common(common).switch_home();
    let null = std::process::Stdio::null;
    let _ = std::process::Command::new("bash")
        .arg(clone.join("scripts/hooks/lib/tool-source.sh"))
        .arg("check")
        .arg(clone)
        .stdin(null())
        .stdout(null())
        .stderr(null())
        .status();
}

// `text` appended to the attempt file `attempt`.
fn append_to(attempt: &Path, text: &str) -> Result<(), String> {
    let wrote = std::fs::OpenOptions::new()
        .append(true)
        .open(attempt)
        .and_then(|mut f| f.write_all(text.as_bytes()));
    at(attempt, wrote)
}

// The production tree (step 1, step 3): `builder-tree check [<commit>]` run in process from the coordinator's tree, its path.
//
// # Errors
//
// The pool's refusal, as it said it.
pub fn tree(common: &Path, commit: &str) -> Result<PathBuf, String> {
    // the coordinator's tree (463 T068), as the lane runner's `coordinator_tree` asks the pool from (T050); the pool reads its common
    // directory from either
    let clone = &l7r_base::layout::Layout::from_common(common).coordinator();
    let mut args = vec!["check".to_owned()];
    if !commit.is_empty() {
        args.push(commit.to_owned());
    }
    let said = l7r_gate_task_tree::builder_tree::cli(&args, clone);
    if said.code != 0 {
        return Err(said.stderr.trim_end().to_owned());
    }
    Ok(PathBuf::from(said.stdout.trim()))
}

#[cfg(test)]
pub(crate) mod tests;
