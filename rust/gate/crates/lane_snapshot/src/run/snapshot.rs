// THE DEVELOP-TO-MAIN TIER'S SNAPSHOT BATCH (feature 464 T01; FR-012; 461 plan D22 steps 1 to 3 and its hold rule, D5 as amended):
// under the staged setting (`hand-in-base` `staged`) the lane's batch step, once no hand-in made at `origin` still waits, freezes
// `develop`'s tip D as a batch and lands it.
//
// 1. FORM. The `batch` line carries `"mode": "snapshot"`, `snapshot` D and `changes` - the hand-ins of the pool's log whose commits
//    lie between `origin/main` and D, in chain order (`git rev-list --topo-order --reverse origin/main..D`), less those `origin/main`
//    already holds, those the lane's log reads ejected (a revert on `staging` took their code out, 461 T136) and those a later hand-in
//    of their task superseded (its commit is in the snapshot too, and its tasks are the one tick). Read ONCE: a hand-in reaching
//    `develop` while the batch is open is in the next snapshot, never this one (FR-004: "not [pulling] in more things mid-landing").
//    A RESUME runs the snapshot the batch froze ([`again`]), however far `develop` moved (464 T78: lane-25 waited 78 minutes on its
//    review while develop moved about 20 times): re-formed there, it would void the review and fix-up it waited on; the stale
//    snapshot's harms are T77's - a change main already holds lands ungated, and an eject reverts only its change's own files.
//    The batch line's `review_only` (464 T28, the tier review's 0118756191) lists the INTEGRATE REPAIRS' commits in the same span
//    ([`review_only`]: a `done` line with `repair_of`, `base` `staged` and no `handed_in` - a why-main merge, a revert made by hand),
//    which the batch lands with its changes but no hand-in names: the tier review reads them, they are never ticked.
//    The CANDIDATE is the lane's tree brought to `origin/main` with D merged in - a fast-forward where D holds main (the usual case:
//    `staging` took main before D was frozen), else a merge commit - kept at `refs/l7r/batch/<id>` ([`super::BATCH_REF`]) while the
//    batch is open, deleted when it ends.
// 2. GATE AND PUSH: `make land` over the batch's features and every change's tasks, in the candidate (the run's own `land`, T101's
//    several-feature landing) - the first pass, `make done`, the push (no tick, 486 T07): the route and its lock unchanged. No change is
//    carried: the candidate holds them all, and the landing's own carry (`carry_done`) finds each done commit already held.
// 3. AFTER THE PUSH main is taken into `staging` in the lane's tree (`take_main`, plan D18), so the batch's own commits
//    flow back; the landed changes' done refs are deleted and the `landed` line and its ONE `owed` line written (`ended_batch`).
//
// THE HOLD RULE (D22, "A first-pass hold"), in order: (a) the hold is asked against the candidate - the landing is given every task
// of the snapshot, and the first pass's hold exempts a started task the landing itself ticks (`l7r_records::features::holding_for`), so
// a task the row waits for that is in the snapshot, ahead of the held change or behind it, satisfies it with no step of the lane's;
// (b) a hold that still stands HOLDS OUT ONLY THE CHANGES IT NAMES AND THOSE BUILT ON THEM (468 T176 for a task's or a filing's,
// T164's ordering wait gone with 486 T20, [`out`]): the candidate is formed again from the chain before them - each later
// change whose pick stops without them is built on them, the batch's own reverts and fix-up taken again - and the rest run in
// the same batch (a `held-out` line); the held changes stay on `staging` for the next snapshot, and the batch's end says them
// once. Until T176 a task's or a
// filing's hold CUT the batch at the first-parent commit ahead of its first held change (a `snapshot` line), so one hold kept every
// change after it in develop's chain off main: over 2026-11-28 to 12-05, 74 of 146 batches landed nothing. (c) where every change is
// held or built on a held one, THE BATCH ENDS with nothing landed - its `landed` line carrying the `hold` (`rows`, `held`,
// `snapshot`, `since`, `at`) - and ONE `owed` line a hold: the first batch a hold ends writes it, every later one the same hold ends
// writes none. The next snapshot forms as soon as `develop` moves, or, while it stands, after [`HOLD_RECHECK_S`] - the first pass is
// the one reader of whether the row still refuses. A hold that has ended batches for longer than [`HOLD_WAIT_S`] files ONE
// `integrate` repair entry, `why` `hold`, naming the held change, the rows and the commands they name (its `batch` `hold-<the first
// batch it ended>`, so the writer files it once), and the coordinator's one line - no `eject` line: the held change failed nothing
// and stays in the chain.
//
// A DEVELOP AHEAD OF MAIN BY FILINGS ALONE (464 T159, [`filings`]): a snapshot holding no change - only `make file-staged` commits,
// take-main merges and session entries - is a FILINGS batch, main fast-forwarded to it with no gate and no tier review, so the runner
// never idles with such a develop ahead of main; one holding engine code or an integrate repair with no change is a batch of its own,
// reviewed and gated ([`alone`], 464 T163).
//
// ORIGIN BATCHES FIRST: a hand-in whose `done` line names a base other than `staged` (or none, a hand-in from before 461 T133) is
// landed by the `origin` setting's batch, which the step forms first ([`at_origin`]); a build half's (`start`, kept off `staging`) is
// neither's - its closing half's hand-in supersedes it.
//
// A STOPPING FINDING ON A SPENT FIX-UP'S OWN COMMIT (468 T157, [`spent`]): the batch ends, nothing landed or ejected, its fix-up
// carried onto `staging`, the findings filed as ONE integrate repair `why` `spent`, and no snapshot batch forms until that repair's
// commit is on `develop` - the round arbiter's `ask:468-lane-169-stopped`, done by the runner.
//
// A RED (464 T02, [`red`]): a red only in what one pass fixes waits for T120's ONE fix-up builder on the candidate's ref; any other
// placed red, a first-pass row naming a change and the change a bisection by prefix finds are ejected by a revert made on the
// candidate AND on `staging`'s tip; a push that fails twice, and a candidate whose merge of main does not end clean, are ONE
// `integrate` entry each and the batch's end - the unmerged one quiet, no batch formed, until `develop` or `origin/main` moves (T11),
// (a hold's cut whose prefix did not merge waited for the hold's recheck, T29, until 468 T176 held a hold's changes out instead).

use std::collections::BTreeMap;
use std::path::Path;

use l7r_base::builder_pool::Base;
use l7r_gate_land_base::branches::{self, short, DEVELOP};
use l7r_gate_land_carry::take_main::take_main;
use serde_json::{json, Value};

use super::{bring, ended_batch, fixup, git, land, named, outrun, spec_of, Asked, Attempt, Lane};

mod alone;
mod asked;
mod claims_owed;
mod filings;
mod out;
pub use claims_owed::held as claims_held;
// the hold's recheck, `l7r_gate_lane_batch`'s, whose run reads it too (499 T99)
pub(crate) use crate::run::snapshot_base::HOLD_RECHECK_S;
pub use out::{hold_out, HeldOut};
mod pending;
mod recheck;
pub(crate) mod red;
pub(crate) mod review;
mod rows_again;
pub(crate) mod spent;
mod stalled;
use crate::lines::{MODE, REVIEW_ONLY};
use crate::log::{self, Batch, HandIn};
use crate::{batch, repairs};

// The seconds a hold may end batches before it is ONE `integrate` entry, `why` `hold` (D22: 3600 s, a GUESS knob - FR-005's kind of
// bound, so a held chain is never silent).
pub const HOLD_WAIT_S: f64 = 3600.0;
// The `batch` line's field of a filings batch: the commits it fast-forwards onto main (464 T159).
pub const FILINGS: &str = "filings";
// The `batch` line's field of a batch formed from develop's own commits, with no hand-in (464 T163, [`alone`]).
pub const ALONE: &str = "alone";
// The `why` of a hold's `integrate` entry.
pub const WHY_HOLD: &str = "hold";

// Whether the switch record, read in the coordinator's tree (`Layout::switch_home`), sets the staged hand-in base: the lane is then
// the develop-to-main tier. A record that cannot be read is the step's refusal, never `origin` (477 T176: one the layout moved
// past the runner's build batched staged hand-ins one at a time as `origin` ones).
pub(super) fn staged(common: &Path) -> Result<bool, String> {
    l7r_lane::tiers::hand_in_base(common).map(|b| b == Base::Staged)
}

// Each hand-in's base, by commit, as its `done` line names it (461 T133's `base`; none on a line from before it).
pub(super) fn bases(common: &Path) -> BTreeMap<String, String> {
    crate::log::pool(common)
        .iter()
        .filter(|l| l["event"] == "done" && l["handed_in"] == true)
        .filter_map(|l| {
            let base = l["base"].as_str().unwrap_or_default();
            Some((l["commit"].as_str()?.to_owned(), base.to_owned()))
        })
        .collect()
}

// Those of `hand_ins` the lane lands as `origin` batches, by each one's base in `bases` ([`bases`]): under the staged setting
// those made at `origin` (or `clone`, or before the base was written), the rest waiting for develop's snapshot; under the `origin`
// setting every one, a hand-in made onto `staging` before the switch back too (461 plan D24's way-back row; 491 T15 took the
// setting in, from the step's reader).
pub(super) fn at_origin(
    staged: bool,
    hand_ins: &[HandIn],
    bases: &BTreeMap<String, String>,
) -> Vec<HandIn> {
    if !staged {
        return hand_ins.to_vec();
    }
    hand_ins
        .iter()
        .filter(|h| {
            !matches!(
                bases.get(&h.commit).map(String::as_str),
                Some("staged" | "start")
            )
        })
        .cloned()
        .collect()
}

// Whether `b` is a snapshot batch: its `batch` line's `mode`.
pub(super) fn is_snapshot(b: &Batch) -> bool {
    b.lines.first().is_some_and(|x| x["mode"] == MODE)
}

// `git rev-list <args>` in `dir`, one commit a line.
fn rev_list(dir: &Path, args: &[&str]) -> Vec<String> {
    let mut all = vec!["rev-list"];
    all.extend(args);
    git(dir, &all).1.lines().map(str::to_owned).collect()
}

fn holds(dir: &Path, tip: &str, sha: &str) -> bool {
    git(dir, &["merge-base", "--is-ancestor", sha, tip]).0 == Some(0)
}

// The snapshot's changes (the module's doc, step 1): `hand_ins` between `origin/main` and `d` in chain order, less those `on_main`,
// ejected by `lane` or superseded among `all`.
fn of_snapshot(
    dir: &Path,
    d: &str,
    hand_ins: &[HandIn],
    all: &[HandIn],
    on_main: &std::collections::BTreeSet<String>,
    lane: &[Value],
) -> Vec<HandIn> {
    let chain = rev_list(
        dir,
        &["--topo-order", "--reverse", &format!("origin/main..{d}")],
    );
    let commits = hand_ins.iter().map(|h| h.commit.clone()).collect();
    let kept = l7r_lane::lane_log::less_ejected(commits, lane);
    let mut out: Vec<(usize, HandIn)> = hand_ins
        .iter()
        .filter(|h| kept.contains(&h.commit) && !on_main.contains(&h.commit))
        .filter(|h| !log::superseded(h, all))
        .filter_map(|h| Some((chain.iter().position(|c| *c == h.commit)?, h.clone())))
        .collect();
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, h)| h).collect()
}

// THE REVIEW-ONLY CHANGES (the module's doc, step 1): the commits between `origin/main` and `d`, in chain order, that an integrate
// repair's hand-in kept (`Found::integrated`'s `done` line: `repair_of`, `base` `staged`, no `handed_in`) - read in the review's
// bundle, never ticked. WHY: such a hand-in asks no first pass (`hand_in::integrate` step 4) on the ground that this review reads its
// Decisions list, and with no `handed_in` it is no change of the batch.
fn review_only(common: &Path, dir: &Path, d: &str) -> Vec<String> {
    let integrated: Vec<String> = crate::log::pool(common)
        .iter()
        .filter(|l| l["event"] == "done" && l["handed_in"] != true && l["base"] == "staged")
        .filter(|l| l["repair_of"].is_string())
        .filter_map(|l| l["commit"].as_str().map(str::to_owned))
        .collect();
    if integrated.is_empty() {
        return Vec::new();
    }
    let chain = rev_list(
        dir,
        &["--topo-order", "--reverse", &format!("origin/main..{d}")],
    );
    chain
        .into_iter()
        .filter(|c| integrated.contains(c))
        .collect()
}

// The `hold` of the last snapshot batch's `landed` line, where a hold ended it.
fn last_hold(lane: &[Value]) -> Option<&Value> {
    let last = lane
        .iter()
        .rev()
        .find(|l| l["event"] == "landed" && l["batch"].is_string())?;
    last.get("hold").filter(|h| h.is_object())
}

// THE QUIET RULE (the module's doc, (c)): the last batch a hold ended froze `d` and asked its row under [`HOLD_RECHECK_S`] ago; or
// `d` was found not to merge clean with `origin/main` as it stands (its `integrate` entry `main-<d>-<main>` filed, [`red::unmerged`]),
// which waits with no recheck until either tip moves (464 T11); or a red `origin/main` brought alone (477 T30, `red::base_red`) whose
// repair `main-<main>` is open - a red's, not a taking's of that main (477 T318) - which waits until it is answered or main moves: the merge reads only the two tips, so a second asks nothing new (a
// hold's cut, whose prefix's merge 464 T29 rechecked here, is gone: 468 T176 holds a hold's changes out instead); or a red
// `staging`'s tip no longer has ended a batch frozen at `d` (465 T20, [`recheck::waits`]): `develop` moves on to the fix. The rule
// that holds, said as the step's decline (477 T314); none where none does.
fn quiet(l: &Lane, lane: &[Value], d: &str) -> Option<String> {
    let at = short(d);
    let held = last_hold(lane).is_some_and(|h| {
        h["snapshot"] == d && (l.now)() - h["at"].as_f64().unwrap_or(0.0) < HOLD_RECHECK_S
    });
    if held {
        return Some(format!("a hold ended the last snapshot, develop {at}; its row is asked again {HOLD_RECHECK_S} s on, or once develop moves (464 T07)"));
    }
    if recheck::waits(lane, d) {
        return Some(format!("a re-check ended the batch frozen at develop {at}: develop moves on to the fix (465 T20)"));
    }
    if super::unowned::waits(lane, d) {
        return Some(format!("a first-pass row on files no change holds ended the batch frozen at develop {at}: develop moves on to its answer (468 T11)"));
    }
    // 468 T157: a spent fix-up's stopping findings' repair not yet on develop
    if spent::waits(l.common, &l.coordinator_tree(), (lane, spent::EVENT), d) {
        return Some(format!(
            "a spent fix-up's findings' repair is not yet on develop {at} (468 T157)"
        ));
    }
    // 499 T34: the one repair of a red that named no unit, on the whole candidate, not yet on develop
    if spent::waits(l.common, &l.coordinator_tree(), (lane, red::WHOLE), d) {
        return Some(format!("the repair of a red that named no unit is not yet on develop {at}: its batch was not bisected (499 T34)"));
    }
    let main = git(
        &l.coordinator_tree(),
        &["rev-parse", "-q", "--verify", "origin/main"],
    )
    .1;
    main_waits(l.common, d, main.trim())
}

// [`quiet`]'s waits on a repair over `origin/main`'s tip `main`.
fn main_waits(common: &Path, d: &str, main: &str) -> Option<String> {
    let at = short(d);
    let key = red::unmerged_key(d, main);
    if repairs::read(common)
        .iter()
        .any(|e| e["batch"] == key.as_str())
    {
        return Some(format!("develop {at} does not merge clean with origin/main {}: its integrate entry waits until either tip moves (464 T11)", short(main)));
    }
    // 477 T30: a red the base brings (`red::base_red`) waits while its repair, keyed by main's tip, is open. 477 T318: a taking of
    // that tip stopped in conflict, which `land`'s `take_main` keys the same (`main-<main>`), is told apart by the `main` its
    // take-main line gives it (a red's repair has none) and holds nothing here: `main_in_flight` (468 T136, T150) holds a `d` that
    // does not merge clean with main, and one that does forms at once (r430 held the step 13.4 min on 2026-12-09 so)
    let base = format!("main-{main}");
    l7r_queue::builder_queue::repairs::open(common)
        .iter()
        .find(|r| r.batch == base && r.main.is_empty())
        .map(|r| format!("repair {} on origin/main {} is open: no batch forms over that tip of main until it is answered or main moves (477 T30)", r.id, short(main)))
}

// A TAKE-MAIN IN FLIGHT (468 T136): `staging` holds `origin/main` (step 3's take-main merged it), `develop`'s tip `d` does not yet -
// the correctness tier has not moved it there - and `d` does not merge clean with main, so no batch forms: its candidate would meet
// the conflict the take-main already settled and file a repair the tier then settles by itself (lane-138 r189, lane-140 r192,
// lane-141 r193 on 2026-12-03, each a dead batch and a wake). The step forms the batch once `develop` moves past the taken main. A `d`
// that merges clean still forms at once, as before (the batch after a landing is not held for the tier). Read from the tips alone, not
// the log's `take-main` lines, the easier route: a take-main that could not be made leaves `staging` without main, and the merge's
// own repair stands.
//
// 468 T150: the same while the correctness tier's TAKING of that main stopped in conflict and its repair is open (`staging` without
// main, the repair's `main` this tip): `d`'s merge meets the conflict the repair is settling, and the batch filed an integrate repair
// behind it (2026-12-04 lane-154's r205 behind r204). The open repairs are read only once `d` is found not to merge clean. 477 T136:
// a taking of an earlier tip of main open holds it too - main moved before the tier took it again (r337 open, r339 filed 24 s
// before the tier's r340 for the new tip).
fn main_in_flight(common: &Path, coordinator: &Path, d: &str) -> Option<String> {
    let main = git(
        coordinator,
        &["rev-parse", "-q", "--verify", branches::MAIN],
    )
    .1;
    let main = main.trim();
    let clean = || {
        let args = ["merge-tree", "--write-tree", "--no-messages", d, main];
        git(coordinator, &args).0 == Some(0)
    };
    let staged = || holds(coordinator, branches::STAGING, main);
    let held = main.is_empty() || holds(coordinator, d, main);
    // the decline said (477 T314): 2026-12-09 14:35Z-15:15Z this held the step 40 minutes with no line
    in_flight(held, clean, staged, || taking(common)).then(|| format!("a taking of origin/main {} is in flight: develop {} does not hold it and does not merge clean with it - the batch forms once the correctness tier moves develop past it (468 T136, T150)", short(main), short(d)))
}

// [`main_in_flight`]'s rule, each reading asked only where those before it leave it open: develop does not hold main (`held`) nor merge
// `clean` with it, and `staging` holds it or a `taking` of main is open.
fn in_flight(
    held: bool,
    clean: impl FnOnce() -> bool,
    staged: impl FnOnce() -> bool,
    taking: impl FnOnce() -> bool,
) -> bool {
    !held && !clean() && (staged() || taking())
}

// 477 T136: whether a taking of ANY tip of main is open (r337, main since moved): the tier takes the new tip next, so r339 was filed
// behind it.
fn taking(common: &Path) -> bool {
    l7r_queue::builder_queue::repairs::open(common)
        .iter()
        .any(|r| !r.main.is_empty() && r.snapshot.is_empty())
}

// No `develop` tip to snapshot: no batch ran, and where hand-ins wait the decline is said (477 T314).
fn no_tip(hand_ins: &[HandIn], asked: &mut Asked) -> bool {
    if !hand_ins.is_empty() {
        asked.decline("develop has no tip to snapshot (464 T01)");
    }
    false
}

// THE STEP under the staged setting, the tree's lock the caller's (`super::step`): `develop`'s snapshot formed and run where it holds
// a change for main (the module's doc); true where a batch ran.
//
// # Errors
//
// `develop` unreadable, the run's own, or a line that could not be written.
pub(super) fn step(
    l: &Lane,
    (hand_ins, all, on_main): (&[HandIn], &[HandIn], &std::collections::BTreeSet<String>),
    lane: &[Value],
    asked: &mut Asked,
) -> Result<bool, String> {
    red::hand_ins_built_on(l.common)?;
    let coordinator = l.coordinator_tree();
    let Some(d) = branches::tip(&coordinator, DEVELOP)? else {
        return Ok(no_tip(hand_ins, asked));
    };
    let changes = of_snapshot(&coordinator, &d, hand_ins, all, on_main, lane);
    // NO CHANGE FOR MAIN (464 T159, [`filings`]): a develop ahead of main by filings alone is fast-forwarded onto it
    if changes.is_empty() {
        return filings::step(l, &d, lane, asked.current);
    }
    if let Some(why) = quiet(l, lane, &d) {
        asked.decline(why);
        return Ok(false);
    }
    // 477 T476: a taking in flight past the bound with no open repair naming it is filed and said ([`stalled`])
    if let Some(why) = main_in_flight(l.common, &coordinator, &d) {
        stalled::step(l, &coordinator, &d, &why)?;
        asked.decline(why);
        return Ok(false);
    }
    let id = batch::next_id(lane);
    if outrun(l, &id, asked.current)? {
        asked.decline(super::MOVED);
        return Ok(false);
    }
    // 494 T74: the check that ended the last batch on files no change holds, asked of this tip before a batch forms on it
    if let Some(why) = super::unowned::answered::waits(l, lane, &d, &changes)? {
        asked.decline(why);
        return Ok(false);
    }
    let shas: Vec<&str> = changes.iter().map(|h| h.commit.as_str()).collect();
    let mut entry = json!({"batch": id, "mode": MODE, "snapshot": d, "changes": shas});
    let review = review_only(l.common, &coordinator, &d);
    if !review.is_empty() {
        entry[REVIEW_ONLY] = json!(review);
    }
    l.append("batch", &entry)?;
    run(l, &id, &d, &changes)?;
    Ok(true)
}

// RECOVERY's run of an open snapshot batch `b` (`super::again`): its `remaining` changes the tip it last froze holds (the `batch`
// line's, or its last cut's), run again as a new attempt.
//
// # Errors
//
// A remaining change no hand-in of the pool's log names, or the run's own.
pub fn again(l: &Lane, b: &Batch, remaining: &[String]) -> Result<(), String> {
    // a batch formed from develop's own commits (464 T163): its changes none, it runs its own steps over the tip it froze
    if b.lines.first().is_some_and(|x| x[ALONE] == true) {
        let d = b.lines[0]["snapshot"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        return alone::run(l, &b.id, &d);
    }
    let d = b
        .lines
        .iter()
        .rev()
        .find(|x| x["event"] == "snapshot" || x["event"] == "batch")
        .and_then(|x| x["snapshot"].as_str())
        .unwrap_or_default()
        .to_owned();
    let all = super::all_hand_ins(l.common);
    let coordinator = l.coordinator_tree();
    let changes: Vec<HandIn> = remaining
        .iter()
        .filter_map(|c| all.iter().find(|h| log::names(&h.commit, c)).cloned())
        .filter(|h| holds(&coordinator, &d, &h.commit))
        .collect();
    run(l, &b.id, &d, &changes)
}

// The hold that held changes out of a batch or ended it: its rows, the commands they name, the changes it held and its attempt file.
#[derive(Debug, PartialEq)]
struct Held {
    rows: Vec<String>,
    commands: Vec<String>,
    changes: Vec<HandIn>,
    attempt: String,
}

// A fix-up the rebuilt candidate could not take again (`dropped`): dropped on the log and its review voided (lane-127's review
// f187, as a cut's), whether a red or an asked ejection (477 T146) rebuilt it.
fn drop_fixup(l: &Lane, id: &str, fix: &mut fixup::Fix, dropped: bool) -> Result<(), String> {
    if dropped {
        review::dropped(l, id, fix.commit.as_deref())?;
        fix.drop_off(l, id)?;
    }
    Ok(())
}

// Steps 1 to 3 over the snapshot `d` of batch `id`'s `changes`, each attempt on the candidate as its ref stands (formed at `d` where
// it has none); a hold holds its changes out (b) or ends it (c); a red is read by [`red`] (464 T02).
#[expect(
    clippy::too_many_lines,
    reason = "the batch's one loop: each attempt's outcome read in place, its state carried round (464 T02, T10, T12)"
)]
fn run(l: &Lane, id: &str, d: &str, changes: &[HandIn]) -> Result<(), String> {
    let earlier = log::batches(&log::read(l.common))
        .into_iter()
        .rev()
        .find(|x| x.id == id)
        .map_or(Vec::new(), |x| x.lines);
    let mut runs = earlier.iter().filter(|x| x["event"] == "run").count();
    let mut push_failures = earlier
        .iter()
        .filter(|x| x["event"] == "push" && x["failed"] == true)
        .count();
    let mut fix = fixup::Fix::read(l, id);
    // the commit recorded as it arrives, the candidate holding it, so a later run reads it after a revert or a hold-out moves the ref (464 T21)
    fix.on_candidate(l, id)?;
    let (mut todo, d, mut hold) = (changes.to_vec(), d.to_owned(), None::<Held>);
    let mut landed: Vec<String> = Vec::new();
    let (mut said, mut unowned): (Option<String>, bool) = (None, false);
    // the stopping findings a spent fix-up left that no ejection takes out (468 T157, [`spent`]): the batch's end files them
    let mut stuck: Option<Vec<(String, l7r_gate_reviews::reviews::tier_review::Class)>> = None;
    let mut tree = l.coordinator_tree();
    // the attempt before this turn was refused, its changes ejected or held out: its rows are asked again before the next (501 T15)
    let mut refused = false;
    while !todo.is_empty() {
        tree = bring(l, id)?;
        // ALREADY ON MAIN (464 T77): a change `origin/main` holds by now - main moved by another route while the batch was open, as
        // lane-25's 28 changes reached it by the GM's direct route before its run - is landed with no gate, as the origin batch reads
        // it (`super::run`'s `landed_on`); a batch whose every change is so ends at once, never gated, so it ejects nothing
        let on_main = log::landed_on(&tree, "HEAD", &todo, &log::read(l.common));
        if !on_main.is_empty() {
            landed.extend(
                todo.iter()
                    .map(|h| h.commit.clone())
                    .filter(|c| on_main.contains(c)),
            );
            todo.retain(|h| !on_main.contains(&h.commit));
            if todo.is_empty() {
                break;
            }
        }
        if let Some(line) = candidate(l, id, &tree, &d, &todo)? {
            said = Some(line);
            break;
        }
        let set: Vec<&HandIn> = todo.iter().collect();
        let s = red::Snap {
            id,
            d: &d,
            tree: &tree,
        };
        // A CHANGE ASKED EJECTED BY HAND (477 T146, [`asked`]): ejected before the gate, the candidate formed again without it
        if let Some(out) = asked::eject(l, &s, &set)? {
            drop_fixup(l, id, &mut fix, out.dropped)?;
            todo.retain(|h| !out.gone.contains(&h.commit));
            continue;
        }
        // A TICK A FIX PENDING ELSEWHERE HOLDS (477 T196, [`pending`]), A CLAIM STILL OWED (497 T59, [`claims_owed`]): held out
        // before the gate, as a first-pass filing hold is
        if let Some((waiting, new)) = before_gate(l, id, &tree, &set)? {
            held_out(
                l,
                id,
                &tree,
                (&mut todo, &mut fix, &mut hold),
                &waiting,
                new,
            )?;
            continue;
        }
        // EVERY CHANGE A REFUSAL NAMES GOES IN ONE ATTEMPT (501 T15, [`rows_again`]): the ones just taken out bring to light too
        if std::mem::take(&mut refused) {
            match rows_again::eject(l, &s, &set, runs)? {
                rows_again::Again::Clear => {}
                rows_again::Again::Ejected(out) => {
                    drop_fixup(l, id, &mut fix, out.dropped)?;
                    todo.retain(|h| !out.gone.contains(&h.commit));
                    refused = true;
                    continue;
                }
                rows_again::Again::Waits(waiting, new) => {
                    let batch = (&mut todo, &mut fix, &mut hold);
                    held_out(l, id, &tree, batch, &waiting, new)?;
                    refused = true;
                    continue;
                }
            }
        }
        // THE TIER REVIEW (464 T09, [`review`]): owed holds the batch open before its gate; red is a red of the gate's kind
        let attempt = match review::ask(l, &s, &set, &fix, runs + 1)? {
            review::Ask::Owed => return Ok(()),
            review::Ask::Spent(found) => {
                stuck = Some(found);
                break;
            }
            review::Ask::Land(took) => {
                runs += 1;
                land(l, id, &tree, &set, (runs, false), took)?
            }
            review::Ask::Red(r) => {
                runs += 1;
                *r
            }
        };
        let out = match attempt {
            // the ledger row's refusal before the push (461 T117, `again`): the candidate formed again on main taken anew; a gate
            // the tree's lock refused, its holder waited out (464 T88): the candidate formed again and run
            Attempt::Again | Attempt::Waited => continue,
            Attempt::Pushed => red::Out {
                landed: todo.iter().map(|h| h.commit.clone()).collect(),
                ..red::Out::default()
            },
            Attempt::PushFailed { line, attempt } => {
                push_failures += 1;
                if push_failures < 2 {
                    continue;
                }
                red::Out {
                    end: Some(red::push_failed(l, &s, &set, &line, &attempt)?),
                    ..red::Out::default()
                }
            }
            // A HOLD HOLDS OUT ONLY ITS CHANGES AND THOSE BUILT ON THEM (468 T164, T176, [`out`]): a task's or a filing's
            // alike - the rest run again, in this batch
            Attempt::Held {
                waiting,
                rows,
                commands,
                attempt,
            } => {
                let new = Held {
                    rows,
                    commands,
                    changes: Vec::new(),
                    attempt,
                };
                refused = true;
                held_out(
                    l,
                    id,
                    &tree,
                    (&mut todo, &mut fix, &mut hold),
                    &waiting,
                    new,
                )?;
                continue;
            }
            Attempt::Refused(r, named) => {
                refused = true;
                red::placed(l, &s, &set, &r, &named, super::REFUSAL)?
            }
            // A ROW ON FILES NO CHANGE HOLDS (468 T11, `unowned`): the batch ends, to re-form on develop's next snapshot
            Attempt::Unowned(line) => {
                (said, unowned) = (line, true);
                break;
            }
            // A RED (464 T02, [`red::step`]): the red step's seam, its order the run's own (491 T03)
            Attempt::Red(r) => {
                let run = red::step::Run {
                    fix: &mut fix,
                    runs: &mut runs,
                };
                match red::step::red(l, &s, &set, r, run)? {
                    red::step::Fin::Again => continue,
                    red::step::Fin::Wait => return Ok(()),
                    red::step::Fin::Said(line) => {
                        said = Some(line);
                        break;
                    }
                    red::step::Fin::Out(out) => out,
                }
            }
        };
        drop_fixup(l, id, &mut fix, out.dropped)?;
        landed.extend(out.landed.iter().cloned());
        todo.retain(|h| !out.landed.contains(&h.commit) && !out.gone.contains(&h.commit));
        if out.end.is_some() {
            said = out.end;
            break;
        }
    }
    if !landed.is_empty() {
        let _ = git(&tree, &["reset", "-q", "--hard"]);
        after_push(l, id, &tree)?;
    }
    fixup::ended(l, id);
    if let Some(found) = &stuck {
        said = Some(spent::filed(l, id, (&d, &tree), changes, found)?);
    }
    match hold {
        Some(h) if landed.is_empty() && said.is_none() && !unowned => {
            ended_by_hold(l, id, &d, &tree, &h, runs)
        }
        // the same files refusing again: its `landed` line alone (468 T11)
        _ if unowned && said.is_none() && landed.is_empty() => {
            super::unowned::quiet_end(l, id, runs)
        }
        _ => {
            ended_batch(l, id, changes, &landed, said, runs, None)?;
            // the changes a hold-out left, said once (468 T164)
            hold.map_or(Ok(()), |h| {
                let line = out::said(
                    (id, !landed.is_empty()),
                    &h.changes,
                    &h.rows,
                    &land_said(&h.commands),
                    &h.attempt,
                );
                l.append("owed", &json!({"batch": id, "line": line}))
            })
        }
    }
}

// The changes of `todo` at `waiting` held out of batch `id`'s candidate in `tree` with those built on them (468 T164, T176,
// [`out`]), `new` the hold's rows, commands and attempt, folded into `hold`: the held changes first, then those built on them, so a
// hold that ends the batch names its first held change.
fn held_out(
    l: &Lane,
    id: &str,
    tree: &Path,
    (todo, fix, hold): (&mut Vec<HandIn>, &mut fixup::Fix, &mut Option<Held>),
    waiting: &[usize],
    new: Held,
) -> Result<(), String> {
    let stopped: Vec<String> = waiting.iter().map(|&i| todo[i].commit.clone()).collect();
    let made = out::hold_out(l, id, tree, &stopped, fix.commit.as_deref())?;
    // a fix-up the candidate formed again could not take even hunk by hunk: dropped and its review voided (464 T21, T28)
    if made.dropped {
        review::dropped(l, id, fix.commit.as_deref())?;
        fix.drop_off(l, id)?;
    }
    left_out(todo, hold, &stopped, &made.built_on, new);
    Ok(())
}

// The changes at `stopped` and those `built_on` them taken out of `todo` and folded into `hold`, whose rows, commands and attempt are
// `new`'s: the held changes first.
fn left_out(
    todo: &mut Vec<HandIn>,
    hold: &mut Option<Held>,
    stopped: &[String],
    built_on: &[String],
    new: Held,
) {
    let (waits, rest): (Vec<HandIn>, Vec<HandIn>) =
        todo.drain(..).partition(|h| stopped.contains(&h.commit));
    let (built, kept): (Vec<HandIn>, Vec<HandIn>) =
        rest.into_iter().partition(|h| built_on.contains(&h.commit));
    *todo = kept;
    let mut changes = hold.take().map_or(Vec::new(), |h| h.changes);
    changes.extend(waits.into_iter().chain(built));
    *hold = Some(Held { changes, ..new });
}

// The changes of batch `id`'s `set` held out before its gate, by their indices, and their hold: a tick a fix pending elsewhere holds
// ([`pending::held`]) first, else a claim still owed ([`claims_owed::held`]); none where neither holds one.
fn before_gate(
    l: &Lane,
    id: &str,
    tree: &Path,
    set: &[&HandIn],
) -> Result<Option<(Vec<usize>, Held)>, String> {
    let (waits, kind, commands) = match pending::held(tree, set) {
        w if !w.is_empty() => (w, "pending", Vec::new()),
        _ => (
            claims_owed::held(tree, set),
            "claims",
            claims_owed::COMMANDS.map(str::to_owned).to_vec(),
        ),
    };
    if waits.is_empty() {
        return Ok(None);
    }
    let new = pre_gate_hold(l, id, &waits, kind, commands)?;
    Ok(Some((waits.iter().map(|(i, _)| *i).collect(), new)))
}

// The hold `waits` make before batch `id`'s gate: their rows, the `commands` that clear them (none for a pending fix, which lands
// with its task's batch; the claims round's for an owed claim), and an attempt file of its own holding the rows,
// `<id>.<kind>-<k>.log`, the k-th such of the batch.
fn pre_gate_hold(
    l: &Lane,
    id: &str,
    waits: &[(usize, String)],
    kind: &str,
    commands: Vec<String>,
) -> Result<Held, String> {
    let rows: Vec<String> = waits.iter().map(|(_, r)| r.clone()).collect();
    let dir = l.common.join(log::DIR).join(super::ATTEMPTS);
    let k = (1..=usize::MAX)
        .find(|k| !dir.join(format!("{id}.{kind}-{k}.log")).exists())
        .unwrap_or(1);
    let attempt = dir.join(format!("{id}.{kind}-{k}.log"));
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&attempt, rows.join("\n") + "\n"))
        .map_err(|e| format!("lane: {}: {e}", attempt.display()))?;
    Ok(Held {
        rows,
        commands,
        changes: Vec::new(),
        attempt: attempt.to_string_lossy().into_owned(),
    })
}

// A hold's commands as an owed line carries them: ` (<each>; ...)`, nothing where it has none.
fn land_said(commands: &[String]) -> String {
    if commands.is_empty() {
        String::new()
    } else {
        format!(" ({})", commands.join("; "))
    }
}

// THE CANDIDATE (step 1): the lane's `tree`, at `origin/main`, brought to the batch's ref where it stands, else to `d` - a checkout
// where that tip holds main, else main merged into it, its first parent the tip, so the batch's chain stays its first-parent line
// (464 T02: a bisection reads it) - and the ref moved there. A merge that does not end clean is ONE `integrate` entry `why` `main`:
// the batch's end line, returned.
fn candidate(
    l: &Lane,
    id: &str,
    tree: &Path,
    d: &str,
    todo: &[HandIn],
) -> Result<Option<String>, String> {
    let name = red::ref_of(id);
    let at = git(l.common, &["rev-parse", "--verify", "-q", &name]).1;
    let tip = if at.trim().is_empty() { d } else { at.trim() };
    if !red::onto_main(tree, tip) {
        let _ = git(tree, &["checkout", "-q", "--detach", "origin/main"]);
        return red::unmerged(l, id, tree, d, todo).map(Some);
    }
    let head = git(tree, &["rev-parse", "HEAD"]).1;
    let _ = git(l.common, &["update-ref", &name, head.trim()]);
    Ok(None)
}

// Step 3's taking of main into `staging`, in the lane's `tree` after its push: a taking that cannot be made is said on an `owed`
// line of its own - the batch has landed, and the correctness tier's next step takes main again (a conflict files its own repair).
fn after_push(l: &Lane, id: &str, tree: &Path) -> Result<(), String> {
    let _ = git(tree, &["fetch", "-q", "origin", "main"]);
    owed_untaken(
        l,
        id,
        take_main(tree, &l7r_gate_core::record::repo::utc_now()).map(|_| ()),
    )
}

// What batch `id`'s taking of main after its push came to, `taken` (491 T18: the taking the caller's): nothing owed where it was
// taken, else its own `owed` line.
fn owed_untaken(l: &Lane, id: &str, taken: Result<(), String>) -> Result<(), String> {
    match taken {
        Ok(()) => Ok(()),
        Err(e) => l.append(
            "owed",
            &json!({"batch": id, "line": format!("lane: batch {id} pushed, and main could not be taken into staging: {e} - the correctness tier's next step takes it again")}),
        ),
    }
}

// THE BATCH A HOLD ENDED (c): its `landed` line, nothing landed, carrying the hold; the hold's ONE `owed` line where no earlier batch
// it ended wrote one; past [`HOLD_WAIT_S`] its ONE `integrate` entry and the coordinator's line.
fn ended_by_hold(
    l: &Lane,
    id: &str,
    d: &str,
    tree: &Path,
    h: &Held,
    runs: usize,
) -> Result<(), String> {
    let log_lines = log::read(l.common);
    let shas: Vec<&str> = h.changes.iter().map(|x| x.commit.as_str()).collect();
    let same = |x: &&Value| x["rows"] == json!(h.rows) && x["held"].get(0) == Some(&json!(shas[0]));
    let earlier: Vec<(&Value, &Value)> = log_lines
        .iter()
        .filter(|x| x["event"] == "landed")
        .filter_map(|x| Some((x, x.get("hold")?)))
        .filter(|(_, x)| same(x))
        .collect();
    let now = (l.now)();
    let since = earlier
        .first()
        .and_then(|(_, x)| x["since"].as_f64())
        .unwrap_or(now);
    let lines = log::batches(&log_lines)
        .into_iter()
        .rev()
        .find(|b| b.id == id)
        .map_or(Vec::new(), |b| b.lines);
    let runs = crate::lines::counted(&lines, runs);
    let minutes = crate::lines::batch_minutes(&lines);
    let hold = json!({"rows": h.rows, "held": shas, "commands": h.commands, "snapshot": d, "since": since, "at": now});
    l.append(
        "landed",
        &json!({"batch": id, "landed": [], "ejected": [], "runs": runs, "minutes": minutes, "hold": hold}),
    )?;
    let set: Vec<&HandIn> = h.changes.iter().collect();
    let land = land_said(&h.commands);
    if earlier.is_empty() {
        let line = format!("lane: batch {id} (develop's snapshot {}) ended - nothing landed: its first change, {}, is held ({}) - the next snapshot forms when develop moves or the hold clears{land}: {}", short(d), named(&set[..1]), h.rows.join("; "), h.attempt);
        return l.append("owed", &json!({"batch": id, "line": line}));
    }
    let first = earlier[0].0["batch"].as_str().unwrap_or(id);
    let key = format!("hold-{first}");
    let filed = repairs::read(l.common)
        .iter()
        .any(|e| e["batch"] == key.as_str());
    if now - since <= HOLD_WAIT_S || filed {
        return Ok(());
    }
    let change = &h.changes[0];
    let entry = repairs::Entry {
        feature: spec_of(tree, id, &change.feature)?,
        tasks: change.tasks.clone(),
        kind: "integrate".to_owned(),
        ejected: vec![change.commit.clone()],
        batch: key,
        why: WHY_HOLD.to_owned(),
        units: h.rows.iter().chain(&h.commands).cloned().collect(),
        attempt: h.attempt.clone(),
    };
    let repair = repairs::file(l.common, &l7r_gate_core::record::repo::utc_now(), &entry)?;
    let waited = ((now - since) / 60.0).round();
    let line = format!("lane: {} held on develop for {waited} minutes ({}) - filed as repair {repair} (integrate, hold): a fresh agent runs the row's own command{land}", named(&set[..1]), h.rows.join("; "));
    l.append("owed", &json!({"batch": id, "line": line}))
}

#[cfg(test)]
mod tests;
