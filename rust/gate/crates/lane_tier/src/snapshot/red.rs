// A red snapshot: what the correctness tier does where a snapshot's checks end red.
//
// 0. A red that no later snapshot can mend by itself is told to the session at once, with the `make develop-fix` line that ends it
//    (`red/shut_in.rs`); what follows goes on beside it.
//
// 1. Placed from the record, as the lane places a batch's red (`crate::attribute`). The red Phase lines of the run's span in the
//    tier's tree (from the event logs written since the run began, `red/red_lines.rs`, since the checks run under no feature of their own) and the
//    attempt file's own red lines are read against the chain's hand-ins: a change's paths are its commit's against its first
//    parent, its tasks its hand-in's (the pool log's `done` line). A merge that took main, a change already ejected and a revert
//    the tier made are given no paths, so no red is placed on them. Every placed change is ejected (`why` `red`, its units).
//    A failing test whose units name several changes is one change's red: its crate is run again at each of them but the last, and
//    only the one it turns red at is ejected for it (`red/contested.rs`).
//    A unit that is red just before its change too was brought by an earlier one: the change is spared it (a `spared` line), and where
//    nothing else is ejected the search of step 2 finds which brought it (`red/bisect/ahead.rs`).
//    A unit that is not red at its change either was brought by a later one: the change is spared it too, and the red is searched for past that
//    change alone, by its own crates' and suites' runs where they answer it, first at the changes to what those crates rest on.
//
// 1a. Before step 1's placement, where a `[blocking]` hand-in stands on `staging` past the snapshot's end, the checks are run on
//     `develop` (`check-<n>-p0.log`). The red the hand-in mends is `develop`'s own and in every prefix, and no run of the snapshot can
//     hold the mend. Where `develop` is red in the snapshot's red too, nothing is placed, bisected or ejected for what it shows, and one line
//     that owes nothing says so: the snapshot that holds the hand-in judges the red (`red/bisect/beyond.rs`). Units `develop` does not show go on
//     from here, searched for as in step 4a.
//
// 2. Else bisected by prefix over the first-parent chain `develop`..S (`crate::bisect`, `red/bisect.rs`). Each prefix is run as
//    the snapshot was, with its own `run` line (`prefix`, `k`) and attempt file (`check-<n>-p<k>.log`), but one that a quick check turned
//    red is asked the snapshot's red crates alone. A green prefix moves `develop` to its last commit at once (a `moved` line with
//    `prefix`). The last commit of the first red prefix is the failing change, ejected `why` `red`, its units the red targets.
//
//    A prefix inside a span, between an earlier ejected commit and the revert that ejected it (the `revert` lines of the lane's
//    log on `staging`), holds the ejected change's code. It is run with that revert applied uncommitted (`git cherry-pick
//    --no-commit` of the revert, else `git revert --no-commit` of the ejected commit), and `develop` is never moved there.
//
//    The search ends with nothing ejected as soon as `staging` holds a hand-in that names the red (`red/fixed.rs`), which is
//    taken to mend it, or the red's own tests pass on `staging`'s tip (`red/tip.rs`); both are asked before it starts too, and
//    then no prefix is run. It ends too where a prefix is red on another case of a hook suite the snapshot was red in
//    (`red/stray.rs`): the snapshot's red checks are run once more, and it is held where a case fails twice or the red is more
//    than such cases, else ended as a green snapshot. A prefix red only in tests the snapshot passes is not red for the search
//    (`red/bisect.rs`): a later change cured them, and `develop` is not moved to it.
//
// 2a. A prefix lacking a `[blocking]` hand-in of the chain (`direct::blocking`, not ejected, no merge) is run with that hand-in's
//     commit applied uncommitted (`git cherry-pick --no-commit -X theirs`), and `develop` is not moved to it. A red only the
//     blocking change cures, `develop`'s own and the reason it is blocking, is red in every prefix before it, so the bisection
//     would charge the first change of the chain with it. A cure that does not apply is left out, and its run line's `cured`
//     lacks it. Where the first red prefix lacked a blocking hand-in, it is run once more without any cure
//     (`check-<n>-p<k>-alone.log`). Where it is not red alone, the red comes from the blocking change (the oldest, where there
//     are several), which is then the one ejected and not the change before it.
//
//     A prefix may lack a change the blocking one was built on, and be red with it for that absence alone. Such a red prefix is
//     run without any cure at once, and that run is its answer: the search goes on past it where it is not red alone, and a
//     blocking change red itself is found at its own place in the chain (`red/cures.rs`). Where it is red alone too, the red may
//     be the one the blocking change mends. The search goes on past it then, where the two runs share no failing case or the
//     shortest prefix that holds what the blocking change was built on is not red.
//     Where that longer prefix is red too, a change is charged only where that prefix without it is not red or less red, and with none
//     so shown the red is filed as the hand-ins', nothing ejected (`red/bisect/brought.rs`).
//
// 2b. A prefix between a dependent and its dependency's repair (`super::waits::repaired`). A hand-in built on a change ejected
//     since waits for that change's repair, but once the repair is on the chain a red for another change bisects prefixes that
//     end at the dependent or after it and before the repair, and those lack the dependency. Such a prefix is run with the repair
//     applied uncommitted (`git cherry-pick --no-commit -X theirs`, after the spans' reverts), and `develop` is not moved to it.
//     A repair that does not apply is left out, and its run line's `repaired` lacks it. Where the first red prefix wanted a
//     repair, the red is the repair's, and the dependent is not charged for it, in two cases: the repair did not apply there, or
//     the prefix just before the dependent (`develop`, for the chain's first) is red with the repair alone applied
//     (`check-<n>-p<i>-alone.log`). A repair may itself be fixed on top of a repair ejected before it and never reverted. A
//     prefix that lacks that one runs with both applied, the older first, since the later one was written on it and may not
//     apply, or be red, without it.
//
// 2c. A red change whose revert could not be made (`super::unreverted`). Where that change's own red showed every failing case of
//     a red unit, the unit is placed on no other change (`red/on_top.rs`). A prefix between the change and its repair runs with
//     the repair applied, as in 2b. The repair is charged where it did not apply there, as in 2b, or where the prefix ending at
//     the change is red with the repair alone applied.
//
// 3. The ejection is `karo_gate_land_carry::eject_revert::eject` on `staging` in the tier's tree: a revert commit, the fix repair
//    filed before its `eject` line (a pin, by `crate::tripwire`'s count by task; the line's `batch` is the snapshot's id), and
//    one `owed` line for each ejection.
//
//    While a red ejection's repair is open, a later one, of the same snapshot run again or of a later snapshot, joins it
//    ([`joinable`]): its `eject` line names the repair and its units are appended, with no second entry or builder. Each task is
//    handed in on its own, and the entry is open until all are.
//
//    A merge that took main, found red by the bisection, is no change to eject: one `integrate` entry `why` `main` (its `batch`
//    `main-<the merge>`) and its owed line, with `develop` left at the last green prefix. The snapshot's reds that the merge's
//    prefix is not red in are the hand-ins', with one repair of their own at `staging`'s tip. A merge whose repair was handed in
//    is filed no more, and its red is the hand-ins' too (`hand_ins.rs`).
//
//    A red the bisection lands on a change it cannot eject (an earlier ejected commit or a tier's revert) ejects nothing: the
//    owed line names the files and lines the red output points at, the round arbiter is asked once, and no later snapshot whose
//    chain holds that change is bisected again (`stuck.rs`).
//
// 4. A red that is `develop`'s own. Before any placement's ejection or bisection, each crate the snapshot's red `test` and `build` units
//    name is run again on `develop` alone ([`probe`]; one `probe` line each, once a snapshot, the output `check-<n>-develop.log`). A
//    unit whose every crate is red there too is no change's own, unless both outputs name their failing tests and `develop` fails
//    others than the snapshot does. No change is ejected or bisected for such a unit, because taking changes out of `staging`
//    cannot cure a red `develop` already has. It is owed as one `develop` repair: an `integrate` entry `why` `develop`, nothing
//    ejected, held under `main` by the queue. Where such an entry that shares one of its units still stands, it is joined by a
//    line that owes nothing; else one is filed. Its builder hands the fix in on `staging`, and the next snapshot holds it with
//    every staging change.
//
//    A placed change is ejected for its other units alone. Only a crate `develop` holds is probed. A failing test's file, which the
//    record charges in place of its crate, is `develop`'s own where the crate's probe fails the same case of it.
//
//    A unit the record places that no probe answers and that is no hook suite's (a shell check's finding, say) is asked of `develop` before
//    the charge: the snapshot's red checks are run there once, and a unit named there too is `develop`'s own, owed as the same one repair,
//    its change ejected for its other units alone (`red/bisect/placed.rs`).
//
//    Any other red is asked of `develop` where the bisection would rest on it unrun: where the search ends on the first change, or on
//    one after commits that took `develop`'s answer. The snapshot's red checks are run there, and a red found is owed as the same one
//    repair, with nothing ejected (`red/bisect/base.rs`).
//
//    Asked before anything else of the red. Where every failure is `develop`'s too, the snapshot is promoted (`red/shared.rs`).
//
// 4a. The part of a red that no change was placed on and that `develop` does not show is searched for by itself, as in step 2, with its own
//    crates' and suites' runs in place of the snapshot's checks: `develop`'s part is in every prefix, and would end the search on the first change.
//    `develop` is not moved, since no prefix is asked the whole. Where no such run answers it, or the search strays, a line that owes
//    nothing says it was left (`unsearched`), and the next snapshot, which waits for `develop`'s mend, is asked the whole.
//
// 4b. A search answers the red of the prefix it ends on, which may be less than the snapshot's: the change it puts out, a mend found for that
//    prefix's red, `develop`'s own red found on the way, or a hand-in that names some of the units. What of the red no search answered is
//    gone on with, a part at a time ([`parts`]): first what an open blocking fix is filed for (`red/filed.rs`), which is that task's; then
//    `staging`'s tip is asked it; and what is red there is searched for by itself, as in step 4a. So is a unit spared one change in step 1
//    while another change was ejected. Where a search ends in another rule's hands (a red merge of main, a stuck search, a red no run tells
//    the change of), the rest of its red is left to that rule.
//
// 5. Before the builder of a repair whose red code stands on `staging` is started (a revert that could not be made, develop's own red, the
//    hand-ins' red), its red tests are run afresh on `staging`'s tip, and the repair is answered moot where they pass (`red/tip.rs`).
//
// After an ejection the caller runs the snapshot again over `staging` as it now stands, without the change (`super::step`).

use std::path::{Path, PathBuf};

use karo_gate_land_base::branches::{short, STAGING};
use karo_gate_land_carry::eject_revert::{eject, resting, stop_list, Ejected, Ejection};
use karo_lane::lane_log::{ejected, write};
use serde_json::{json, Value};

use red_lines::events;

use super::asked::{self, Answer};
use super::waits::{self, Repair};
use super::{copies, unreverted, Tier, RED, REPORTED, REPORTED_STEPS};
use crate::attribute::afresh::probe;
use crate::attribute::{self, Change, Red, Verdict};
use crate::log;
use crate::place::Place;
use crate::tier::{line, DEVELOP_RED};
use crate::tripwire::{self, Trip};

// A red snapshot as its run left it.
pub(super) struct Snap<'a> {
    pub id: &'a str,
    pub s: &'a str,
    pub d: &'a str,
    pub tree: &'a Path,
    pub attempt: &'a Path,
    pub span: (&'a str, &'a str),
    pub red: &'a [String],
    // the checks its run ended before (`early.rs`), so neither red nor green
    pub unrun: &'a [String],
    pub chain: &'a [String],
    // the commit its Rust tests are taken from in place of `develop` (`untested.rs`)
    pub since: Option<&'a str>,
    // where `red` is the units of one part of the snapshot's red, the rest `develop`'s own (step 4a)
    pub part: Option<Part<'a>>,
    // how many searches of this snapshot's red came before (step 4b)
    pub nth: usize,
    // the longest prefix a run showed without the red searched for, 0 where none did (step 1)
    pub from: usize,
    // what `develop` answered of its failed tests while its checks ran (`asked.rs`)
    pub asked: &'a [Answer],
}

// What a part of a red keeps beside its units: the runs that answer them, and the checks the whole snapshot was red in.
#[derive(Clone, Copy)]
pub(super) struct Part<'a> {
    pub runs: &'a tip::Runs,
    pub checks: &'a [String],
}

impl Snap<'_> {
    // Whether `unit` is a check the snapshot was red in, which `make` runs by its name. A part's `red` holds units too, and a crate's
    // (`rust/gate test`) is none: the crate's folder stands in every tree, so `make` has nothing to do for it and passes (S2318).
    // PROCESS: RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder
    fn is_check(&self, unit: &String) -> bool {
        self.part.map_or(self.red, |p| p.checks).contains(unit)
    }

    // Whether a red run with the output `now` is red in the part of the red searched for (`attribute::shown`); true of the whole red.
    fn shown(&self, now: &str) -> bool {
        let whole = std::fs::read_to_string(self.attempt).unwrap_or_default();
        let shows = |u: &String| attribute::shown(&whole, now, u);
        self.part.is_none() || self.red.iter().any(shows)
    }
}

// A span of the chain: the indexes of an ejected commit and of its revert.
pub(super) type Span = (usize, String, usize, String);

fn git(tree: &Path, args: &[&str]) -> Option<String> {
    crate::git::git(tree, args)
}

fn is_merge(tree: &Path, sha: &str) -> bool {
    git(tree, &["rev-parse", "-q", "--verify", &format!("{sha}^2")]).is_some()
}

// The spans of `chain` (the module's doc, step 2): each `revert` line on `staging` whose reverted commit and revert both lie on it.
pub(super) fn spans(chain: &[String], lane: &[Value]) -> Vec<Span> {
    let at = |sha: &str| chain.iter().position(|c| log::names(c, sha));
    lane.iter()
        .filter(|l| l["event"] == "revert" && l["branch"] == STAGING)
        .filter_map(|l| {
            let (e, r) = (l["reverted"].as_str()?, l["to"].as_str()?);
            let (i, j) = (at(e)?, at(r)?);
            (i < j).then(|| (i, chain[i].clone(), j, chain[j].clone()))
        })
        .collect()
}

// The spans the prefix ending at chain index `last` lies inside.
pub(super) fn inside(spans: &[Span], last: usize) -> Vec<&Span> {
    spans
        .iter()
        .filter(|(i, _, j, _)| *i <= last && last < *j)
        .collect()
}

// The tier's own reverts on `staging`: the `to` of every `revert` line.
fn reverts(lane: &[Value]) -> Vec<String> {
    lane.iter()
        .filter(|l| l["event"] == "revert")
        .filter_map(|l| l["to"].as_str().map(str::to_owned))
        .collect()
}

// Whether a change of the chain can be placed or ejected: no merge, not ejected, no revert of the tier's and no
// copy it wrote again (`copies.rs`).
pub(super) fn ejectable(tree: &Path, sha: &str, lane: &[Value]) -> bool {
    !is_merge(tree, sha)
        && !ejected(sha, lane)
        && !reverts(lane).iter().any(|r| log::names(sha, r))
        && !copies::own(tree, sha)
}

// The chain's changes as attribution reads them (the module's doc, step 1).
fn changes(tree: &Path, chain: &[String], lane: &[Value], hand_ins: &[log::HandIn]) -> Vec<Change> {
    chain
        .iter()
        .map(|c| {
            let files = if ejectable(tree, c, lane) {
                files_of(tree, c)
            } else {
                Vec::new()
            };
            Change {
                files,
                tasks: hand_in(hand_ins, c).map_or(Vec::new(), |h| h.tasks.clone()),
            }
        })
        .collect()
}

// The files the commit `sha` changes; none of a merge's.
fn files_of(tree: &Path, sha: &str) -> Vec<String> {
    let args = ["diff-tree", "--no-commit-id", "--name-only", "-r", sha];
    let names = git(tree, &args).unwrap_or_default();
    names.lines().map(str::to_owned).collect()
}

// The words an ejection's owed line names its change by: its hand-in's feature and tasks; or, where no hand-in names it, the lane
// repair whose `done` line does (`main r674`, which has no `handed_in` and so is none of [`log::hand_ins`]); else `a change no
// done line names`.
fn named(
    common: &Path,
    h: Option<&log::HandIn>,
    feature: &str,
    tasks: &[String],
    sha: &str,
) -> String {
    if h.is_some() {
        return format!("{feature} {}", tasks.join(" "));
    }
    karo_lane::lane_log::hand_ins_and_fix_ups(&crate::log::pool(common))
        .into_iter()
        .rev()
        .find(|d| log::names(&d.commit, sha))
        .and_then(|d| Some(format!("{} {}", d.feature, d.repair_of?)))
        .unwrap_or_else(|| "a change no done line names".to_owned())
}

fn hand_in<'a>(hand_ins: &'a [log::HandIn], sha: &str) -> Option<&'a log::HandIn> {
    hand_ins.iter().rev().find(|h| log::names(&h.commit, sha))
}

// The reds of a run by its red Phase lines `events` and its `output`, a reported check's left out: it is placed on no change.
fn read(events: &[Value], span: (&str, &str), place: &Place, output: &str) -> Vec<Red> {
    let mut reds = attribute::reds(events, span, place, output);
    reds.retain(|r| !REPORTED_STEPS.iter().any(|s| r.of_step(s)));
    reds
}

// The red snapshot `snap` read, placed or bisected, and its change ejected (the module's doc): true where `staging` moved by an
// ejection, so the caller runs the snapshot again.
//
// # Errors
//
// A tree that could not be brought, a line or entry that could not be written, `develop` moved by another writer, or the
// ejection's own error.
pub(super) fn red(t: &Tier, snap: &Snap) -> Result<bool, String> {
    let lane = log::read(t.common);
    let pool = crate::log::pool(t.common);
    let hand_ins = log::hand_ins(&pool);
    let changes = changes(snap.tree, snap.chain, &lane, &hand_ins);
    let mut output = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    let events = events(t.common, snap.span);
    let place = Place::read(snap.tree, &events);
    let mut reds = read(&events, snap.span, &place, &output);
    shut_in::said(t, snap, &reds, &output)?;
    // `develop` is asked first of all: a red that is all its own holds no batch
    let probed = probed(t, snap, &reds)?;
    // a test it passes and the snapshot passes too, when run once more, is nobody's
    let left = asked::left(t, snap, &probed.answers, &shared::quick(t, snap))?;
    let cleared;
    let snap = match &left {
        None => snap,
        Some(l) => {
            if l.red.is_empty() {
                return shared::moves(t, snap);
            }
            output = std::fs::read_to_string(&l.attempt).unwrap_or_default();
            reds = read(&l.events(events), snap.span, &place, &output);
            cleared = Snap {
                attempt: &l.attempt,
                red: &l.red,
                ..*snap
            };
            &cleared
        }
    };
    if shared::all(t, snap, &reds, &probed) {
        return shared::promoted(t, snap, &reds, &probed);
    }
    // a unit whose failing cases an unreverted change's own red showed is that change's, no other's
    let unreverted = unreverted::standing(t.common, snap.chain, &pool, &lane);
    let theirs = on_top::take(t.common, &lane, &unreverted, &output, &mut reds);
    on_top::said(t, snap, &theirs)?;
    // one whose repair the snapshot holds is left to the bisection, which tells the repair from a later change that broke the case again
    let mended = theirs.iter().any(|(u, _)| u.fixed.is_some());
    if !theirs.is_empty() && reds.is_empty() && !mended {
        return Ok(false);
    }
    let units: Vec<String> = reds.iter().map(|r| r.unit.clone()).collect();
    // the part of it that a cure past the snapshot's end mends is answered, and the rest goes on without it
    let cured = bisect::beyond::stands(t, snap, (&lane, &hand_ins), &units)?;
    if let Some(cured) = &cured {
        reds.retain(|r| !cured.contains(&r.unit));
        if reds.is_empty() {
            return Ok(false);
        }
    }
    // a whole run of a prefix is red in `develop`'s part, so what is left of the red is searched for by its own runs
    let mut own_part = cured.is_some();
    let held: Vec<(String, String)> =
        waits::all(t.common, snap.tree, snap.s, snap.chain, &pool, &lane)?
            .into_iter()
            .map(|w| (w.change, w.repair))
            .collect();
    let verdict = attribute::attribute(&reds, &changes);
    let how = match &verdict {
        Verdict::Placed(_) => "record",
        Verdict::Candidates(_) => "candidates",
        Verdict::Unplaced => "none",
    };
    let unplaced = verdict == Verdict::Unplaced;
    let named: Vec<&str> = match &verdict {
        Verdict::Placed(p) => p.iter().map(|(i, _)| snap.chain[*i].as_str()).collect(),
        Verdict::Candidates(c) => c.iter().map(|i| snap.chain[*i].as_str()).collect(),
        Verdict::Unplaced => Vec::new(),
    };
    line(
        t.common,
        "attribute",
        &json!({"id": snap.id, "snapshot": snap.s, "how": how, "candidates": named}),
    )?;
    // step 4: develop's own red owes its one repair, and nothing is ejected or bisected for its units
    let own = develops(t, snap, &reds, &probed);
    if let Some(o) = &own {
        owe_develop(t, snap, o)?;
    }
    let mut mine = own.map_or_else(Vec::new, |o| o.units);
    own_part |= !mine.is_empty();
    mine.extend(cured.into_iter().flatten());
    let repairs = waits::repaired(t.common, snap.tree, snap.chain, &pool, &lane)?;
    let ctx = (&lane[..], &hand_ins[..], &repairs[..], &held[..]);
    let mut left = Left {
        units,
        mine,
        own_part,
        ..Left::default()
    };
    if let Verdict::Placed(placed) = verdict {
        recorded(t, snap, ctx, (&reds, &changes), placed, &mut left)?;
        if left.units.is_empty() {
            return Ok(left.moved);
        }
    }
    // after an ejection the spared units alone are left of the red
    let own_part = left.own_part
        || left.moved
        || (left.from > 0 && tip::answering(t, snap, &left.units).is_some());
    // a whole run of a prefix may be red in more than the spared units, and its search starts at `develop`
    let snap = Snap {
        from: if own_part { left.from } else { 0 },
        ..*snap
    };
    let moved = parts(
        t,
        &snap,
        ctx,
        (left.units, &left.mine),
        (own_part, unplaced),
    )?;
    Ok(moved || left.moved)
}

// What the record's charge leaves of a red.
#[derive(Default)]
struct Left {
    // the units to search for: all of them, or those spared the changes the record placed them on
    units: Vec<String>,
    // the units that are `develop`'s own or have their mend, and whether there are any
    mine: Vec<String>,
    own_part: bool,
    // whether a change was ejected
    moved: bool,
    // the longest prefix known to show none of `units` (`Snap::from`)
    from: usize,
}

// Step 1's `placed` units, each asked who brought it, and its change ejected where it did; `left` says what is then left of the red.
fn recorded(
    t: &Tier,
    snap: &Snap,
    (lane, hand_ins, repairs, held): Known,
    (reds, changes): (&[Red], &[Change]),
    placed: Placed,
    left: &mut Left,
) -> Result<(), String> {
    // a failing test placed on several changes is charged to the one it turns red at (`red/contested.rs`); not asked where develop
    // is red itself, the units then its own
    let mut placed = if left.own_part {
        placed
    } else {
        contested::settled(t, snap, &attribute::contested(reds, changes), placed)?
    };
    spare(&mut placed, &left.mine);
    // a red no probe asks for is asked of develop before the record's charge (`red/bisect/placed.rs`)
    let unasked = unasked(reds, &placed, |i| {
        held.iter().any(|(c, _)| *c == snap.chain[i])
    });
    let theirs = match bisect::placed::develops(t, snap, hand_ins, &unasked)? {
        Ok(theirs) => theirs,
        // the units a hand-in names have their mend, as `develop`'s own have their repair
        Err(of) => {
            let mut all: Vec<String> = placed.iter().flat_map(|(_, u)| u.clone()).collect();
            let left = tip::unanswered(t, snap, &all, &of);
            all.retain(|u| !left.contains(u));
            all
        }
    };
    spare(&mut placed, &theirs);
    left.own_part |= !theirs.is_empty();
    left.mine.extend(theirs);
    let ctx = (lane, hand_ins, repairs);
    let (moved, spared, from) = charge(t, snap, ctx, (reds, held), placed)?;
    (left.moved, left.from) = (moved, from);
    left.units.clear();
    for u in spared.iter().flat_map(|(_, u)| u) {
        if !left.units.contains(u) {
            left.units.push(u.clone());
        }
    }
    if left.units.is_empty() {
        return Ok(());
    }
    // a bisection rests on a green develop: its suites asked of it too, where no change spared them at it already (any other unit was asked above)
    let on_develop = match spared.iter().find(|(i, _)| *i == 0) {
        Some((_, units)) => units.clone(),
        None => bisect::stands_before(t, snap, ctx, 0, &left.units)?,
    };
    if !on_develop.is_empty() {
        develop_suites(t, snap, &on_develop)?;
        left.own_part = true;
        left.mine.extend(on_develop);
    }
    Ok(())
}

// The red `units` searched for until none of them is left unanswered (step 4b), but `mine`, which are `develop`'s own: where there are such
// (`apart`), what is left of the red is searched for by its own runs from the first (step 4a). True where `staging` moved by an ejection.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.develop_asked_first, RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again
fn parts(
    t: &Tier,
    snap: &Snap,
    ctx: Known,
    (units, mine): (Vec<String>, &[String]),
    (apart, unplaced): (bool, bool),
) -> Result<bool, String> {
    let mut units: Vec<String> = units.into_iter().filter(|u| !mine.contains(u)).collect();
    let mut runs = None;
    if apart {
        if units.is_empty() {
            return Ok(false);
        }
        runs = tip::answering(t, snap, &units);
        if runs.is_none() {
            return unsearched(t, snap, &units).map(|()| false);
        }
    }
    let mut moved = false;
    // the runs of the red answered so far
    let mut done = tip::Runs::default();
    for nth in 0.. {
        if let Some(asked) = &runs {
            let part = part_of(snap, &units, asked, nth);
            let known = tip::known(t, &part, asked)?;
            if !known.targets().is_empty() {
                done.add(&known);
                let Some((red, left)) = tip::left(t, snap, &units, &done) else {
                    break;
                };
                (units, runs) = (red, Some(left));
            }
        }
        let part = runs.as_ref().map(|r| part_of(snap, &units, r, nth));
        // what a search left is asked on the tip before it is searched for
        if let (Some(part), Some(asked), true) = (&part, &runs, nth > 0) {
            if let Some(f) = tip::asked(t, part, asked)? {
                fixed::said(t, part, &f)?;
                break;
            }
        }
        let now = part.as_ref().unwrap_or(snap);
        let ended = searched(t, now, ctx, (&units, unplaced && nth == 0))?;
        moved |= ended.moved;
        let Some(answered) = tip::answers(t, snap, &ended.of) else {
            break;
        };
        let before = done.clone();
        done.add(&answered);
        // a search that answered nothing more would be run again for ever
        let left = tip::left(t, snap, &units, &done).filter(|_| done != before);
        let Some((red, left)) = left else {
            break;
        };
        (units, runs) = (red, Some(left));
    }
    Ok(moved)
}

// The part of the red of `snap` that is the `units`, answered by `runs`.
fn part_of<'a>(snap: &Snap<'a>, units: &'a [String], runs: &'a tip::Runs, nth: usize) -> Snap<'a> {
    Snap {
        red: units,
        part: Some(Part {
            runs,
            checks: snap.red,
        }),
        nth,
        ..*snap
    }
}

// What a search reads: the lane's log, the hand-ins, the repairs the chain holds, and the changes that wait, each with its repair.
type Known<'a> = (
    &'a [Value],
    &'a [log::HandIn],
    &'a [Repair],
    &'a [(String, String)],
);

// The line of the part `left` of a red that was not searched for (step 4a), owing nothing.
fn unsearched(t: &Tier, snap: &Snap, left: &[String]) -> Result<(), String> {
    let said = format!(
        "lane: the correctness tier's snapshot {} ({}) is red in {} too, which develop does not show, and no short run tells which change brought it: nothing ejected for it, and the next snapshot after develop's mend is asked it; its output {}",
        snap.id,
        short(snap.s),
        left.join(", "),
        snap.attempt.display()
    );
    line(
        t.common,
        "owed",
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "left": left, "line": said, "info": true}),
    )
}

// The search for the change that brought the red `units` (steps 2 to 2c), which the record placed on none (`unplaced`: it named none
// either). Nothing is searched for where the red is mended, or the chain cannot be.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.develop_asked_first
fn searched(
    t: &Tier,
    snap: &Snap,
    (lane, hand_ins, repairs, held): Known,
    (units, unplaced): (&[String], bool),
) -> Result<bisect::Ended, String> {
    let all = |()| bisect::Ended::unmoved(tip::Answered::All);
    // a chain that holds a change an earlier bisection was stuck on is not bisected again (`stuck.rs`)
    if let Some(stuck) = stuck::standing(lane, snap.chain) {
        return stuck::again(t, snap, hand_ins, &stuck).map(all);
    }
    if !held.is_empty() {
        return on_top::held(t, snap, held).map(all);
    }
    // a red mended on `staging` since the snapshot was cut is the next snapshot's to judge, and nothing is bisected
    if let Some(f) = fixed::on_staging(t.common, snap, units) {
        fixed::said(t, snap, &f)?;
        return Ok(bisect::Ended::unmoved(f.of));
    }
    // nor where the mend names nothing and the red's tests pass on `staging`'s tip: asked before the session is told of a bisection
    tip::question::asking(t, snap, unplaced, |asker| {
        if let Some(f) = asker.look()? {
            fixed::said(t, snap, &f)?;
            return Ok(bisect::Ended::unmoved(f.of));
        }
        // a red that names no change wakes the session as its bisection starts, or once the tip is known to be red
        asker.told(false)?;
        bisect::bisect(t, snap, lane, hand_ins, repairs, (units, asker))
    })
}

// The units placed on each change, by its index in the chain.
type Placed = Vec<(usize, Vec<String>)>;

// `placed` without the `own` units, which are `develop`'s.
fn spare(placed: &mut Placed, own: &[String]) {
    for (_, units) in placed {
        units.retain(|u| !own.contains(u));
    }
}

// The `placed` units that neither a crate's probe nor the prefix before their change asks of `develop`, those of a change that `waits`
// left out, since it is not ejected.
fn unasked(reds: &[Red], placed: &Placed, waits: impl Fn(usize) -> bool) -> Vec<String> {
    let asked = |r: &&Red| bisect::ahead::of_crate(r) || named::is_suite(&r.unit);
    let units = placed.iter().filter(|(i, _)| !waits(*i));
    units
        .flat_map(|(_, units)| units)
        .filter(|u| !reds.iter().filter(asked).any(|r| r.unit == **u))
        .cloned()
        .collect()
}

// Step 1's charge: each change the record `placed` its units on is ejected for them (`one`), with two exceptions. A change that
// waits for a repair the snapshot lacks is not (`red/on_top.rs`). Nor is one for a red that stands on the prefix before the change too, a
// hook suite run there by name (`named.rs`) and any other unit asked by `red/bisect/ahead.rs`: that unit is spared, a `spared` line says
// so, and the change is ejected for its other units alone. So is one not red on the prefix that ends with the change. Before the first ejection `staging`'s tip is asked whether it mends the red already (`red/tip.rs`),
// and then nothing is ejected or spared. It gives whether `staging` moved, the spared units, each with the length of the prefix that spared
// it, and the longest prefix known to show none of them, 0 where there is none.
fn charge(
    t: &Tier,
    snap: &Snap,
    ctx: (&[Value], &[log::HandIn], &[Repair]),
    of: (&[Red], &[(String, String)]),
    placed: Placed,
) -> Result<(bool, Placed, usize), String> {
    tip::question::asking(t, snap, false, |asker| {
        let left = charged(t, snap, ctx, of, (placed, asker))?;
        // units were spared with the question still open: its green ends their search too
        if let Some(f) = asker.waited()? {
            fixed::said(t, snap, &f)?;
            return Ok((left.0, Vec::new(), 0));
        }
        Ok(left)
    })
}

// [`charge`], `staging`'s tip asked by `asker` beside the prefixes that are run before a change is charged.
fn charged(
    t: &Tier,
    snap: &Snap,
    ctx: (&[Value], &[log::HandIn], &[Repair]),
    (reds, held): (&[Red], &[(String, String)]),
    (placed, asker): (Placed, &tip::question::Asker),
) -> Result<(bool, Placed, usize), String> {
    let mut moved = false;
    let mut from = usize::MAX;
    let mut spared = Vec::new();
    let waits = |i: &usize| held.iter().any(|(c, _)| *c == snap.chain[*i]);
    let charged = placed.into_iter();
    let mut charged = charged.filter(|(i, units)| !units.is_empty() && !waits(i));
    while let Some((i, mut units)) = charged.next() {
        if !moved {
            asker.start();
        }
        let around = match bisect::ahead::around(t, snap, ctx, reds, (i, &units))? {
            Ok(around) => around,
            // what the hand-in does not name is searched for
            Err(of) => {
                units.extend(charged.flat_map(|(_, u)| u));
                let left = tip::unanswered(t, snap, &units, &of);
                if !left.is_empty() {
                    spared.push((i.max(1), left));
                }
                return Ok((moved, spared, 0));
            }
        };
        for (own, attempt) in around.before {
            from = 0;
            line(
                t.common,
                "spared",
                &json!({"id": snap.id, "snapshot": snap.s, "change": snap.chain[i], "units": own, "k": i,
                        "attempt": attempt.to_string_lossy()}),
            )?;
            units.retain(|u| !own.contains(u));
            spared.push((i, own));
        }
        if !around.gone.is_empty() {
            let green = i + 1;
            line(
                t.common,
                "spared",
                &json!({"id": snap.id, "snapshot": snap.s, "change": snap.chain[i], "units": around.gone, "k": green, "later": true}),
            )?;
            units.retain(|u| !around.gone.contains(u));
            let cured = bisect::ahead::cured(t, snap, (ctx.0, ctx.1), green)?;
            from = from.min(if cured { 0 } else { green });
            spared.push((green, around.gone));
        }
        if !units.is_empty() {
            if let Some(f) = (!moved).then(|| asker.settled()).transpose()?.flatten() {
                fixed::said(t, snap, &f)?;
                return Ok((false, Vec::new(), 0));
            }
            // its own mend on `staging` goes on with it: the other changes are asked still
            if let Some(f) = tip::beside(t, snap, &snap.chain[i], &units)? {
                fixed::said(t, snap, &f)?;
                // units the prefix that ends at it does not show are another change's, and none of `develop`'s, which index 0 stands for
                let left = tip::unanswered(t, snap, &units, &f.of);
                if !left.is_empty() {
                    spared.push((i.max(1), left));
                    from = 0;
                }
                continue;
            }
            moved |= one(t, snap, ctx.1, &snap.chain[i], &units, snap.d)?;
        }
    }
    Ok((moved, spared, from))
}

// A suite's red that stands on `develop` itself, found where the chain's first change was spared it or by running the spared
// suites on `develop`. It is develop's own red (step 4), owed as its one repair, with nothing ejected or bisected for it.
// The spared units that are not among them are searched for alone (step 4a).
fn develop_suites(t: &Tier, snap: &Snap, units: &[String]) -> Result<(), String> {
    let own = Own {
        units: units.to_vec(),
        attempt: bisect::before_attempt(snap, 0)
            .to_string_lossy()
            .into_owned(),
        stands: stands::on(t.common, snap.tree, snap.s, DEVELOP_RED, units),
        same: Shared::No,
    };
    owe_develop(t, snap, &own)
}

// A red found on `develop` alone (step 4): its units, the probe's output, and the `develop` repair it attaches to ([`stands`]).
struct Own {
    units: Vec<String>,
    attempt: String,
    stands: Option<stands::Stands>,
    same: Shared,
}

// How much of a snapshot's red is `develop`'s to the word (`shared.rs`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shared {
    // Not known to be, so that `develop`'s repair holds every snapshot.
    No,
    // What the two share, beside failures of the snapshot's own: the repair holds none.
    Part,
    // All of it: the snapshot is promoted.
    Whole,
}

// What `develop` answered of the crates a snapshot is red in: the probes' output, and each crate red there with its own part of it.
struct Probed {
    attempt: String,
    red: Vec<(String, String)>,
    // the crates asked by the names of their failed tests
    answers: Vec<Answer>,
}

// Step 4's probe: every crate a red `test` or `build` unit of the snapshot names, run on `develop` alone before anything else is asked of
// the red. A crate `develop` does not hold is green there. Each is probed once a snapshot, in one tree brought once, and afresh
// ([`probe`]): it asks whether `develop` is red now, on this machine, which no kept green says. Where the crate's failed tests are named,
// those alone are asked, and not again where they were asked while the run went on (`asked.rs`).
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.develop_asked_first
fn probed(t: &Tier, snap: &Snap, reds: &[Red]) -> Result<Probed, String> {
    let attempt = asked::develop_attempt(snap.attempt, snap.id);
    let whole = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    let at = attempt.to_string_lossy().into_owned();
    let mut tree: Option<PathBuf> = None;
    // every crate a red `test` or `build` unit names, once, in the order the reds name them
    let mut dirs: Vec<&String> = Vec::new();
    for d in reds.iter().flat_map(Red::probed_crates) {
        if !dirs.contains(&d) {
            dirs.push(d);
        }
    }
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    // each crate red there, with its probe's output
    let mut red: Vec<(String, String)> = Vec::new();
    let mut answers: Vec<Answer> = Vec::new();
    for dir in dirs {
        let names = asked::twice(&whole, reds, dir);
        let answer = if names.is_empty() {
            None
        } else {
            Some(by_name(t, snap, (dir, &names), (&attempt, &mut tree))?)
        };
        if let Some(answer) = answer.filter(Answer::judged) {
            line(
                t.common,
                "probe",
                &json!({"id": snap.id, "develop": snap.d, "crate": dir, "tests": names, "code": answer.code, "minutes": answer.minutes, "attempt": at}),
            )?;
            if answer.code != 0 {
                red.push((dir.clone(), answer.said.clone()));
            }
            answers.push(answer);
            continue;
        }
        let before = read(&attempt).len();
        // a crate the change itself makes is no red of develop's; the probe is timed as a check is
        let began = (t.now)();
        let run = |here: &Path, run: &dyn Fn(&str) -> i32| {
            if here.join(dir).is_dir() {
                run(&probe(dir))
            } else {
                0
            }
        };
        let code = on_develop(t, snap, (&attempt, &mut tree), &run)?;
        let minutes = super::minutes_since(t, began);
        line(
            t.common,
            "probe",
            &json!({"id": snap.id, "develop": snap.d, "crate": dir, "code": code, "minutes": minutes, "attempt": at}),
        )?;
        if code != 0 {
            let said = read(&attempt).get(before..).unwrap_or_default().to_owned();
            red.push((dir.clone(), said));
        }
    }
    Ok(Probed {
        attempt: at,
        red,
        answers,
    })
}

// `asked` run on `develop`, its output appended to `attempt`: in the second tree where the tier has one that can be brought there,
// else in `tree`, the tier's own brought there once.
fn on_develop<R>(
    t: &Tier,
    snap: &Snap,
    (attempt, tree): (&Path, &mut Option<PathBuf>),
    asked: &dyn Fn(&Path, &dyn Fn(&str) -> i32) -> R,
) -> Result<R, String> {
    if let Some(second) = &t.second {
        // a tree that cannot be brought holds no batch: its row says why (`asked.rs`)
        if let Ok(r) = asked::in_second(t.common, second, (snap.d, attempt), asked) {
            return Ok(r);
        }
    }
    let here = match tree {
        Some(p) => p.clone(),
        None => tree.insert((t.tree)(snap.d)?).clone(),
    };
    Ok(asked(&here, &|target| {
        super::waited(t, &here, target, attempt)
    }))
}

// `develop`'s answer for the tests `names` of the crate at `dir`: the one it gave while the run went on, else asked now.
fn by_name(
    t: &Tier,
    snap: &Snap,
    (dir, names): (&str, &[String]),
    (attempt, tree): (&Path, &mut Option<PathBuf>),
) -> Result<Answer, String> {
    let of = |a: &&Answer| a.dir == dir && a.names == names;
    if let Some(a) = snap.asked.iter().find(of) {
        return Ok(a.clone());
    }
    on_develop(t, snap, (attempt, tree), &|here, run| {
        asked::ask(here, (dir, names), attempt, run)
    })
}

// The red `test` and `build` units of `reds` whose every crate is red on `develop` alone too, and the failing tests' files of such a crate
// ([`shows`]), by what it answered. None where there is no such unit.
fn develops(t: &Tier, snap: &Snap, reds: &[Red], probed: &Probed) -> Option<Own> {
    let whole = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    let mut units: Vec<String> = Vec::new();
    for r in reds {
        if shows(r, &whole, &probed.red) && !units.contains(&r.unit) {
            units.push(r.unit.clone());
        }
    }
    if units.is_empty() {
        return None;
    }
    Some(Own {
        same: if shared::same(&whole, reds, probed, &units) {
            Shared::Part
        } else {
            Shared::No
        },
        stands: stands::on(t.common, snap.tree, snap.s, DEVELOP_RED, &units),
        units,
        attempt: probed.attempt.clone(),
    })
}

// Whether the probes show the snapshot's red `r`, the `whole` its output, on `develop`: `red` is each crate red there, with its probe's
// output.
//
// A `test` unit is there where each of its crates is red, unless develop is red in another test of them alone, one the snapshot cures. A
// `build` unit is where no case of its crates fails, since a crate that runs a test was built. A failing test's file, and a path its
// message names, is where its crate fails a case of that file that the snapshot fails, or names none at all.
fn shows(r: &Red, whole: &str, red: &[(String, String)]) -> bool {
    if let Some(file) = r.test_file() {
        let unit = format!("{file} test");
        let holds = |dir: &str| Path::new(file).starts_with(dir);
        return red
            .iter()
            .any(|(dir, said)| holds(dir) && attribute::shown(whole, said, &unit));
    }
    let crates = r.probed_crates();
    let of = |c: &String| red.iter().find(|(dir, _)| dir == c);
    let Some(said) = crates
        .iter()
        .map(|c| of(c).map(|(_, said)| said.as_str()))
        .collect::<Option<String>>()
        .filter(|_| !crates.is_empty())
    else {
        return false;
    };
    if r.of_step("build") {
        return attribute::cases(&said).is_empty();
    }
    !attribute::another_of(whole, &said, &r.unit)
}

// Step 4's repair: develop's own red `own` owed as its one repair, an `integrate` entry `why` `develop` with no change ejected,
// held under `main` by the queue (`staged::main_open`), its builder handing in one ordinary commit on `staging`. It is filed with
// its owed line, and its builder started by the runner at `lane-dispatch=runner`. Where a `develop` repair that is open, or was
// handed in since the snapshot was cut ([`stands`]), already names one of its units, a line that owes nothing (`info`) is written
// instead, so that no second builder is sent.
fn owe_develop(t: &Tier, snap: &Snap, own: &Own) -> Result<(), String> {
    // by these the snapshots after it go on (`shared::goes_on`), and a promotion that was stopped is taken up again (`shared::promotes`)
    let (same, promotes) = (own.same != Shared::No, own.same == Shared::Whole);
    let head = format!(
        "lane: the correctness tier's snapshot {} ({}) is red in {} - and develop {} is red there alone (develop's own red, {}): nothing ejected, nothing bisected",
        snap.id,
        short(snap.s),
        own.units.join(", "),
        short(snap.d),
        own.attempt
    );
    if let Some(r) = &own.stands {
        let said = format!(
            "{head} - the red stands on develop's {}, whose hand-in the next snapshot holds with every staging change; its output {}",
            r.said,
            snap.attempt.display()
        );
        return line(
            t.common,
            "owed",
            &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "repair": r.id, "same": same, "promotes": promotes, "line": said, "info": true}),
        );
    }
    let repair = write::file(
        t.common,
        &karo_gate_core::record::repo::utc_now(),
        &write::Entry {
            feature: String::new(),
            tasks: Vec::new(),
            kind: karo_queue::builder_queue::repairs::INTEGRATE.to_owned(),
            ejected: Vec::new(),
            batch: snap.id.to_owned(),
            why: DEVELOP_RED.to_owned(),
            units: own.units.clone(),
            attempt: snap.attempt.to_string_lossy().into_owned(),
        },
    )?;
    let said = format!(
        "{head} - filed as develop's ONE repair {repair}: its builder fixes the cause and hands it in on staging, and the next snapshot holds it with every staging change; its output {}",
        snap.attempt.display()
    );
    tip::owe(
        t,
        snap,
        &own.units,
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "repair": repair, "same": same, "promotes": promotes, "line": said}),
    )
}

// A merge that took main found red (step 3): one `integrate` entry `why` `main` and its owed line.
fn main_red(t: &Tier, snap: &Snap, merge: &str, d: &str) -> Result<(), String> {
    let now = karo_gate_core::record::repo::utc_now();
    let repair = write::file(
        t.common,
        &now,
        &write::Entry {
            feature: String::new(),
            tasks: Vec::new(),
            kind: karo_queue::builder_queue::repairs::INTEGRATE.to_owned(),
            ejected: Vec::new(),
            batch: format!("main-{merge}"),
            why: "main".to_owned(),
            units: snap.red.to_vec(),
            attempt: snap.attempt.to_string_lossy().into_owned(),
        },
    )?;
    // the same red as an earlier red merge's repair still open: this one is mooted, with no builder and a line that owes nothing
    if let Some(first) = crate::moot::duplicate::same_red(t.common, &repair, &now)? {
        let said = format!(
            "lane: the correctness tier's snapshot {} ({}) turns red at {}, the merge that took main, in {} - the same red as open repair {first}: repair {repair} {}; develop stays at {}; its output {}",
            snap.id,
            short(snap.s),
            short(merge),
            snap.red.join(", "),
            crate::moot::duplicate::SAID,
            short(d),
            snap.attempt.display()
        );
        return line(
            t.common,
            "owed",
            &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "repair": repair, "duplicate_of": first, "line": said, "info": true}),
        );
    }
    let said = format!(
        "lane: the correctness tier's snapshot {} ({}) turns red at {}, the merge that took main, in {} - filed as integrate repair {repair}; develop stays at {}; its output {}",
        snap.id,
        short(snap.s),
        short(merge),
        snap.red.join(", "),
        short(d),
        snap.attempt.display()
    );
    // its builder is started by the runner at lane-dispatch=runner
    crate::dispatch::builder::tier::owe(
        t.common,
        t.env,
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "repair": repair, "line": said}),
    )
    .map(|_| ())
}

// The change `sha` ejected from `staging` (step 3) and its one owed line: true where `staging` moved. A red of `develop`'s own
// never reaches here (step 4).
#[expect(
    clippy::too_many_lines,
    reason = "one ejection from staging: its revert, its repair, its owed line, each step's outcome read in place"
)]
pub(super) fn one(
    t: &Tier,
    snap: &Snap,
    hand_ins: &[log::HandIn],
    sha: &str,
    units: &[String],
    d: &str,
) -> Result<bool, String> {
    let h = hand_in(hand_ins, sha);
    let tasks = h.map_or(Vec::new(), |h| h.tasks.clone());
    let tree = (t.tree)("")?;
    let feature = h
        .and_then(|h| karo_gate_task_base::place::spec_dir(&tree, &h.feature))
        .and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned()))
        .unwrap_or_default();
    // the tripwire by task: a task this ejection pins a second time is held for the round arbiter, not filed again
    let trips: Vec<Trip> = h.map_or_else(Vec::new, |h| {
        tripwire::trips(
            &log::read(t.common),
            &crate::repairs::read(t.common),
            hand_ins,
            &h.feature,
            &h.tasks,
            snap.id,
        )
    });
    let subject = tripwire::subject(h.map_or("", |h| h.feature.as_str()), &trips);
    let e = Ejection {
        branch: STAGING.to_owned(),
        change: sha.to_owned(),
        feature: feature.clone(),
        tasks: tasks.clone(),
        snapshot: snap.s.to_owned(),
        batch: snap.id.to_owned(),
        why: "red".to_owned(),
        units: units.to_vec(),
        attempt: snap.attempt.to_string_lossy().into_owned(),
        record_red: Vec::new(),
        hold: (!trips.is_empty()).then(|| format!("ask:{subject}")),
        repair: None,
    };
    // an open repair of the tier's red ejections is joined, its units grown, no second entry or builder
    let joined = trips.is_empty().then(|| joinable(t.common)).flatten();
    let e = Ejection {
        repair: joined.clone(),
        ..e
    };
    let now = karo_gate_core::record::repo::utc_now();
    let whose = format!(
        "{} ({})",
        named(t.common, h, &feature, &tasks, sha),
        short(sha)
    );
    let (moved, said, repair) = match eject(&tree, &now, &e)? {
        Ejected::Reverted { revert, repair, .. } => (
            true,
            format!(
                "lane: the correctness tier's snapshot {} ({}) is red in {} - {whose} ejected from staging by the revert {} {} - make builder-next hands it to a fresh builder; develop at {}; its output {}",
                snap.id,
                short(snap.s),
                units.join(", "),
                short(&revert),
                join(t.common, joined.as_deref(), &repair, units)?,
                short(d),
                snap.attempt.display()
            ),
            Some(repair),
        ),
        Ejected::Held {
            revert,
            trigger,
            with,
        } => (
            !revert.is_empty(),
            held(t, snap, &tree, &Held {
                sha,
                with: resting(&with),
                feature: &feature,
                tasks: &tasks,
                units,
                trips: &trips,
                subject: &subject,
                trigger: &trigger,
                revert: &revert,
                d,
            })?,
            None,
        ),
        Ejected::Cannot { repair, stops } => (
            false,
            format!(
                "lane: the correctness tier's snapshot {} ({}) is red in {} on {whose}, whose revert cannot be made ({}) - filed as integrate repair {repair}; develop stays at {}; its output {}",
                snap.id,
                short(snap.s),
                units.join(", "),
                // a few of them, how many more, and the file that holds them all, as its entry's attempt names them
                stop_list(t.common, &e, &stops)?,
                short(d),
                snap.attempt.display()
            ),
            Some(repair),
        ),
        // already reverted: an earlier ejection took its code out of staging, so it is settled, said once, nothing owed
        Ejected::Settled { revert } => {
            let said = format!(
                "lane: the correctness tier's snapshot {} ({}) is red in {} on {whose}, already reverted from staging{} - settled, nothing ejected again; develop stays at {}",
                snap.id,
                short(snap.s),
                units.join(", "),
                revert.map_or_else(String::new, |r| format!(" by {}", short(&r))),
                short(d)
            );
            line(
                t.common,
                "owed",
                &json!({"id": snap.id, "change": sha, "line": said, "info": true}),
            )?;
            return Ok(false);
        }
    };
    // not moved: the change stands on `staging`, its revert not made
    let stands = (!moved).then_some(units);
    owe_ejected(t, snap, sha, &said, (repair, e.hold.as_deref()), stands)?;
    Ok(moved)
}

// The open repair that a later red ejection of the tier's joins, because the reds of the correctness checks are all repaired in
// the same way and one builder can do them together (`docs/process/process-decisions.md`, "One repair builder for promotion's
// ejected commits"). It is the newest open `fix` entry `why` `red` of a tier snapshot (`check-<n>`), the same snapshot run again
// or an earlier one. An entry's changes are those of its `eject` lines (`builder_queue::repairs`), so the ejection made under it
// ([`Ejection::repair`]) puts its task into the entry's brief.
//
// None where no such entry is open: a repair whose builder handed in every task is closed, and the ejection files a new one. An
// open entry is joined whether or not its builder runs, since one not yet briefed, or one whose builder ended, is briefed on the
// entry as it then stands.
// PROCESS: EJECTED_COMMITS_ONE_REPAIR.later_joins
// PROCESS: EJECTED_COMMITS_ONE_REPAIR.open_whether_running
fn joinable(common: &Path) -> Option<String> {
    karo_queue::builder_queue::repairs::open(common)
        .into_iter()
        .rev()
        .find(|r| r.kind == "fix" && r.why == "red" && r.batch.starts_with("check-"))
        .map(|r| r.id)
}

// The owed line's words for the repair an ejection was made under: the new `repair`, or the open one `joined` with `units`
// appended to its entry.
fn join(
    common: &Path,
    joined: Option<&str>,
    repair: &str,
    units: &[String],
) -> Result<String, String> {
    let Some(r) = joined else {
        return Ok(format!("as repair {repair}"));
    };
    crate::repairs::amend(common, r, units)?;
    Ok(format!(
        "and joined repair {r}, open for an earlier ejection (468 T200: one repair builder for promotion's ejections; its brief now names this task too, each task handed in on its own)"
    ))
}

// The owed line of change `sha`'s ejection, `said`. A repair it filed is named by its id, and its builder started by the runner
// at lane-dispatch=runner. `stands` holds its units where the change still stands on `staging`, its revert not made: its red tests are
// then run on the tip first (`tip.rs`). Where the tripwire holds such a change there is no repair to spare, so nothing is run, and the
// line names the arbiter's trigger as `held`, by which the status line says what promotion waits for (`stuck.rs` of the lane crate).
fn owe_ejected(
    t: &Tier,
    snap: &Snap,
    sha: &str,
    said: &str,
    (repair, hold): (Option<String>, Option<&str>),
    stands: Option<&[String]>,
) -> Result<(), String> {
    let mut fields =
        json!({"id": snap.id, "snapshot": snap.s, "why": RED, "change": sha, "line": said});
    if let Some(r) = &repair {
        fields["repair"] = json!(r);
    } else if stands.is_some() {
        fields["held"] = json!(hold);
    }
    match stands.filter(|_| repair.is_some()) {
        Some(units) => tip::owe(t, snap, units, &fields),
        None => crate::dispatch::builder::tier::owe(t.common, t.env, &fields).map(|_| ()),
    }
}

// A change the tripwire holds: what [`held`] says and asks of it.
struct Held<'a> {
    sha: &'a str,
    // The changes reverted with it that rest on its lines, which the ruling's repair lays back after it.
    with: Vec<String>,
    feature: &'a str,
    tasks: &'a [String],
    units: &'a [String],
    trips: &'a [Trip],
    subject: &'a str,
    trigger: &'a str,
    revert: &'a str,
    d: &'a str,
}

// The tripwire's hold at the tier (`crate::tripwire`): the change is reverted, where it can be, with no repair, its `eject` line
// naming the trigger. `make arbiter-ask` is run in the tier's tree with the two attempt files under the held task's own feature, and a
// `stop` line of the snapshot (`why` `arbiter`) is written. The lane's next step reads that line (`tripwire::awaiting`) to file
// the ruling's one repair once `make arbiter-ruled` records it. Returned are the owed line's words. The tier itself goes on
// where the change is out of `staging`. Where its revert would have reached past its own files `revert` is empty: nothing was
// reverted, and the words say so.
// PROCESS: EJECTED_COMMITS_ONE_REPAIR.others_apart
fn held(t: &Tier, snap: &Snap, tree: &Path, h: &Held) -> Result<String, String> {
    let attempt = snap.attempt.to_string_lossy();
    let files = tripwire::files(h.trips, &attempt).join(" ");
    let mut before: Vec<&str> = h.trips.iter().map(|x| x.before.batch.as_str()).collect();
    before.dedup();
    let pin = h.trips.iter().map(|x| x.n).max().unwrap_or(2);
    let tasks = h.tasks.join(" ");
    let why = format!(
        "{} {tasks} was ejected red again (pin {pin}): batch {}, then the correctness tier's snapshot {} ({}). The tier filed no second repair. Rule: continue (the work its repair then does), accept, or a process fault.",
        h.feature,
        before.join(", "),
        snap.id,
        h.units.join(", ")
    );
    let asked = crate::ask::ask_in(tree, h.feature, h.subject, &why, &files, &attempt);
    let mut out = vec![h.sha.to_owned()];
    out.extend(h.with.iter().cloned());
    line(
        t.common,
        "stop",
        &json!({"batch": snap.id, "id": snap.id, "why": "arbiter", "trigger": h.trigger, "spec": h.feature, "tasks": h.tasks,
                "held": out, "attempts": files}),
    )?;
    let done = if h.revert.is_empty() {
        "nothing reverted: it stands on staging, to be fixed on top".to_owned()
    } else {
        format!("ejected from staging by the revert {}", short(h.revert))
    };
    Ok(format!(
        "lane: the correctness tier's snapshot {} ({}) is red in {} - {} {tasks} ({}) red again (pinned before in batch {}), {done}, no repair filed: the round arbiter is owed {} - {asked}; once make arbiter-ruled records its ruling, make lane-start files its repair (why arbiter); develop at {}; its output {attempt}",
        snap.id,
        short(snap.s),
        h.units.join(", "),
        h.feature,
        short(h.sha),
        before.join(", "),
        h.trigger,
        short(h.d)
    ))
}

mod bisect;
mod contested;
mod cures;
mod filed;
mod fixed;
mod hand_ins;
pub(super) mod held;
mod known;
mod named;
mod on_top;
mod red_lines;
pub(super) mod shared;
mod shut_in;
mod stands;
mod stray;
pub(crate) mod stuck;
pub(super) mod tip;
mod unnamed;

#[cfg(test)]
mod tests;
