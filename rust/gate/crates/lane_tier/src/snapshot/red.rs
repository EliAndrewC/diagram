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
// 3. THE EJECTION is `l7r_gate_land::land::eject_revert::eject` on `staging` in the tier's tree (a revert commit, the fix repair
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
//    name is run again on `develop` alone (`rust-test CRATE=<dir>`, a `probe` line each, once a snapshot, the output
//    `check-<n>-develop.log`). A unit whose every crate is red there too is no change's own, and NO CHANGE IS EJECTED OR BISECTED for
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

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use l7r_gate_land::land::branches::{self, short, DEVELOP, STAGING};
use l7r_gate_land::land::eject_revert::{eject, stop_list, Ejected, Ejection};
use l7r_gate_land::land::fast_track::{promote, Unmoved};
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

// The spans the prefix of length `k` lies inside: none for `develop` (length 0).
fn within(spans: &[Span], k: usize) -> Vec<&Span> {
    k.checked_sub(1).map_or_else(Vec::new, |l| inside(spans, l))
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
    if let Verdict::Placed(placed) = verdict {
        let mut moved = false;
        for (i, units) in placed {
            let units: Vec<String> = units.into_iter().filter(|u| !mine(u)).collect();
            // one that waits for a repair the snapshot lacks is charged with nothing (497 T61, `red/on_top.rs`)
            let waits = held.iter().any(|(c, _)| *c == snap.chain[i]);
            if !units.is_empty() && !waits {
                moved |= one(t, snap, &hand_ins, &snap.chain[i], &units, snap.d)?;
            }
        }
        return Ok(moved);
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
    // 489 T99: a red naming no change wakes the session as its bisection starts
    if unplaced {
        unnamed::said(t, snap)?;
    }
    let repairs = waits::repaired(t.common, snap.tree, snap.chain, &pool, &lane);
    bisect(t, snap, &lane, &hand_ins, &repairs)
}

// A red found on `develop` alone (step 4): its units, the probe's output, and the `develop` repair it attaches to ([`stands`]).
struct Own {
    units: Vec<String>,
    attempt: String,
    stands: Option<stands::Stands>,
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
        let code = if here.join(dir).is_dir() {
            (t.make)(&here, &format!("rust-test CRATE={dir}"), &attempt)
        } else {
            0
        };
        line(
            t.common,
            "probe",
            &json!({"id": snap.id, "develop": snap.d, "crate": dir, "code": code, "attempt": at}),
        )?;
        if code != 0 {
            red.push(dir);
        }
    }
    let mut units: Vec<String> = Vec::new();
    for r in reds {
        let crates = r.tested_crates();
        if !crates.is_empty() && crates.iter().all(|c| red.contains(&c)) && !units.contains(&r.unit)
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

// The repairs the prefix ending at chain index `last` lacks while holding their dependents (step 2b).
fn wanting(repairs: &[Repair], last: usize) -> Vec<&Repair> {
    repairs
        .iter()
        .filter(|r| r.from <= last && last < r.to)
        .collect()
}

// The fixed parts a prefix is run with: the chain's spans, its `[blocking]` cures and its dependents' repairs.
struct With<'a> {
    spans: &'a [Span],
    cures: &'a [(usize, String)],
    repairs: &'a [Repair],
}

// Step 2: the prefixes run, `develop` moved on each green one outside a span, and the first red change ejected.
fn bisect(
    t: &Tier,
    snap: &Snap,
    lane: &[Value],
    hand_ins: &[log::HandIn],
    repairs: &[Repair],
) -> Result<bool, String> {
    let spans = spans(snap.chain, lane);
    let cures = cures(snap, lane, hand_ins);
    let with = With {
        spans: &spans,
        cures: &cures,
        repairs,
    };
    let mut d = snap.d.to_owned();
    // the last green prefix develop took, which a spec-only filing put onto develop may leave behind develop's tip (468 T192)
    let mut base = snap.d.to_owned();
    // the repairs each prefix ran with, by its length: the first red one's read below (step 2b)
    let mut repaired_at: HashMap<usize, Vec<String>> = HashMap::new();
    let found = crate::bisect::first_red(snap.chain.len(), &mut |k| {
        let (green, tree, repaired) = prefix(t, snap, &with, k, false)?;
        repaired_at.insert(k, repaired);
        let p = &snap.chain[k - 1];
        // 483 T55: at staged-to-develop a prefix has no review, so it moves no develop - the bisection only finds the red change
        if green
            && !super::review::asked_here(t.common)
            && inside(&spans, k - 1).is_empty()
            && lacking(&cures, k).is_empty()
            && wanting(repairs, k - 1).is_empty()
        {
            let now = branches::tip(&tree, DEVELOP)?.unwrap_or_else(|| d.clone());
            let to = match promote(&tree, p, &base, &now)? {
                Ok(to) => to,
                // 489 T99: the prefix stays green, `develop` waits for a later one or the next snapshot, and the search goes on
                Err(Unmoved::Conflict { stands, why }) => {
                    line(
                        t.common,
                        super::kept::KEPT,
                        &json!({"id": snap.id, "snapshot": snap.s, "prefix": p, "k": k, "stands": stands, "why": why}),
                    )?;
                    return Ok(green);
                }
                // 477 T433: develop where it stood - the prefix lacks develop's own code, no writer moved it
                Err(Unmoved::Moved(stands)) if stands == d => {
                    return Err(format!(
                        "develop {} stands unmoved, but snapshot {}'s green prefix {k} ({}) lacks its code beyond spec-only filings: staging's first-parent line does not run through develop (a clone's merge of staging taken as staging's tip, 477 T433), so the bisection cannot move develop - the tier waits for staging to move",
                        short(&stands),
                        snap.id,
                        short(p)
                    ))
                }
                Err(Unmoved::Moved(stands)) => {
                    return Err(format!(
                        "develop was moved by another writer (to {}) while snapshot {} was bisected - the correctness tier is its one writer",
                        short(&stands),
                        snap.id
                    ))
                }
            };
            line(
                t.common,
                "moved",
                // `ran`, the prefix run green (468 T194): `to` differs where a filing's merge took it, which the filings batch reads
                &json!({"id": snap.id, "snapshot": snap.s, "to": to, "from": d, "prefix": k, "ran": p}),
            )?;
            (t.refresh)(t.common);
            super::direct::after(t, &tree, snap.id, &d, &to)?;
            super::promoted::said(t, &tree, snap.id, (&d, &to))?;
            base.clone_from(p);
            d = to;
        }
        Ok(green)
    })?;
    let mut bad = &snap.chain[found];
    if let Some(repair) = red_repair(t, snap, &with, found, &repaired_at)? {
        bad = repair;
    }
    // step 2a: the first red prefix ran with a cure - run alone, green, the red is the cure's own with it
    if let Some((_, cure)) = lacking(&cures, found + 1)
        .first()
        .filter(|_| bad == &snap.chain[found])
    {
        let alone = With { cures: &[], ..with };
        if prefix(t, snap, &alone, found + 1, true)?.0 {
            bad = cure;
        }
    }
    // 477 T79: main's own red filed as before, and the snapshot's reds its prefix lacks - the hand-ins' - their own repair
    if is_merge(snap.tree, bad) {
        return hand_ins::merge_red(t, snap, lane, hand_ins, (bad, found + 1, &d)).map(|()| false);
    }
    if !ejectable(snap.tree, bad, lane) {
        return stuck::first(t, snap, hand_ins, bad, &d).map(|()| false);
    }
    one(t, snap, hand_ins, bad, snap.red, &d)
}

// Step 2b's charge: the first red prefix, of length `found + 1`, ran with a dependency's repair - the red is the repair's where the
// repair did not apply there (`repaired_at` its runs' repairs by length), or where the prefix just before its dependent (`develop`,
// for the chain's first) is red with the repair alone (lane-115's tier review, f167): the dependent, held under 470 T36, is never
// charged for its repair's red.
fn red_repair<'a>(
    t: &Tier,
    snap: &Snap,
    with: &With<'a>,
    found: usize,
    repaired_at: &HashMap<usize, Vec<String>>,
) -> Result<Option<&'a String>, String> {
    for r in wanting(with.repairs, found) {
        let c = &r.commit;
        let by_itself = [Repair {
            from: 0,
            to: usize::MAX,
            ..r.clone()
        }];
        // an unreverted change's repair is written over that change: run with it, not before it (497 T61)
        let k = if r.own { r.from + 1 } else { r.from };
        let only = With {
            cures: &[],
            repairs: &by_itself,
            ..*with
        };
        if !repaired_at.get(&(found + 1)).is_some_and(|r| r.contains(c))
            || !prefix(t, snap, &only, k, true)?.0
        {
            return Ok(Some(c));
        }
    }
    Ok(None)
}

// The chain's `[blocking]` hand-ins a prefix lacking one runs with (step 2a): each one's index and commit, oldest first.
fn cures(snap: &Snap, lane: &[Value], hand_ins: &[log::HandIn]) -> Vec<(usize, String)> {
    super::direct::blocking(snap.tree, snap.s, snap.chain, hand_ins)
        .into_iter()
        .filter_map(|(_, c)| {
            let i = snap.chain.iter().position(|x| *x == c)?;
            ejectable(snap.tree, &c, lane).then_some((i, c))
        })
        .collect()
}

// The cures the prefix of length `k` lacks: those after its last commit.
fn lacking(cures: &[(usize, String)], k: usize) -> Vec<&(usize, String)> {
    cures.iter().filter(|(i, _)| *i >= k).collect()
}

// One prefix of length `k` run (step 2), each repair it wants applied (step 2b) and each cure it lacks (step 2a; `alone`, the
// first red prefix's run again without them, or a repair's run alone, its attempt file `-alone`): whether it was green, the tier's
// tree, left clean at the prefix, and the repairs applied. Length 0 is `develop`, run with every repair `with` holds.
fn prefix(
    t: &Tier,
    snap: &Snap,
    with: &With,
    k: usize,
    alone: bool,
) -> Result<(bool, PathBuf, Vec<String>), String> {
    let With {
        spans,
        cures,
        repairs,
    } = *with;
    let began = (t.now)();
    let p = k.checked_sub(1).map_or(snap.d, |l| snap.chain[l].as_str());
    let tree = (t.tree)(p)?;
    let applied: Vec<String> = within(spans, k)
        .iter()
        .map(|(_, e, _, r)| apply_revert(&tree, e, r).map(|()| r.clone()))
        .collect::<Result<_, _>>()?;
    let mut repaired: Vec<String> = Vec::new();
    let want = k
        .checked_sub(1)
        .map_or_else(|| repairs.iter().collect(), |l| wanting(repairs, l));
    for Repair { commit: c, .. } in want {
        if repaired.contains(c) {
            continue;
        }
        if git(&tree, &["cherry-pick", "--no-commit", "-X", "theirs", c]).is_some() {
            repaired.push(c.clone());
            continue;
        }
        // a repair that does not apply here is left out, as a cure is: the tree back at the prefix, its reverts and repairs again
        back(&tree, spans, k, &repaired)?;
    }
    let mut picked: Vec<String> = Vec::new();
    for (_, c) in lacking(cures, k) {
        // `-X theirs`: a hunk that conflicts takes the cure's side - hand-ins append to the same tasks.md, so a plain pick of
        // the cure onto a prefix lacking an earlier box conflicts there (found by this task's test)
        if git(&tree, &["cherry-pick", "--no-commit", "-X", "theirs", c]).is_some() {
            picked.push(c.clone());
            continue;
        }
        // a cure that does not apply here is left out: the tree back at the prefix, its reverts, repairs and earlier cures applied
        // again
        back(&tree, spans, k, &repaired)?;
        for done in &picked {
            let _ = git(&tree, &["cherry-pick", "--no-commit", "-X", "theirs", done]);
        }
    }
    let name = if alone {
        format!("{}-p{k}-alone.log", snap.id)
    } else {
        format!("{}-p{k}.log", snap.id)
    };
    let attempt = snap.attempt.with_file_name(name);
    std::fs::File::create(&attempt).map_err(|e| format!("lane: {}: {e}", attempt.display()))?;
    let mut red = Vec::new();
    let mut code = 0;
    for target in t.checks {
        let c = (t.make)(&tree, target, &attempt);
        // a reported check's red turns no prefix red (464 T150): the bisection would charge it to the first change that runs it
        if c != 0 && !REPORTED.contains(&target.as_str()) {
            red.push(target.clone());
            if code == 0 {
                code = c;
            }
        }
    }
    let _ = git(&tree, &["reset", "-q", "--hard"]);
    let minutes = (((t.now)() - began) / 6.0).round() / 10.0;
    line(
        t.common,
        "run",
        &json!({"id": snap.id, "snapshot": snap.s, "prefix": p, "k": k, "code": code, "red": red, "minutes": minutes,
                "attempt": attempt.to_string_lossy(), "reverted": applied, "repaired": repaired, "cured": picked, "alone": alone}),
    )?;
    Ok((code == 0, tree, repaired))
}

// A pick that stopped undone: the tree back at the prefix of length `k`, its spans' reverts and the repairs `repaired` applied
// again.
fn back(tree: &Path, spans: &[Span], k: usize, repaired: &[String]) -> Result<(), String> {
    let _ = git(tree, &["cherry-pick", "--abort"]);
    let _ = git(tree, &["reset", "-q", "--hard"]);
    for (_, e, _, r) in within(spans, k) {
        apply_revert(tree, e, r)?;
    }
    for done in repaired {
        let _ = git(tree, &["cherry-pick", "--no-commit", "-X", "theirs", done]);
    }
    Ok(())
}

// The revert `r` of the ejected commit `e` applied uncommitted in `tree` (step 2): its own diff picked, else `e` reverted.
fn apply_revert(tree: &Path, e: &str, r: &str) -> Result<(), String> {
    if git(tree, &["cherry-pick", "--no-commit", r]).is_some() {
        return Ok(());
    }
    let _ = git(tree, &["cherry-pick", "--abort"]);
    let _ = git(tree, &["reset", "-q", "--hard"]);
    if git(tree, &["revert", "--no-commit", e]).is_some() {
        return Ok(());
    }
    let _ = git(tree, &["revert", "--abort"]);
    let _ = git(tree, &["reset", "-q", "--hard"]);
    Err(format!(
        "neither the revert {} nor a revert of {} applies at this prefix - the bisection cannot run it without that change's code",
        short(r),
        short(e)
    ))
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
        .and_then(|h| l7r_gate_task::tick::spec_dir(&tree, &h.feature))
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
        owners: Vec::new(),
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
    let whose = format!("{feature} {} ({})", tasks.join(" "), short(sha));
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
            revert, trigger, ..
        } => (
            true,
            held(t, snap, &tree, &Held {
                sha,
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
    line(
        t.common,
        "stop",
        &json!({"batch": snap.id, "id": snap.id, "why": "arbiter", "trigger": h.trigger, "spec": h.feature, "tasks": h.tasks,
                "held": [h.sha], "attempts": files}),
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

mod hand_ins;
mod on_top;
mod stands;
pub(crate) mod stuck;
mod unnamed;

#[cfg(test)]
mod tests;
