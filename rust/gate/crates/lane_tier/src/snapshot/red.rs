// A RED SNAPSHOT (feature 461 T137, plan D21 steps 1 and 2; FR-012): what the correctness tier does where a snapshot's checks end
// red, in place of T135's one owed line with `develop` left behind (2026-11-28: five snapshots behind until the reds were fixed by
// hand).
//
// 1. PLACED FROM THE RECORD, as the lane places a batch's red (`crate::attribute`, as it is): the red Phase lines of the run's
//    span in the tier's tree (every event log of the clone's `l7r-events/`, the checks running under no feature of their own), the
//    attempt file's own red lines, each read against the chain's hand-ins - a change's paths its commit's against its first
//    parent, its tasks its hand-in's (the pool log's `done` line). A merge that took main, a change already ejected and a revert
//    the tier made are given no paths: no red is placed on them. Every placed change is ejected (`why` `red`, its units).
// 2. ELSE BISECTED BY PREFIX over the first-parent chain `develop`..S (`crate::bisect`): each prefix run as the snapshot was, its
//    own `run` line (`prefix`, `k`) and attempt file (`check-<n>-p<k>.log`), and a GREEN prefix moves `develop` to its last commit
//    at once (a `moved` line with `prefix`) - but never to a commit INSIDE A SPAN, between an earlier ejected commit and the revert
//    that ejected it (the revert lines of the lane's log on `staging`): such a prefix is run with that revert applied uncommitted
//    (`git cherry-pick --no-commit` of the revert, else `git revert --no-commit` of the ejected commit), and `develop` is not moved
//    there. The first red prefix's last commit is the failing change, ejected `why` `red`, its units the red targets.
//    The search ENDS WITH NOTHING EJECTED as soon as a hand-in on `staging` that names the red mends it (497 T78, `red/fixed.rs`).
//    It ENDS too where a prefix is red on another case of a hook suite the snapshot was red in (501 T03, `red/stray.rs`): the
//    snapshot's red checks run once more, held only where a case fails twice, else ended as a green snapshot.
//    A prefix red in other tests than the snapshot's alone is NOT RED for the search (501 T59, `red/bisect.rs`): a later change cured
//    them, `develop` not moved to it.
//
// 2b. A PREFIX BETWEEN A DEPENDENT AND ITS DEPENDENCY'S REPAIR (470 T63; `super::waits::repaired`): a hand-in built on a change
//    ejected since waits for that change's repair (470 T36), but once the repair is on the chain a red for another change bisects
//    prefixes ending at the dependent or after it and before the repair, which lack the dependency. Such a prefix is run with the
//    repair applied uncommitted (`git cherry-pick --no-commit -X theirs`, after the spans' reverts; one that does not apply is left
//    out, its run line's `repaired` lacking it), and `develop` is moved to none of them. Where the first red prefix ran with a
//    repair, the red is the REPAIR's - the dependent, held under 470 T36, never charged for it (lane-115's tier review, f167) -
//    when the repair did not apply there, or when the prefix just before its dependent (`develop`, for the chain's first) is red
//    with the repair alone applied (`check-<n>-p<i>-alone.log`).
//
// 2c. A RED CHANGE WHOSE REVERT COULD NOT BE MADE (497 T61; `super::unreverted`): a red unit whose every failing case that change's repair
//    names is placed on no other change (`red/on_top.rs`), and a prefix between it and its repair runs with the repair applied, as
//    2b's does; its repair is charged where the prefix ending at the change is red with the repair alone applied.
//
// 2a. A PREFIX LACKING A `[blocking]` HAND-IN of the chain (468 T47; `direct::blocking`, not ejected, no merge) is run with that
//    hand-in's commit applied uncommitted (`git cherry-pick --no-commit -X theirs`; one that does not apply is left out, its run line saying
//    so by its absence from `cured`), and `develop` is moved to none of them: a red only the blocking change cures - `develop`'s
//    own, the reason it is blocking - is red in every prefix before it, so the bisection would charge the first change of the chain
//    with it (468 T44's taken-first prefix, red for an earlier change's own red). Where the first red prefix ran with a cure, it is
//    run once more WITHOUT it (`check-<n>-p<k>-alone.log`): green alone, the red is the blocking change's own with that prefix, and
//    the blocking change is the one ejected - so a blocking hand-in that is itself red is still charged, not the change before it.
// 3. THE EJECTION is `l7r_gate_land_carry::eject_revert::eject` on `staging` in the tier's tree (a revert commit, the fix repair
//    filed before its `eject` line - a pin, `crate::tripwire`'s count by task, the `eject` line's `batch` the snapshot's id), and
//    ONE `owed` line an ejection. A merge that took main found red by the bisection is no change to eject: ONE `integrate` entry
//    `why` `main` (its `batch` `main-<the merge>`) and its owed line, `develop` left at the last green prefix; the snapshot's reds
//    that merge's prefix is not red in are the hand-ins', ONE repair of their own at `staging`'s tip, and a merge whose repair was
//    handed in is filed no more, its red the hand-ins' too (477 T79, `hand_ins.rs`). A red the bisection
//    lands on a change it cannot eject (an earlier ejected commit or a tier's revert) ejects nothing: its reds' own sources are named,
//    the round arbiter asked once, and no later snapshot whose chain holds that change is bisected again (468 T76, `stuck.rs`).
//    ONE REPAIR FOR PROMOTION'S EJECTIONS (468 T200, [`joinable`]): while a red ejection's repair is open, a later one - the same
//    snapshot's re-check or a later snapshot's - JOINS it (its `eject` line naming it, its units appended), no second entry or
//    builder; each task is handed in on its own, the entry open until all are.
//
// 4. A RED THAT IS DEVELOP'S OWN (464 T103; the GM 2026-11-30: "a single builder tasked with \"do everything necessary to reconcile
//    these issues and land everything\""): before any placement's ejection or bisection, each crate the snapshot's red `test` units
//    name is run again on `develop` alone ([`probe`], a `probe` line each, once a snapshot, the output
//    `check-<n>-develop.log`), always FRESH, never on a kept green (501 T60). A unit whose every crate is red there too - in a test the snapshot fails, where both name their tests
//    (501 T59) - is no change's own, and NO CHANGE IS EJECTED OR BISECTED for
//    it (468 T156, the round arbiter's ruling `ask:tier-463-T149-T153-T155-stuck`): its red is owed as ONE `develop` repair - an
//    `integrate` entry `why` `develop`, nothing ejected, held under `main` by the queue - the open one whose units meet its own where
//    it stands (a line that owes nothing), else filed; its builder fixes develop's red and hands it in on `staging`, and the next
//    snapshot is cut with every staging change. A placed change is ejected for its other units alone; with any unit develop's own,
//    nothing is bisected (a bisection rests on a green `develop`). WHY: 464 T90's two land tests, red on `develop` since T81, charged
//    T621 at check-192 and T82 at check-195, a repair each; then 464 T103's ejection under one repair still took innocent changes
//    out - 2026-12-05 check-1027/1028, develop red alone on land's `carry_done` pin, ejected 463 T149-T155 (r219) and T154 (r220),
//    held the staged cure behind the ejected T154 and bisected onto the first ejection, about 21 minutes and an arbiter ask. Only
//    a crate's `test` unit is probed (a lint, a failing test's file or a hook suite is read as before), and only a crate `develop`
//    holds.
//
// After an ejection the caller runs the snapshot again over `staging` as it now stands, without the change (`super::step`).

use std::path::{Path, PathBuf};

use l7r_gate_land_base::branches::{short, STAGING};
use l7r_gate_land_carry::eject_revert::{eject, resting, stop_list, Ejected, Ejection};
use l7r_lane::lane_log::{ejected, write};
use serde_json::{json, Value};

use super::waits::{self, Repair};
use super::{unreverted, Tier, RED, REPORTED, REPORTED_STEPS};
use crate::attribute::{self, Change, Red, Verdict};
use crate::log;
use crate::place::Place;
use crate::tier::{line, DEVELOP_RED};
use crate::tripwire::{self, Trip};

// The events directory of the clone's common git directory (`event_log_hooks::log_path_in` with no `L7R_EVENTS_DIR`).
const EVENTS_DIR: &str = "l7r-events";

// A red snapshot as its run left it.
pub(super) struct Snap<'a> {
    pub id: &'a str,
    pub s: &'a str,
    pub d: &'a str,
    pub tree: &'a Path,
    pub attempt: &'a Path,
    pub span: (&'a str, &'a str),
    pub red: &'a [String],
    pub chain: &'a [String],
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

// Whether a change of the chain can be placed or ejected: no merge, not ejected, no revert of the tier's.
pub(super) fn ejectable(tree: &Path, sha: &str, lane: &[Value]) -> bool {
    !is_merge(tree, sha) && !ejected(sha, lane) && !reverts(lane).iter().any(|r| log::names(sha, r))
}

// The chain's changes as attribution reads them (the module's doc, step 1).
fn changes(tree: &Path, chain: &[String], lane: &[Value], hand_ins: &[log::HandIn]) -> Vec<Change> {
    chain
        .iter()
        .map(|c| {
            let files = if ejectable(tree, c, lane) {
                git(
                    tree,
                    &["diff-tree", "--no-commit-id", "--name-only", "-r", c],
                )
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect()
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

// The words an ejection's owed line names its change by (499 T67): its hand-in's feature and tasks, or, where no hand-in names
// it, the lane repair whose `done` line does (`main r674`: no `handed_in`, so no hand-in of [`log::hand_ins`]), else `a change no
// done line names`. WHY: check-3432 (2026-12-21T00:27:55Z) said `-   (d261d1567f) ejected` for r674's commit.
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
    l7r_lane::lane_log::hand_ins_and_fix_ups(&crate::log::pool(common))
        .into_iter()
        .rev()
        .find(|d| log::names(&d.commit, sha))
        .and_then(|d| Some(format!("{} {}", d.feature, d.repair_of?)))
        .unwrap_or_else(|| "a change no done line names".to_owned())
}

fn hand_in<'a>(hand_ins: &'a [log::HandIn], sha: &str) -> Option<&'a log::HandIn> {
    hand_ins.iter().rev().find(|h| log::names(&h.commit, sha))
}

// The red Phase lines of the clone's event logs inside `span` (the module's doc, step 1), the only lines [`attribute::reds`] reads
// of them: the reds are those of the run's span and tree. Read a line at a time, each other line dropped as it is read (470 T43:
// every line of the logs, 246 MB on 2026-12-02, parsed and held at once took the tier's runner from 37 MB to 1.3-1.7 GiB resident
// after each red snapshot's `attribute`, and the allocator kept it until the runner's next exec; 3,516 samples 2026-12-01..02,
// `docs/records/measurements/2026-12-02/470-t40-mem-peaks/results.md`).
fn events(common: &Path, span: (&str, &str)) -> Vec<Value> {
    let Ok(dir) = std::fs::read_dir(common.join(EVENTS_DIR)) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = dir
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    files.sort();
    files
        .iter()
        .filter_map(|f| std::fs::File::open(f).ok())
        .flat_map(|f| std::io::BufRead::lines(std::io::BufReader::new(f)).map_while(Result::ok))
        // a cheap test first: most lines are no Phase line, and are never parsed
        .filter(|l| l.contains("Phase"))
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .filter(|e| red_in(e, span))
        .collect()
}

// A red Phase line whose `t0` and `t1` lie inside `span` (`attribute`'s own test of a span, its tree's left to it).
fn red_in(e: &Value, span: (&str, &str)) -> bool {
    let t1 = e["t1"].as_str().unwrap_or_default();
    e["ev"] == "Phase"
        && e["code"] != 0
        && e["t0"].as_str().unwrap_or_default() >= span.0
        && !t1.is_empty()
        && t1 <= span.1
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
    let output = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    let events = events(t.common, snap.span);
    let place = Place::read(snap.tree, &events);
    let mut reds = attribute::reds(&events, snap.span, &place, &output);
    // a reported check's red is placed on no change (464 T150)
    reds.retain(|r| !REPORTED_STEPS.iter().any(|s| r.of_step(s)));
    // 497 T61: a unit whose failing cases an unreverted change's repair names is that change's, no other's
    let unreverted = unreverted::standing(t.common, snap.chain, &pool, &lane);
    let theirs = on_top::take(t.common, &lane, &unreverted, &output, &mut reds);
    on_top::said(t, snap, &theirs)?;
    // one whose repair the snapshot holds is left to the bisection, which tells the repair from a later change that broke the case again
    let mended = theirs.iter().any(|(u, _)| u.fixed.is_some());
    if !theirs.is_empty() && reds.is_empty() && !mended {
        return Ok(false);
    }
    let held: Vec<(String, String)> =
        waits::all(t.common, snap.tree, snap.s, snap.chain, &pool, &lane)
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
    // step 4 (468 T156): develop's own red owes its one repair and ejects and bisects nothing for its units
    let own = develops(t, snap, &reds)?;
    if let Some(o) = &own {
        owe_develop(t, snap, o)?;
    }
    let mine = |u: &String| own.as_ref().is_some_and(|o| o.units.contains(u));
    let repairs = waits::repaired(t.common, snap.tree, snap.chain, &pool, &lane);
    // 499 T04: a suite's red the record placed but that stands before its change is bisected for, that change not ejected
    let mut spared: Vec<String> = Vec::new();
    if let Verdict::Placed(placed) = verdict {
        let placed = placed
            .into_iter()
            .map(|(i, units)| (i, units.into_iter().filter(|u| !mine(u)).collect()))
            .collect();
        let (moved, before) = charge(t, snap, (&lane, &hand_ins, &repairs), &held, placed)?;
        if moved || before.is_empty() {
            return Ok(moved);
        }
        for u in before.iter().flat_map(|(_, u)| u) {
            if !spared.contains(u) {
                spared.push(u.clone());
            }
        }
        // a bisection rests on a green develop: the suites asked of it too, where no change spared them at it already
        let on_develop = match before.iter().find(|(i, _)| *i == 0) {
            Some((_, units)) => units.clone(),
            None => bisect::stands_before(t, snap, (&lane, &hand_ins, &repairs), 0, &spared)?,
        };
        if !on_develop.is_empty() {
            return develop_suites(t, snap, &on_develop).map(|()| false);
        }
    }
    // a bisection rests on a green develop: with develop red in the snapshot's red unit it would charge the chain's first change
    if own.is_some() {
        return Ok(false);
    }
    // a chain that holds a change an earlier bisection was stuck on is not bisected again (468 T76, `stuck.rs`)
    if let Some(stuck) = stuck::standing(&lane, snap.chain) {
        return stuck::again(t, snap, &hand_ins, &stuck).map(|()| false);
    }
    if !held.is_empty() {
        return on_top::held(t, snap, &held).map(|()| false);
    }
    // 497 T78: one mended on `staging` since the snapshot was cut is the next snapshot's, nothing bisected
    let units: Vec<String> = if spared.is_empty() {
        reds.iter().map(|r| r.unit.clone()).collect()
    } else {
        spared
    };
    if let Some(f) = fixed::on_staging(t.common, snap, &units) {
        return fixed::said(t, snap, &f).map(|()| false);
    }
    // 489 T99: a red naming no change wakes the session as its bisection starts
    if unplaced {
        unnamed::said(t, snap)?;
    }
    bisect::bisect(t, snap, &lane, &hand_ins, &repairs, &units)
}

// The units placed on each change, by its index in the chain.
type Placed = Vec<(usize, Vec<String>)>;

// STEP 1's CHARGE: each change the record `placed` its units on ejected for them (`one`), but one that waits for a repair the snapshot
// lacks (497 T61, `red/on_top.rs`), and a hook suite's red that stands on the prefix before its change too, each suite run by name
// (499 T04, `named.rs`): that unit spared, a `spared` line saying so, and the change ejected for its other units alone. Whether
// `staging` moved, and the spared units by their change's chain index.
fn charge(
    t: &Tier,
    snap: &Snap,
    ctx: (&[Value], &[log::HandIn], &[Repair]),
    held: &[(String, String)],
    placed: Placed,
) -> Result<(bool, Placed), String> {
    let mut moved = false;
    let mut spared = Vec::new();
    for (i, mut units) in placed {
        let waits = held.iter().any(|(c, _)| *c == snap.chain[i]);
        if units.is_empty() || waits {
            continue;
        }
        let before = bisect::stands_before(t, snap, ctx, i, &units)?;
        if !before.is_empty() {
            line(
                t.common,
                "spared",
                &json!({"id": snap.id, "snapshot": snap.s, "change": snap.chain[i], "units": before, "k": i,
                        "attempt": bisect::before_attempt(snap, i).to_string_lossy()}),
            )?;
            units.retain(|u| !before.contains(u));
            spared.push((i, before));
        }
        if !units.is_empty() {
            moved |= one(t, snap, ctx.1, &snap.chain[i], &units, snap.d)?;
        }
    }
    Ok((moved, spared))
}

// A suite's red that stands on `develop` itself, the chain's first change spared it (499 T04): develop's own red (step 4), owed as its
// one repair, nothing ejected or bisected.
fn develop_suites(t: &Tier, snap: &Snap, units: &[String]) -> Result<(), String> {
    let own = Own {
        units: units.to_vec(),
        attempt: bisect::before_attempt(snap, 0)
            .to_string_lossy()
            .into_owned(),
        stands: stands::on(t.common, snap.tree, snap.s, DEVELOP_RED, units),
    };
    owe_develop(t, snap, &own)
}

// A red found on `develop` alone (step 4): its units, the probe's output, and the `develop` repair it attaches to ([`stands`]).
struct Own {
    units: Vec<String>,
    attempt: String,
    stands: Option<stands::Stands>,
}

// The probe's target for the crate at `dir`, run FRESH (`L7R_RUST_FRESH`): it asks whether `develop` is red now, here, and a kept green
// answers another question. WHY (501 T60): a green is keyed by what the crate builds from and declares it reads, which holds nothing
// of the host; check-3488 (2026-12-21T21:40:41Z) read run_state green on `develop` from a run 7 hours old, though its stall watchdog
// test read the host's `/proc` and was red there, so the bisection blamed the batch and develop's own red was owed to no one.
fn probe(dir: &str) -> String {
    format!("rust-test CRATE={dir} L7R_RUST_FRESH=1")
}

// STEP 4's PROBE: the red `test` units of the snapshot whose every crate is red on `develop` alone too (468 T156: asked before
// placement and bisection alike); none where no unit is - a unit no crate's `test`, a crate `develop` does not hold, a probe green.
// Each crate is probed once a snapshot, in one tree brought once.
fn develops(t: &Tier, snap: &Snap, reds: &[Red]) -> Result<Option<Own>, String> {
    let attempt = snap
        .attempt
        .with_file_name(format!("{}-develop.log", snap.id));
    let at = attempt.to_string_lossy().into_owned();
    let mut tree: Option<PathBuf> = None;
    // every crate a red `test` unit names, once, in the order the reds name them
    let mut dirs: Vec<&String> = Vec::new();
    for d in reds.iter().flat_map(Red::tested_crates) {
        if !dirs.contains(&d) {
            dirs.push(d);
        }
    }
    let mut red: Vec<&String> = Vec::new();
    for dir in dirs {
        let here = match &tree {
            Some(p) => p.clone(),
            None => tree.insert((t.tree)(snap.d)?).clone(),
        };
        // a crate the change itself makes is no red of develop's
        // 501 T04: the probe timed as a check is
        let (code, minutes) = if here.join(dir).is_dir() {
            let (c, said) = super::timed(t, &here, &probe(dir), &attempt);
            (c, said["minutes"].clone())
        } else {
            (0, Value::from(0.0))
        };
        line(
            t.common,
            "probe",
            &json!({"id": snap.id, "develop": snap.d, "crate": dir, "code": code, "minutes": minutes, "attempt": at}),
        )?;
        if code != 0 {
            red.push(dir);
        }
    }
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    let (whole, probed) = (read(snap.attempt), read(&attempt));
    let mut units: Vec<String> = Vec::new();
    for r in reds {
        let crates = r.tested_crates();
        if !crates.is_empty()
            && crates.iter().all(|c| red.contains(&c))
            && !units.contains(&r.unit)
            // 501 T59: develop red in another test of the crate alone, one the snapshot cures, does not hold the snapshot's red
            && !attribute::another_of(&whole, &probed, &r.unit)
        {
            units.push(r.unit.clone());
        }
    }
    if units.is_empty() {
        return Ok(None);
    }
    let stands = stands::on(t.common, snap.tree, snap.s, DEVELOP_RED, &units);
    Ok(Some(Own {
        units,
        attempt: at,
        stands,
    }))
}

// STEP 4's REPAIR (468 T156): develop's own red `own` owed as its ONE repair - an `integrate` entry `why` `develop`, no change
// ejected, held under `main` by the queue (`staged::main_open`), its builder handing in one ordinary commit on `staging` - filed
// with its owed line, its builder started by the runner (468 T98); where a `develop` repair open, or handed in since the snapshot was
// cut (489 T77, [`stands`]), already names one of its units, a line that owes nothing (`info`), no second builder.
fn owe_develop(t: &Tier, snap: &Snap, own: &Own) -> Result<(), String> {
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
            &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "repair": r.id, "line": said, "info": true}),
        );
    }
    let repair = write::file(
        t.common,
        &l7r_gate_core::record::repo::utc_now(),
        &write::Entry {
            feature: String::new(),
            tasks: Vec::new(),
            kind: l7r_queue::builder_queue::repairs::INTEGRATE.to_owned(),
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
    crate::dispatch::builder::tier::owe(
        t.common,
        t.env,
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "repair": repair, "line": said}),
    )
    .map(|_| ())
}

// A merge that took main found red (step 3): one `integrate` entry `why` `main` and its owed line.
fn main_red(t: &Tier, snap: &Snap, merge: &str, d: &str) -> Result<(), String> {
    let now = l7r_gate_core::record::repo::utc_now();
    let repair = write::file(
        t.common,
        &now,
        &write::Entry {
            feature: String::new(),
            tasks: Vec::new(),
            kind: l7r_queue::builder_queue::repairs::INTEGRATE.to_owned(),
            ejected: Vec::new(),
            batch: format!("main-{merge}"),
            why: "main".to_owned(),
            units: snap.red.to_vec(),
            attempt: snap.attempt.to_string_lossy().into_owned(),
        },
    )?;
    // 468 T141: the same red as an earlier red merge's repair still open - this one mooted, no builder, a line that owes nothing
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
    // 468 T98: its builder started by the runner at lane-dispatch=runner
    crate::dispatch::builder::tier::owe(
        t.common,
        t.env,
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "repair": repair, "line": said}),
    )
    .map(|_| ())
}

// The change `sha` ejected from `staging` (step 3) and its one owed line: true where `staging` moved. A red of `develop`'s own never
// reaches here (step 4, 468 T156).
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
        .and_then(|h| l7r_gate_task_base::place::spec_dir(&tree, &h.feature))
        .and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned()))
        .unwrap_or_default();
    // the tripwire by task (461 T180): a task this ejection pins a second time is held for the round arbiter, not filed again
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
    // 468 T200: an open repair of the tier's red ejections is joined, its units grown, no second entry or builder
    let joined = trips.is_empty().then(|| joinable(t.common)).flatten();
    let e = Ejection {
        repair: joined.clone(),
        ..e
    };
    let now = l7r_gate_core::record::repo::utc_now();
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
            true,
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
                // 477 T586: a few, how many more and the file of them all, as its entry's attempt names them
                stop_list(t.common, &e, &stops)?,
                short(d),
                snap.attempt.display()
            ),
            Some(repair),
        ),
        // ALREADY REVERTED (477 T467): an earlier ejection took its code out of staging - settled, said once, nothing owed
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
    owe_ejected(t, snap, sha, &said, repair)?;
    Ok(moved)
}

// ONE REPAIR FOR PROMOTION'S EJECTIONS (468 T200; the GM 2026-12-05, `docs/process/process-decisions.md`, "One repair builder for
// promotion's ejected commits": "all of the correctness checks are fundamentally things that have the same shape of repair"): the
// open repair a later red ejection of the tier's joins - the newest open `fix` entry `why` `red` of a tier snapshot (`check-<n>`),
// the same snapshot's re-check or a later snapshot's. Its entry's changes are its `eject` lines' (`builder_queue::repairs`), so
// the ejection made under it ([`Ejection::repair`]) names its task in the entry's brief; each task's hand-in answers its own,
// the entry open until every one is in. None where no such entry is open: a repair whose builder handed in every task is closed
// and the ejection files a new one. DECISION (the easier route): joined while the entry is OPEN, whether or not its builder runs,
// since one not yet briefed, or ended with the entry open, is briefed on the entry as it then stands.
fn joinable(common: &Path) -> Option<String> {
    l7r_queue::builder_queue::repairs::open(common)
        .into_iter()
        .rev()
        .find(|r| r.kind == "fix" && r.why == "red" && r.batch.starts_with("check-"))
        .map(|r| r.id)
}

// The owed line's words for the repair an ejection was made under: the new `repair`, or the open one `joined` with `units`
// appended to its entry (468 T200).
//
// # Errors
//
// The entry that could not be amended.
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

// The owed line of change `sha`'s ejection, `said`; a repair it filed carries its id, its builder started by the runner at
// lane-dispatch=runner (468 T98).
fn owe_ejected(
    t: &Tier,
    snap: &Snap,
    sha: &str,
    said: &str,
    repair: Option<String>,
) -> Result<(), String> {
    let mut fields =
        json!({"id": snap.id, "snapshot": snap.s, "why": RED, "change": sha, "line": said});
    if let Some(r) = repair {
        fields["repair"] = json!(r);
    }
    crate::dispatch::builder::tier::owe(t.common, t.env, &fields).map(|_| ())
}

// A change the tripwire holds (461 T180): what [`held`] says and asks of it.
struct Held<'a> {
    sha: &'a str,
    // The changes reverted with it that rest on its lines, which the ruling's repair lays back after it (497 T87).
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

// THE TRIPWIRE'S HOLD AT THE TIER (461 T180, `crate::tripwire`'s doc): the change reverted with no repair (its `eject` line naming
// the trigger), `make arbiter-ask` run in the tier's tree with the two attempt files under the held task's own feature, and a
// `stop` line of the snapshot (`why` `arbiter`) - the line the lane's next step reads (`tripwire::awaiting`) to file the ruling's
// one repair once `make arbiter-ruled` records it; the owed line's words, returned. The tier itself goes on: the change is out
// of `staging`.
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
    Ok(format!(
        "lane: the correctness tier's snapshot {} ({}) is red in {} - {} {tasks} ({}) red again (pinned before in batch {}), ejected from staging by the revert {}, no repair filed: the round arbiter is owed {} - {asked}; once make arbiter-ruled records its ruling, make lane-start files its repair (why arbiter); develop at {}; its output {attempt}",
        snap.id,
        short(snap.s),
        h.units.join(", "),
        h.feature,
        short(h.sha),
        before.join(", "),
        short(h.revert),
        h.trigger,
        short(h.d)
    ))
}

mod bisect;
mod fixed;
mod hand_ins;
mod named;
mod on_top;
mod stands;
mod stray;
pub(crate) mod stuck;
mod unnamed;

#[cfg(test)]
mod tests;
