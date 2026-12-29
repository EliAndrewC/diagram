// The correctness tier's step: what the second runner (`runner::check`) does at each poll. It checks a snapshot of `staging` and,
// where that is green, moves `develop` to it.
//
// 1. The tier's tree is the pool's `check` tree (`builder-tree check`), made once. It is brought to `staging`'s tip, clean, and
//    main is merged into `staging` there (`take_main`). `origin/main` is fetched first; where the fetch fails, the last one
//    fetched is taken, since the next poll fetches again. A merge that stops in conflict is filed as an `integrate` repair, once
//    for each tip of main, and the step goes on over `staging` as it stands.
//
// 2. Where `staging`'s tip S is not `develop`'s and `check-tier-wait-s` has passed since S was first seen, S is frozen: a
//    `snapshot` line with its `id` (`check-<n>`), `snapshot` (S), `develop` and `changes` (the first-parent chain `develop`..S,
//    oldest first, the merges that took main among them). A hand-in that arrives during the run is in the next snapshot.
//
// 2'. Before S is frozen, the agent files that repeat a page changed since `develop` are written again on it, in a commit of the runner's
//     own that the snapshot takes with it, named on its line's `synced` (`copies.rs`).
//
// 2a. A `[blocking]` hand-in that stands before the tip is taken first (`first.rs`): the prefix through it is run as a snapshot
//     of its own, named by its line's `first`, and the whole tip after it in the same step. So `develop` and main take the fix
//     before any prefix lacking it is bisected.
//
// 2b. A hand-in built on a change ejected since waits for that change's repair (`waits.rs`). The snapshot is cut short of it, and
//     of the ejected change and its revert, with one `waits` line; nothing is run where nothing is left before the cut. A red
//     change whose revert could not be made cuts the snapshot in the same way until its repair is in (`unreverted.rs`).
//
// 2b2. Before a cut is run, a red it holds that nothing answered, on the chain or in `develop`, is asked on `staging`'s tip, and mended there
//     carries the cut to that tip (`red/held.rs`).
//
// 2b3. Nothing is run while a red whose repair is open, `develop`'s own or the hand-ins', was last seen standing on `staging`'s tip. Its tests are
//     run there again each time `staging` moves in more than specs (`red/tip.rs`).
//
// 2c. After a step that ran nothing, the runner's polls are skipped until a branch tip or a log moves (`rest.rs`).
//
// 3. The tree is brought to S and each of `check-tier-checks` run there, as `make --no-print-directory check-tier <target>`.
//    Every target's output goes to the attempt's one file (`karo-lane/attempts/check-<n>.log`). The goal `check-tier` does
//    nothing; it stands first because `karo_base::make::outermost_goal` reads a run's first goal, so the checks' Phase lines carry
//    `make=check-tier` and their time is counted as the tier's. The quick checks run first, all of them, in an order read from the
//    lane's log (`order.rs`), then the ones that can compile, all of them too, so that the `run` line names each red target. A
//    quick check that fails is asked of `develop` at once, and ends the run where `develop` does not fail alike (`early.rs`).
//
// 3a. Before the checks, the snapshot is asked (`questions.rs`) whether it puts a task id on a second task line that `develop` did not have
//     (`karo_gate_land_base::taken_ids`), which the landing gate would refuse. That ends the run, no check asked: a red of its own ([`TAKEN`] on the `run`
//     line) with one `owed` line naming each id. Nothing is ejected for it: an ejection's revert keeps `specs/`, so it could not
//     take the line out. The snapshot is not run again until `staging` moves. A feature the snapshot closes without what closing
//     owes is held the same way (`closes.rs`).
//
// 4. Green: `develop` is moved to S (`fast_track::promote`), or to a merge of S with the spec-only filings `develop` took
//    meanwhile, and a `moved` line is written. There is no `owed` line, since a green move needs nobody. Red: `red.rs` places the
//    red on a change from the record or by bisection and ejects that change from `staging` by a revert, with one `owed` line for
//    each ejection. The snapshot is then run again at once over `staging` without the change, so that `develop` is not left
//    behind while the repair is made. A red that `develop` shows alone ejects nothing (`red.rs`, step 4). A snapshot that ended
//    red with nothing ejected is not run again: the tier waits for `staging` to move. The red of a [`REPORTED`] check is only
//    named, and `develop` moves over it; what a check finds that holds nobody is filed from its green run (`ruled.rs`).
//
//    Each move of `develop` starts the refresh of its tools at once (`Tier::refresh`), so their build does not wait for the next
//    command that needs them. After the direct route (step 5) it writes its `promoted` line ([`promoted`]) and ticks nothing,
//    since a hand-in's commit already holds its task's tick.
//
//    Each test that failed in it and passed when run again alone is filed as a task (`again.rs`) beside the next snapshot's run, with
//    whatever else waits to be filed (`beside.rs`).
//
// 4a. A green that does not merge with the filings `develop` took meanwhile is kept (`kept.rs`): what conflicts is owed on one
//     line, and the promotion is tried again on the same run once `develop` moves.
//
// 4b. A move over a run whose Rust tests were left, `develop`'s kept tool not knowing the command, writes one `owed` line, and the next
//     batch tests from the commit before that move (`untested.rs`).
//
// 5. A move over a `[blocking]` task's hand-in puts it on main at once (`direct.rs`), with one `direct` line, which says why
//    where main was not moved.
//
// 6. At `review-tier` `staged-to-develop` (`review.rs`) each snapshot's tier review is owed at its `snapshot` line, and the
//    checks run beside it. Green checks are held until the review is green, a red review ejects the changes its findings name,
//    and no green prefix of a bisection moves `develop`.
//
// 7. Before the tree is first brought, what a killed runner's check left running is ended, and a check that another live run's lock
//    refused is asked again once that run has ended, never read as a red (`leftover.rs`).
//
// 8. Next, a check that a fix went onto `develop` without (`make develop-fix SKIP_CHECK=`) is run on that fix as soon as it works again, and
//    a red one takes the fix back out (`skipped.rs`).
//
// Every line carries `"tier": "check"`, by which the lane's own readers tell it from the lane runner's lines. The tier's `owed`
// lines still wake the session.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use karo_event_log::guards::event_log_hooks::now_stamp;
use karo_gate_land_base::branches::{self, DEVELOP, STAGING};
use karo_gate_land_carry::take_main::{take_main, Took};
use karo_gate_land_filing::fast_track::{promote, Unmoved};
use serde_json::{json, Value};

use crate::log;
use crate::tier::{at, line, lines, CLOSES, TAKEN};

mod again;
mod asked;
mod beside;
mod busy_day;
mod carry;
mod checkout;
mod closes;
mod copies;
pub mod direct;
mod early;
mod first;
mod git_tests;
mod kept;
mod later;
mod leftover;
mod look;
mod mended;
mod order;
pub mod promoted;
mod questions;
mod red;
mod rest;
mod reverts;
mod review;
mod ruled;
pub mod skipped;
mod unreverted;
mod untested;
mod waits;
mod watched;

pub use asked::{readied, Second, LOOK};
pub(crate) use leftover::asked as unrefused;
pub use leftover::recorded;
pub use rest::{polled, Rest};
pub use reverts::REVERTS;

// The goal every check of the tier is run under, first (the module's doc, step 3): the Makefile's do-nothing `check-tier`.
pub const GOAL: &str = "check-tier";
// The `why` of a red snapshot's `owed` line.
pub const RED: &str = karo_lane::lane_log::promotion::RED;

// PROCESS: CHECK_RUN_AT_LATEST_STAGE.lint_at_validation
// The checks whose red is reported and never ejected, where `check-tier-checks` names one, as its setting does not: the red is named under
// `reported` on the `run` and `moved` lines, and `develop` moves over it. The develop-to-main batch's gate lints again and its one fix-up mends the lint. A round more on the way to main
// holds up no other task, while an ejection for lint takes a builder's time.
pub const REPORTED: [&str; 1] = ["lint-changed"];
// The Phase steps of the [`REPORTED`] checks. The placement of a red snapshot reads none of their lines: otherwise a lint red
// beside a test red, perhaps one the base already carries, would be charged to a change.
pub const REPORTED_STEPS: [&str; 1] = ["lint"];

// What one step reads and calls, handed in so a test drives it.
pub struct Tier<'a> {
    // The clone's git common directory.
    pub common: &'a Path,
    // Seconds since the epoch.
    pub now: &'a dyn Fn() -> f64,
    // `check-tier-wait-s`: the seconds a new tip of `staging` waits before it is frozen.
    pub wait_s: f64,
    // `check-tier-checks`: the make targets run on a snapshot, in the order `order.rs` puts them in.
    pub checks: &'a [String],
    // The tier's tree brought to a commit (`""`: `staging`'s tip), its path: `builder-tree check` in production.
    pub tree: &'a dyn Fn(&str) -> Result<PathBuf, String>,
    // One check run: `make ... check-tier <target>` in the tree, its output appended to the attempt file; its exit.
    pub make: &'a dyn Fn(&Path, &str, &Path) -> i32,
    // The direct route's push of a commit to main (`direct.rs`): [`direct::push`] in production.
    pub push: &'a dyn Fn(&Path, &str) -> Result<(), String>,
    // The mirror refreshed after a direct push: [`direct::mirror`] in production.
    pub mirror: &'a dyn Fn(&Path) -> Result<(), String>,
    // The tools' refresh, and the main checkout's move to `develop`, started each time the tier moves `develop`, given the clone's git common directory: [`tools`] in
    // production.
    pub refresh: &'a dyn Fn(&Path),
    // The runner's environment, naming the programs a repair's headless builder is briefed and started with
    // (`crate::dispatch::builder::tier`): the process's own in production.
    pub env: &'a dyn Fn(&str) -> Option<String>,
    // The second tree, where `develop` is asked a failed test while the checks run (`asked.rs`); none asks it in the first, after them.
    pub second: Option<Second<'a>>,
}

// The tip of `staging` the tier last saw move, and when: the wait's clock.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    pub tip: String,
    pub since: f64,
}

// `sha` already ran red as a snapshot: a `run` line of the tier naming it with a code not 0, but for a red it is promoted with
// (`red/shared.rs`), or a hold its tier review ended spent (`review.rs`).
fn ran_red(own: &[Value], sha: &str) -> bool {
    let red = |l: &Value| l["event"] == "run" && l["snapshot"] == sha && l["code"] != 0;
    (own.iter().any(red) && !red::shared::promotes(own, sha)) || review::spent_on(own, sha)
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

// One step of the correctness tier (the module's doc), its filings made before each run and not beside it: true where it ran a snapshot.
// The runner's own is [`polled`].
//
// # Errors
//
// The tree that could not be brought, main that could not be taken (a tree not clean, a missing ref), `staging` or `develop`
// missing, `develop` moved by another writer, or a line that could not be written - each naming it.
pub fn step(t: &Tier, seen: &mut Option<Seen>) -> Result<bool, String> {
    fetch(t);
    pass(t, seen, beside::Way::InTurn)
}

// `origin/main` brought up to date; a fetch that fails is no stop (the module's doc, step 1).
fn fetch(t: &Tier) {
    let _ = crate::git::git(t.common, &["fetch", "-q", "origin", "main"]);
}

// [`step`] over the `origin/main` last fetched, the filings going `way` beside each run (`beside.rs`).
fn pass(t: &Tier, seen: &mut Option<Seen>, way: beside::Way) -> Result<bool, String> {
    leftover::ended(t.common)?;
    skipped::ask(t)?;
    let tree = (t.tree)("")?;
    let now = karo_gate_core::record::repo::utc_now();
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
    // a snapshot held for its tier review is read before any other: it waits, or it ends (moved, ejected, or its repair filed)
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
    // the agent files' copies are written first, so that a red they made is asked at the tip that mends it
    let s = copies::synced(&tree, &d, s)?;
    // a red whose repair is open may be mended by now, and what waits for it then goes on
    red::tip::reasked(t, &tree, &chain(&tree, &d, &s))?;
    let (mut own, mut s, mut d) = (lines(t.common), s, d);
    // each run again follows an ejection, which takes a change of the chain out, or a blocking hand-in's prefix taken first, at
    // most once a change: twice the chain's length bounds them
    let mut ran = false;
    for _ in 0..=2 * chain(&tree, &d, &s).len() {
        // a prefix that would hold a red already mended further on, and not the mend, is no first snapshot (`mended.rs`)
        let first = first::blocking(t.common, &tree, &own, &d, &s)
            .filter(|(c, _)| mended::past(t.common, &tree, &own, (&d, &s), c).is_none());
        let whole = first.as_ref().map_or(s.as_str(), |(c, _)| c.as_str());
        // a hand-in built on a change ejected since holds the snapshot short of it until that change's repair is on staging;
        // `carry::past` may carry the cut further, and a cut that already ran red is not run again
        // PROCESS: LANE_CARRIED_PAST_A_STICK.red_cut_not_rerun
        let cut = waits::cut(t.common, &tree, &own, &d, whole)?
            .map(|c| carry::past(t.common, &tree, &own, &d, whole, &c))
            .map(|c| mended::past(t.common, &tree, &own, (&d, &s), &c).unwrap_or(c));
        let (at, first) = match cut {
            Some(cut) if (cut == d || ran_red(&own, &cut)) && !ran => return Ok(false),
            Some(cut) if cut == d || ran_red(&own, &cut) => break,
            Some(cut) => (cut, None),
            None => (whole.to_owned(), first.map(|(_, x)| x)),
        };
        // a green kept over a conflict waits for develop to move, then is promoted on the run it has
        if let Some(held) = kept::standing(&own, &at) {
            if held["stands"] == d.as_str() {
                return Ok(ran);
            }
            return kept::again(t, held).map(|()| true);
        }
        // a red the cut holds, unanswered, may be mended behind it: the cut is then asked again, and is carried to the mend
        if at != s && red::held::mended(t, &tree, &own, (&d, &at))? {
            own = lines(t.common);
            (s, d) = tips(&tree)?;
            continue;
        }
        // a red known to stand at the tip is in this snapshot too: it waits for the mend
        if red::tip::stands(t, &tree, &own, &at)? {
            return Ok(ran);
        }
        ran = true;
        // the tier's lines are not held through the run's checks, which take minutes
        let nth = own.iter().filter(|l| l["event"] == "snapshot").count() + 1;
        drop(own);
        let checked = || run(t, nth, &at, &d, first.as_deref());
        let (filed, ended) = beside::run(t, way, nth, checked);
        let again = ended?;
        filed?;
        if !again && first.is_none() {
            return Ok(true);
        }
        own = lines(t.common);
        // a snapshot held for its review: nothing more is run until its reply is read
        if review::standing(&own).is_some() {
            return Ok(true);
        }
        let tree = (t.tree)("")?;
        (s, d) = tips(&tree)?;
        if s == d || ran_red(&own, &s) {
            break;
        }
    }
    *seen = None;
    Ok(true)
}

// A merge of main that stopped in conflict: its repair, the `integrate` entry `why` `main` that the merge filed, is owed through
// the tier's repair builder ([`crate::dispatch::builder::tier::owe`]), so that at `lane-dispatch=runner` its builder is started
// by the runner, as a red snapshot's is. Nothing is said where a line of the tier already names that repair, because every step
// meets the conflict again until the repair lands. Its `id` is `take-main-<main>` and no snapshot's, since the builder's marker
// and output file are named by it.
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

// `staging`'s tip as it is to be taken ([`copies::synced`]) and `develop`'s.
fn tips(tree: &Path) -> Result<(String, String), String> {
    let (s, d) = (tip_of(tree, STAGING)?, tip_of(tree, DEVELOP)?);
    Ok((copies::synced(tree, &d, s)?, d))
}

fn tip_of(tree: &Path, name: &str) -> Result<String, String> {
    branches::tip(tree, name)?.ok_or_else(|| {
        format!("{name} names no commit - make tiers-init makes the tiers' branches")
    })
}

// Steps 2 to 4 over the snapshot `s` of `develop` `d`: true where a red's ejection moved `staging`, to be run again. `nth` is its
// place among the log's snapshots; `first` is the blocking hand-in whose prefix `s` is, taken first, named on the `snapshot` line.
fn run(t: &Tier, nth: usize, s: &str, d: &str, first: Option<&str>) -> Result<bool, String> {
    let began = (t.now)();
    let id = format!("check-{nth}");
    let tree = (t.tree)(s)?;
    let changes = chain(&tree, d, s);
    let mut said = json!({"id": id, "snapshot": s, "develop": d, "changes": changes});
    if let Some(f) = first {
        said["first"] = Value::from(f);
    }
    let synced = copies::said(&tree, d, s);
    if !synced.is_empty() {
        said["synced"] = json!(synced);
    }
    line(t.common, "snapshot", &said)?;
    // at staged-to-develop its tier review is owed now, and the checks below run beside it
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
    let questions = questions::ask(&tree, &attempt, (s, d), &changes)?;
    let since = untested::since(&lines(t.common));
    let at = early::At {
        id: &id,
        s,
        d,
        tree: &tree,
        attempt: &attempt,
        since: since.as_deref(),
        began,
    };
    // the minutes before the first check (the tree brought, the chain read, a review owed, the questions), told apart from each check's own
    let setup = minutes_since(t, began);
    let held = questions.red();
    let ran = if held.is_empty() {
        early::checks(t, &at)?
    } else {
        early::Ran::held(t, &held)
    };
    let t1 = ran
        .until
        .clone()
        .unwrap_or_else(|| now_stamp(SystemTime::now()));
    let over = ran.over.unwrap_or_else(|| (t.now)());
    let minutes = ((over - began) / 6.0).round() / 10.0;
    let mut said = json!({"id": id, "snapshot": s, "code": ran.code, "red": ran.red, "reported": ran.reported, "minutes": minutes,
                "setup_minutes": setup, "checks": ran.checks, "attempt": attempt.to_string_lossy()});
    if let Some(by) = &ran.ended {
        said["ended"] = json!(by);
        said["unrun"] = json!(ran.unrun);
    }
    line(t.common, "run", &said)?;
    if !held.is_empty() {
        return questions.owe(t, (&id, s, d)).map(|()| false);
    }
    if ran.code != 0 {
        let snap = red::Snap {
            id: &id,
            s,
            d,
            tree: &tree,
            attempt: &attempt,
            span: (&t0, &t1),
            red: &ran.red,
            unrun: &ran.unrun,
            chain: &changes,
            since: since.as_deref(),
            part: None,
            nth: 0,
            from: 0,
            asked: &ran.asked,
        };
        return red::red(t, &snap);
    }
    green(
        t,
        &tree,
        (&id, s, d),
        &changes,
        (minutes, &ran.reported),
        asked,
    )
}

// A green snapshot's end (step 4), for snapshot `id` (`s`, over `develop` `d`, its chain `changes`) in `tree`: held for its
// review where one is owed and not yet green, else `develop` moved ([`moved_to`]). `asked`: its review was owed already. It ends
// a snapshot whose own checks were green, and one whose red did not come back when run again (`red/stray.rs`). Always false:
// there is nothing to run again.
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
    // the setting is read again before develop moves: a snapshot frozen before a switch to staged-to-develop owes its review now
    let asked = asked || review::owe(t, id, s, tree, changes)?;
    // green checks wait for a review not yet green, develop left where it stands
    if asked && !review::green(t.common, id) {
        return review::hold(t.common, id, s).map(|()| false);
    }
    moved_to(t, tree, (id, s, d), (minutes, reported), asked)
}

// A green snapshot's move (step 4), for snapshot `id` (`s`, over `develop` `d`) in `tree`, after its checks or after the tier
// review it was held for (`reviewed`: the `moved` line's `review` names it). The `moved` line also names its run's `minutes` and
// `reported` checks. Always false: there is nothing to run again.
//
// # Errors
//
// `develop` moved by another writer, a line that could not be written, or the direct route's own.
fn moved_to(
    t: &Tier,
    tree: &Path,
    (id, s, d): (&str, &str, &str),
    (minutes, reported): (f64, &[String]),
    reviewed: bool,
) -> Result<bool, String> {
    // develop where it stands now: a spec-only filing may have put its lines there while the snapshot ran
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
            untested::owe(t, id, &to)?;
            (t.refresh)(t.common);
            direct::after(t, tree, id, d, &to)?;
            // PROCESS: TASK_TICK_BRANCH.promotion_ticks_nothing
            // the promotion's line, no tick (`promoted.rs`)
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

// One check run and timed: `target` run by the tier's `make` in `tree` into `attempt`. It gives the exit and the entry a `run`
// line's `checks` names the check by: the target, its exit, its minutes to the hundredth and, where there are any, how many of its
// commands were `left` to validation, with the `rust test` command among them (`untested.rs`). Every check is timed, a green one too, so that a rise in the promotion's time can be placed on
// a check.
pub(crate) fn timed(t: &Tier, tree: &Path, target: &str, attempt: &Path) -> (i32, Value) {
    let (exit, said, _) = timed_by(target, attempt, &|| {
        let began = (t.now)();
        let exit = waited(t, tree, target, attempt);
        (exit, minutes_since(t, began))
    });
    (exit, said)
}

// [`timed`] over `run`, which makes `target` and gives its exit and its minutes: the exit, the entry, and what the run wrote to `attempt`.
pub(crate) fn timed_by(
    target: &str,
    attempt: &Path,
    run: &dyn Fn() -> (i32, f64),
) -> (i32, Value, String) {
    let before = std::fs::metadata(attempt).map_or(0, |m| m.len());
    let (exit, minutes) = run();
    let mut said = json!({"target": target, "code": exit, "minutes": minutes});
    let output = untested::output(attempt, usize::try_from(before).unwrap_or(0));
    let left = output.lines().filter(|l| l.contains(untested::LEFT));
    let left = left.count();
    if left > 0 {
        said["left"] = json!(left);
    }
    if let Some(command) = untested::command(&output) {
        said[untested::UNTESTED] = json!(command);
    }
    (exit, said, output)
}

// `target` run by the tier's `make`, the runner's memory given back first: it waits minutes here and, unlike the lane's runner, has
// no sweep that reads the logs meanwhile, so the rows it keeps parsed are dropped and their pages returned.
pub(crate) fn waited(t: &Tier, tree: &Path, target: &str, attempt: &Path) -> i32 {
    karo_lane::lane_log::tail::release(t.common);
    karo_os::arena::settle();
    unrefused(t.common, target, attempt, &|| {
        (t.make)(tree, target, attempt)
    })
}

// The minutes from `began` to the tier's clock now, to the hundredth.
pub(crate) fn minutes_since(t: &Tier, began: f64) -> f64 {
    (((t.now)() - began) / 0.6).round() / 100.0
}

// The production check run (the module's doc, step 3): `make --no-print-directory check-tier <target>` in `tree`, its standard
// streams appended to `attempt` after a header line, the caller's make and session variables removed (`crate::ask::STRIPPED`). A
// make that cannot start is -1. So is one that passes with no recipe for a word of the target: it checked nothing ([`unmade`]).
#[must_use]
pub fn make(tree: &Path, target: &str, attempt: &Path) -> i32 {
    run_make(tree, target, attempt, &|_| {})
}

// [`make`] in an ordinary compiler place: a build that nothing waits for.
#[must_use]
pub fn make_apart(tree: &Path, target: &str, attempt: &Path) -> i32 {
    let mut c = command(tree, target);
    c.env_remove(karo_gate_rustc_base::BUILD_CRITICAL);
    run_command(c, target, attempt, &|_| {})
}

// [`make`], its pid given to `began` once it runs.
fn run_make(tree: &Path, target: &str, attempt: &Path, began: &dyn Fn(u32)) -> i32 {
    run_command(command(tree, target), target, attempt, began)
}

// `c`, the check run of `target`, run as [`make`] runs it, its tree's build folder put first where the settings say. A red run that the
// external drive went away under is made again at once on the laptop's drive, what it wrote taken off `attempt`; its red Phase lines are
// left out of what a red is read from by the `drive-lost` line it leaves (`red/red_lines.rs`).
// PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red
fn run_command(
    mut c: std::process::Command,
    target: &str,
    attempt: &Path,
    began: &dyn Fn(u32),
) -> i32 {
    let tree = c.get_current_dir().unwrap_or(Path::new("")).to_path_buf();
    let (folder, said) = crate::drive::begun(&tree);
    let _ = append_to(attempt, &said);
    let before = std::fs::metadata(attempt).map_or(0, |m| m.len());
    let t0 = now_stamp(SystemTime::now());
    let exit = run_once(&mut c, target, attempt, began);
    let output = || untested::output(attempt, usize::try_from(before).unwrap_or(0));
    let red = folder.filter(|_| exit != 0);
    let Some(line) = red.and_then(|f| f.lost(&output())) else {
        return exit;
    };
    let _ = std::fs::OpenOptions::new()
        .write(true)
        .open(attempt)
        .and_then(|f| f.set_len(before));
    let _ = append_to(attempt, &line);
    if let Some(common) = karo_text::layout::common_dir(&tree) {
        let t1 = now_stamp(SystemTime::now());
        let said = json!({"tree": tree, "target": target, "t0": t0, "t1": t1, "why": line.trim(), "attempt": attempt.to_string_lossy()});
        let _ = self::line(&common, DRIVE_LOST, &said);
    }
    run_once(&mut c, target, attempt, began)
}

// The tier's line of a run made again because the external drive went away under it, over the span of the first.
const DRIVE_LOST: &str = "drive-lost";

// One run of `c`, as [`run_command`]'s.
fn run_once(
    c: &mut std::process::Command,
    target: &str,
    attempt: &Path,
    began: &dyn Fn(u32),
) -> i32 {
    let open = || {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(attempt)
    };
    // the file and its second handle, for stderr, got together, so that a clone that fails is the same -1 as an open that fails
    let Some((mut out, err)) = open().and_then(|o| o.try_clone().map(|e| (o, e))).ok() else {
        return -1;
    };
    let before = out
        .metadata()
        .map_or(0, |m| usize::try_from(m.len()).unwrap_or(0));
    let _ = writeln!(out, "== make {GOAL} {target} ==");
    c.stdout(out).stderr(err);
    let Ok(mut child) = c.spawn() else {
        return -1;
    };
    began(child.id());
    let exit = child.wait().map_or(-1, |s| s.code().unwrap_or(-1));
    if exit == 0 && unmade(attempt, before) {
        let said = format!(
            "lane: make has no recipe for {target}: nothing was checked, so this is no pass\n"
        );
        let _ = append_to(attempt, &said);
        return -1;
    }
    exit
}

// What `make` says of a word it was given and has no recipe for, a file or folder of the tree among them, before it exits 0.
const UNMADE: &str = "make: Nothing to be done for ";

// Whether the run that wrote to `attempt` from its byte `from` on was given a word that `make` has no recipe for.
fn unmade(attempt: &Path, from: usize) -> bool {
    let said = untested::output(attempt, from);
    said.lines().any(|l| l.starts_with(UNMADE))
}

// The check run's `make` in `tree`, its streams the caller's to set.
#[must_use]
pub fn command(tree: &Path, target: &str) -> std::process::Command {
    let mut c = std::process::Command::new("make");
    // each word of a target is an argument of its own: the probe of `develop` alone is `rust-test CRATE=<dir> KARO_RUST_FRESH=1`
    c.args(["--no-print-directory", GOAL])
        .args(target.split_whitespace())
        .current_dir(tree)
        .stdin(std::process::Stdio::null());
    crate::ask::no_caller_words(&mut c);
    // promotion waits on the tier's builds, so they take the critical build slot (`karo_gate_rustc`'s `slot/critical.rs`)
    c.env(karo_gate_rustc_base::BUILD_CRITICAL, "1");
    c
}

// The tools' refresh started when `develop` moves, the same look that `staging`'s own moves start, so that a tooling fix
// `develop` took does not wait for a session's next command; and the main checkout set to follow it ([`checkout::follow`]).
pub fn tools(common: &Path) {
    karo_gate_land_base::tools_look::check(common);
    checkout::follow(common);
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
    brought(common, karo_text::builder_pool::CHECK, commit)
}

// The production second tree (`asked.rs`): `builder-tree check-develop <commit>`, run so too.
//
// # Errors
//
// The pool's refusal, as it said it.
pub fn second_tree(common: &Path, commit: &str) -> Result<PathBuf, String> {
    brought(common, karo_text::builder_pool::CHECK_DEVELOP, commit)
}

// `builder-tree <verb> [<commit>]` run in process, its path.
fn brought(common: &Path, verb: &str, commit: &str) -> Result<PathBuf, String> {
    // the coordinator's tree, from which the lane runner's `coordinator_tree` asks the pool too
    let clone = &karo_text::layout::Layout::from_common(common).coordinator();
    let mut args = vec![verb.to_owned()];
    if !commit.is_empty() {
        args.push(commit.to_owned());
    }
    let said = karo_gate_task_tree::builder_tree::cli(&args, clone);
    if said.code != 0 {
        return Err(said.stderr.trim_end().to_owned());
    }
    Ok(PathBuf::from(said.stdout.trim()))
}

#[cfg(test)]
pub(crate) mod tests;
