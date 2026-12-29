// A repair `staging` no longer needs. Before the builder of a red repair is started, the repair's red tests are run afresh on
// `staging`'s tip, in the tier's own tree. `staging` moves on while a snapshot is run and bisected, so a red may be mended by the time
// its repair is filed, and a builder would compile its crates only to see its tests pass. The landing tier asks the same of a batch's
// red (`lane_snapshot`'s `recheck.rs`).
//
// - Which repairs: those whose red code stands on `staging`. That is a change whose revert could not be made, `develop`'s own red, and
//   the hand-ins' red behind a merge of main. Never a change its revert took out: its tests pass on `staging` because it is gone, and
//   closing its repair would lose it. Nor a red merge of main: one entry stands for a merge and is never filed twice, so a red that
//   came back would have no repair.
// - What is run ([`targets`]): each crate its reds name, `rust-test` asked fresh, and its red hook suites by name. A kept green is no
//   evidence, since it says nothing of the machine the test runs on now. A red check of the quick kind (`order.rs`) is run itself, before
//   them: it takes seconds, whatever file mends it.
// - Where nothing is run: a red no such run answers (a lint, a guard message), or a red target none of
//   whose reds was read. The list is then not known whole, and the builder is started.
// - Green: a `recheck` line (`code` 0), the repair answered moot (`crate::moot`, by its own evidence), and an `owed` line that owes
//   nothing. The tip may be the snapshot itself: a red that does not come back there is the machine's or a flake's, and a builder
//   would find nothing either.
// - Red, at the first red target, or anything that cannot be asked or closed: the builder is started as ever.
//
// [`mends`] asks the same of the snapshot's whole red while it is searched and before a change is charged, so that a fix on `staging`
// ends the search whoever wrote it and whatever its subject says. It is asked only where `staging` has moved, since the snapshot or
// since the last tip tried for it, in a crate or a suite of the red, or at all where a quick check is red: a tip is tried once, and an
// unrelated commit costs seconds at most.
//
// [`beside`] asks it of one change's own red, just before that change is ejected, where a commit that came onto `staging` since the snapshot
// touches the change's files. Such a commit may be the change's mend, and the ejection would take it out as well (check-3953, 2026-12-25).
// Here a red that no short run answers is asked by its whole check: that costs one prefix more, and the ejection it may spare a repair.
//
// [`reasked`] asks it once more of a repair still open: at each step of the tier, each red change left on `staging` whose repair no
// hand-in answers, over the runs its last `recheck` line names, where `staging` has moved in them since. A mend filed by hand after the
// repair was, with nothing in it that names the repair, is thus seen by the lane, and the snapshots that wait for the repair go on
// (r724's stood 8 minutes until a moot by hand, 2026-12-26). It is not asked while a builder works on the repair, whose hand-in answers it.
// Where a stop of the lane fell between a green line and its moot, the next step asks again.
//
// `develop`'s own red and the hand-ins' are asked so too, wherever `staging` has moved in more than specs, since they hold every snapshot
// ([`stands`]) and a mend may lie in a crate theirs is built on. They are asked while a builder works on the repair as well: a green then lets the
// snapshots go on, and the repair is left to its builder. One of `develop`'s that a batch is promoted with holds none (`shared.rs`), and is
// asked as a red change's is.
//
// [`left`] tells which runs of the red a search did not answer, [`asked`] asks those on the tip before they are searched for, and [`known`]
// those an open task is filed for (`filed.rs`): red, the task is their repair, and they hold the snapshots as `develop`'s own red does.
//
// A search and a charge do not wait while they can go on: `tip/question.rs` asks [`mends`]'s question beside them, in the second tree. What is
// asked for a search is the red's failed tests by name; a repair's and a task's own runs are whole crates, since a green closes them.
//
// The repair's turn (`one_path`) is held from the first look to the moot, so that the run list starts no builder on it meanwhile.

use std::path::Path;

use karo_gate_land_base::branches::{short, STAGING};
use karo_gate_land_filing::fast_track::spec_only;
use karo_queue::builder_queue::repairs;
use serde_json::{json, Value};

use super::fixed::Fixed;
use super::{events, filed, git, hand_ins, held, line, named, shared, Snap, Tier, REPORTED_STEPS};
use crate::attribute::afresh::{probe, Afresh};
use crate::attribute::{self, Red};
use crate::dispatch::builder::tier;
use crate::dispatch::run::one_path;
use crate::place::Place;
use crate::snapshot::{order, unreverted, untested};
use crate::tier::DEVELOP_RED;

// What a red is asked again by.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::snapshot) struct Runs {
    // the checks run whole, as the tier's `make` is given them
    checks: Vec<String>,
    afresh: Afresh,
}

impl Runs {
    // These with `more`'s, each once.
    pub(super) fn add(&mut self, more: &Self) {
        let new = more.less(self);
        self.checks.extend(new.checks);
        self.afresh.crates.extend(new.afresh.crates);
        self.afresh.suites.extend(new.afresh.suites);
    }

    // These without `other`'s.
    fn less(&self, other: &Self) -> Self {
        let out = |mine: &[String], theirs: &[String]| -> Vec<String> {
            let left = mine.iter().filter(|m| !theirs.contains(m));
            left.cloned().collect()
        };
        Self {
            checks: out(&self.checks, &other.checks),
            afresh: Afresh {
                crates: out(&self.afresh.crates, &other.afresh.crates),
                suites: out(&self.afresh.suites, &other.afresh.suites),
                whole: true,
            },
        }
    }

    // Those of these that the open task `task` is filed for.
    fn of_task(&self, task: &filed::Filed) -> Self {
        let named = |all: &[String]| all.iter().filter(|w| task.names(w)).cloned().collect();
        Self {
            checks: Vec::new(),
            afresh: Afresh {
                crates: named(&self.afresh.crates),
                suites: named(&self.afresh.suites),
                whole: true,
            },
        }
    }

    // The `make` targets, the whole checks first.
    pub(super) fn targets(&self) -> Vec<String> {
        [self.checks.clone(), self.afresh.targets()].concat()
    }

    // The crates run by themselves.
    pub(super) fn crates(&self) -> &[String] {
        &self.afresh.crates
    }

    // Whether `tree` holds every crate they run.
    pub(super) fn held_by(&self, tree: &Path) -> bool {
        self.afresh.crates.iter().all(|c| tree.join(c).is_dir())
    }

    // Whether a change of `path` may turn them: any may turn a whole check.
    fn touched_by(&self, path: &str) -> bool {
        !self.checks.is_empty() || touches(&self.afresh, path)
    }
}

// The `owed` line `fields` of the repair of `units`, whose code stands on `staging`: written as owing nothing where the repair's red
// tests pass on `staging`'s tip (the module's doc), else its builder started ([`tier::owe`]).
//
// # Errors
//
// A line that could not be written.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder
pub(super) fn owe(t: &Tier, snap: &Snap, units: &[String], fields: &Value) -> Result<(), String> {
    let repair = fields["repair"].as_str().unwrap_or_default();
    let Some(said) = answered(t, snap, units, repair)? else {
        return tier::owe(t.common, t.env, fields).map(|_| ());
    };
    let mut owed = fields.clone();
    owed["line"] = json!(format!(
        "{} - {said}",
        fields["line"].as_str().unwrap_or_default()
    ));
    owed["info"] = json!(true);
    line(t.common, "owed", &owed)
}

// Repair `repair` answered moot by a green run of its red tests on `staging`'s tip: what was found, in words. None where its builder
// is to be started.
fn answered(
    t: &Tier,
    snap: &Snap,
    units: &[String],
    repair: &str,
) -> Result<Option<String>, String> {
    let turn = one_path::turn(t.common, repair, 0.0);
    if turn.is_none() || one_path::at_work(t.common, Path::new("/proc"), repair).is_some() {
        return Ok(None);
    }
    let Some(runs) = again(t, snap, units, None) else {
        return Ok(None);
    };
    closed(t, &Asked::of(snap), &runs, repair)
}

// Repair `repair` answered moot where `runs` pass on `staging`'s tip: what was found, in words; its turn is the caller's.
fn closed(t: &Tier, asked: &Asked, runs: &Runs, repair: &str) -> Result<Option<String>, String> {
    let Some((_, green)) = passes(t, asked, (runs, &Vec::new()), For::Repair(repair))? else {
        return Ok(None);
    };
    let now = karo_gate_core::record::repo::utc_now();
    let closed = crate::moot::moot(t.common, Some(repair), Some(&green), &now);
    Ok((closed.code == 0)
        .then(|| format!("{green}: repair {repair} answered moot, no builder started")))
}

// Each red change of `chain` whose repair is open asked again where `staging` has moved in its red tests' crates or suites (the
// module's doc): a repair that passes is answered moot, and an `owed` line that owes nothing says so.
//
// # Errors
//
// A line that could not be written.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder
pub(in crate::snapshot) fn reasked(t: &Tier, tree: &Path, chain: &[String]) -> Result<(), String> {
    let (pool, lane) = (crate::log::pool(t.common), crate::log::read(t.common));
    let unreverted = unreverted::standing(t.common, chain, &pool, &lane);
    let unreverted = unreverted.into_iter().filter(|u| u.fixed.is_none());
    // each repair, the red it is of in words, and whether it holds every snapshot
    let mut open: Vec<(String, String, bool)> = unreverted
        .map(|u| {
            (
                u.repair,
                format!("the red change {}", short(&u.change)),
                false,
            )
        })
        .collect();
    open.extend(holding(t.common).map(|r| {
        let holds = !shared::goes_on(&lane, &r.id);
        (r.id, format!("the red ({})", r.why), holds)
    }));
    for (repair, what, holds) in open {
        let Some(last) = last_of(&lane, &repair) else {
            continue;
        };
        let runs = runs_of(last);
        if runs.targets().is_empty() || !(last["code"] == 0 || moved(tree, last, &runs, holds)) {
            continue;
        }
        let turn = one_path::turn(t.common, &repair, 0.0);
        let free = turn.is_some() && !worked(t.common, Path::new("/proc"), &repair);
        let asked = Asked::again(last);
        // its builder answers the repair: only whether the snapshots may go on is asked
        if holds && !free && last["code"] != 0 {
            passes(t, &asked, (&runs, &Vec::new()), For::Repair(&repair))?;
        }
        let close = || closed(t, &asked, &runs, &repair);
        if let Some(said) = free.then(close).transpose()?.flatten() {
            let words = format!("lane: {what} of {} is mended on staging - {said}", asked.id);
            line(
                t.common,
                "owed",
                &json!({"id": asked.id, "snapshot": asked.s, "why": super::RED, "repair": repair, "line": words, "info": true}),
            )?;
        }
    }
    for (task, last) in filed_for(tree, &lane) {
        let runs = runs_of(last);
        if !moved(tree, last, &runs, true) {
            continue;
        }
        let asked = Asked::again(last);
        if let Some((_, green)) = passes(t, &asked, (&runs, &Vec::new()), For::Task(&task))? {
            let words = format!(
                "lane: the red of {} that task {task} is filed for is mended on staging - {green}",
                asked.id
            );
            line(
                t.common,
                "owed",
                &json!({"id": asked.id, "snapshot": asked.s, "why": super::RED, "task": task, "line": words, "info": true}),
            )?;
        }
    }
    Ok(())
}

// Whether `staging` has moved since the `recheck` line `last` in what may turn its `runs`; in more than specs, where the red `holds` every snapshot.
fn moved(tree: &Path, last: &Value, runs: &Runs, holds: bool) -> bool {
    let from = last["staging"].as_str().unwrap_or_default();
    let since = ["diff", "--no-renames", "--name-only", from, STAGING];
    let paths = git(tree, &since).unwrap_or_default();
    paths
        .lines()
        .any(|p| runs.touched_by(p) || (holds && !spec_only(p)))
}

// Each open task a red is filed under that stood on `staging`'s tip when it was last run there, with that `recheck` line.
fn filed_for<'a>(tree: &Path, lane: &'a [Value]) -> Vec<(String, &'a Value)> {
    let mut last: Vec<(&str, &Value)> = Vec::new();
    for l in lane.iter().rev() {
        let task = l["task"]
            .as_str()
            .filter(|_| l["event"] == crate::moot::RECHECK);
        if let Some(task) = task.filter(|t| last.iter().all(|(seen, _)| seen != t)) {
            last.push((task, l));
        }
    }
    last.retain(|(_, l)| l["code"] != 0);
    if last.is_empty() {
        return Vec::new();
    }
    let open = filed::open(tree);
    last.retain(|(task, _)| open.iter().any(|f| f.name == *task));
    let named = last.into_iter().map(|(task, l)| (task.to_owned(), l));
    named.collect()
}

// The last `recheck` line of `repair`.
fn last_of<'a>(lane: &'a [Value], repair: &str) -> Option<&'a Value> {
    let of = |l: &&Value| l["event"] == crate::moot::RECHECK && l["repair"] == repair;
    lane.iter().rfind(of)
}

// The open repairs of promotion's whose red is in every snapshot: `develop`'s own, and the hand-ins'.
fn holding(common: &Path) -> impl Iterator<Item = repairs::Repair> {
    repairs::open(common).into_iter().filter(|r| {
        [DEVELOP_RED, hand_ins::WHY].contains(&r.why.as_str()) && r.batch.starts_with("check-")
    })
}

// Whether a snapshot of `at` would be red in a red that is known: one of [`holding`]'s, or one an open task is filed for ([`known`]), red when it
// was last run on `staging`'s tip. The hand-ins' and a task's are only in a snapshot that holds the one it was found in. A line that owes nothing says so, once a repair. A red that no short run answers,
// or whose repair is closed, holds nothing; nor does one of `develop`'s that a batch is promoted with (`shared.rs`).
//
// # Errors
//
// A line that could not be written.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again
pub(in crate::snapshot) fn stands(
    t: &Tier,
    tree: &Path,
    own: &[Value],
    at: &str,
) -> Result<bool, String> {
    let holds = |r: &repairs::Repair| !shared::goes_on(own, &r.id);
    let standing = holding(t.common).filter(holds).find(|r| {
        last_of(own, &r.id).is_some_and(|l| {
            let found = l["snapshot"].as_str().unwrap_or_default();
            l["code"] != 0 && (r.why == DEVELOP_RED || held::holds(tree, at, found))
        })
    });
    let Some(r) = standing else {
        let mut filed = filed_for(tree, own).into_iter();
        let task =
            filed.find(|(_, l)| held::holds(tree, at, l["snapshot"].as_str().unwrap_or_default()));
        let Some((task, last)) = task else {
            return Ok(false);
        };
        // said once for each red, by which the watchdog knows that nothing is in test and what is waited for (`watchdog/idle.rs`)
        if !own
            .iter()
            .any(|l| l["holds"] == task.as_str() && l["id"] == last["id"])
        {
            let id = last["id"].as_str().unwrap_or_default();
            let said = format!("lane: no snapshot is run while the red of {id} that task {task} is filed for stands on staging's tip - it is run there again each time staging moves, and ends with the task");
            line(
                t.common,
                "owed",
                &json!({"id": id, "why": super::RED, "task": task, "holds": task, "line": said, "info": true}),
            )?;
        }
        return Ok(true);
    };
    if !own.iter().any(|l| l["holds"] == r.id.as_str()) {
        let said = format!(
            "lane: no snapshot is run while the red of {} stands on staging's tip ({}) - it is run there again each time staging moves, and ends with repair {}",
            r.batch,
            r.units.join(", "),
            r.id
        );
        line(
            t.common,
            "owed",
            &json!({"id": r.batch, "why": super::RED, "repair": r.id, "holds": r.id, "line": said, "info": true}),
        )?;
    }
    Ok(true)
}

// Whether a builder of `repair` lives under `proc`, the run list's or one the tier's runner started.
fn worked(common: &Path, proc: &Path, repair: &str) -> bool {
    let of = |l: &Value| l["repair"] == repair;
    one_path::at_work(common, proc, repair).is_some() || tier::at_work(common, proc).iter().any(of)
}

// The runs a `recheck` line names; none where it was written before they were named.
fn runs_of(line: &Value) -> Runs {
    let list = |k: &str| {
        let named = line[k].as_array().into_iter().flatten();
        named
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    };
    Runs {
        checks: list("whole"),
        afresh: Afresh {
            crates: list("crates"),
            suites: list("suites"),
            whole: true,
        },
    }
}

// The tip of `staging` that mends the snapshot's whole red (the module's doc); none where nothing is to be asked, or it is red there.
//
// # Errors
//
// A line that could not be written.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search
pub(super) fn mends(t: &Tier, snap: &Snap) -> Result<Option<Fixed>, String> {
    let Some((_, runs)) = wanted(t, snap) else {
        return Ok(None);
    };
    let tests = question::tests(t, snap, &runs);
    let green = passes(t, &Asked::of(snap), (&runs, &tests), For::Search)?;
    Ok(green.map(Fixed::on_tip))
}

// The tip of `staging` that [`mends`] is to ask and the runs that answer the red; none where it was tried, or has not moved in them.
fn wanted(t: &Tier, snap: &Snap) -> Option<(String, Runs)> {
    let tip = git(snap.tree, &["rev-parse", "-q", "--verify", STAGING])?;
    let lane = crate::log::read(t.common);
    let tried = lane
        .iter()
        .filter(|l| l["event"] == crate::moot::RECHECK && l["id"] == snap.id)
        // the runs of `develop`'s part tried nothing of this one
        .rfind(|l| snap.part.is_none() || (l["part"] == true && l["task"].is_null()))
        .and_then(|l| l["staging"].as_str())
        .unwrap_or(snap.s);
    let since = ["diff", "--no-renames", "--name-only", tried, tip.trim()];
    let moved = git(snap.tree, &since).unwrap_or_default();
    if moved.is_empty() {
        return None;
    }
    let runs = answering(t, snap, snap.red)?;
    let touched = moved.lines().any(|p| runs.touched_by(p));
    touched.then(|| (tip.trim().to_owned(), runs))
}

// What an end of a search answered of its red: the whole of it, what the runs answer, or its units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Answered {
    All,
    Runs(Runs),
    Units(Vec<String>),
}

// The runs that `answered` stands for in the whole snapshot `snap`; none where it is the whole red.
pub(super) fn answers(t: &Tier, snap: &Snap, answered: &Answered) -> Option<Runs> {
    match answered {
        Answered::All => None,
        Answered::Runs(runs) => Some(runs.clone()),
        Answered::Units(units) => {
            let mut runs = Runs::default();
            for own in units.iter().filter_map(|u| each(t, snap, u)) {
                runs.add(&own);
            }
            Some(runs)
        }
    }
}

// The runs that answer the one `unit` of the whole snapshot `snap`.
fn each(t: &Tier, snap: &Snap, unit: &String) -> Option<Runs> {
    again(t, snap, std::slice::from_ref(unit), None)
}

// The red `units` of the whole snapshot `snap` that the runs `done` do not answer, and the runs that do; none where nothing is left. A unit
// no short run answers is not among them: the next snapshot is asked it.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again
pub(super) fn left(
    t: &Tier,
    snap: &Snap,
    units: &[String],
    done: &Runs,
) -> Option<(Vec<String>, Runs)> {
    let (mut red, mut runs) = (Vec::new(), Runs::default());
    for u in units {
        let own = each(t, snap, u).map_or_else(Runs::default, |r| r.less(done));
        if !own.targets().is_empty() {
            runs.add(&own);
            red.push(u.clone());
        }
    }
    (!red.is_empty()).then_some((red, runs))
}

// The red `units` of the whole snapshot `snap` that an end which answered `of` leaves ([`left`]).
pub(super) fn unanswered(t: &Tier, snap: &Snap, units: &[String], of: &Answered) -> Vec<String> {
    let left = answers(t, snap, of).and_then(|done| left(t, snap, units, &done));
    left.map_or_else(Vec::new, |(red, _)| red)
}

// The part `snap` of a red, which no search has answered, asked on `staging`'s tip wherever that is past the snapshot; none where it is red there.
//
// # Errors
//
// A line that could not be written.
pub(super) fn asked(t: &Tier, snap: &Snap, runs: &Runs) -> Result<Option<Fixed>, String> {
    if git(snap.tree, &["rev-parse", STAGING]).is_none_or(|tip| tip.trim() == snap.s) {
        return Ok(None);
    }
    let tests = question::tests(t, snap, runs);
    let green = passes(t, &Asked::of(snap), (runs, &tests), For::Search)?;
    Ok(green.map(Fixed::on_tip))
}

// The `runs` of the part `snap` of a red that open tasks are filed for (`filed.rs`), each asked on `staging`'s tip: a pass answers them, and red
// they hold the snapshots until they pass or the task is closed ([`stands`]). Either way they are searched for no more.
//
// # Errors
//
// A line that could not be written.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again
pub(super) fn known(t: &Tier, snap: &Snap, runs: &Runs) -> Result<Runs, String> {
    let mut known = Runs::default();
    for task in filed::open(snap.tree) {
        let own = runs.of_task(&task).less(&known);
        if own.targets().is_empty() {
            continue;
        }
        let name = &task.name;
        let what = own.targets().join(", ");
        let ended = match passes(t, &Asked::of(snap), (&own, &Vec::new()), For::Task(name))? {
            Some((_, green)) => format!("mended since on staging, {green}"),
            None => format!("task {name} is its repair: no snapshot is run while it stands on staging's tip, where it is run again each time staging moves, until it passes or {name} is closed"),
        };
        let said = format!(
            "lane: the correctness tier's snapshot {} ({}) is red in what task {name} is filed for too ({what}) - {ended}",
            snap.id,
            short(snap.s)
        );
        line(
            t.common,
            "owed",
            &json!({"id": snap.id, "snapshot": snap.s, "why": super::RED, "task": name, "line": said, "info": true}),
        )?;
        known.add(&own);
    }
    Ok(known)
}

// The runs that answer the red `units`, short of the snapshot's whole checks; those a part of the red is searched by, where it is one.
pub(super) fn answering(t: &Tier, snap: &Snap, units: &[String]) -> Option<Runs> {
    let part = snap.part.map(|p| p.runs.clone());
    part.or_else(|| again(t, snap, units, None))
}

// Whether a run short of the snapshot's whole red checks answers its red, so that [`mends`] can ask it.
pub(super) fn askable(t: &Tier, snap: &Snap) -> bool {
    answering(t, snap, snap.red).is_some()
}

// The tip of `staging` where the change `sha`, red in `units` and about to be ejected, passes with a commit that came after the snapshot
// and touches its files (the module's doc); none where there is no such commit, or it is red there.
//
// # Errors
//
// A line that could not be written.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.mend_tried_before_ejection
pub(super) fn beside(
    t: &Tier,
    snap: &Snap,
    sha: &str,
    units: &[String],
) -> Result<Option<Fixed>, String> {
    if !followed(snap, sha) {
        return Ok(None);
    }
    let lane = crate::log::read(t.common);
    let ran = |l: &&Value| {
        let search = l["event"] == "run" && l["id"] == snap.id && l["before"] != true;
        search && l["prefix"] == sha && l["code"] != 0
    };
    // the red of the prefix that ends at the change, where a search ran one (a run before a charge asks the placed units alone): the snapshot's may be other changes' too
    let (own, output) = lane.iter().rfind(ran).map_or_else(
        || (units.to_vec(), None),
        |l| {
            let red = l["red"].as_array().into_iter().flatten();
            let red = red.filter_map(|v| v.as_str().map(str::to_owned));
            let attempt = l["attempt"].as_str().unwrap_or_default();
            (red.collect(), std::fs::read_to_string(attempt).ok())
        },
    );
    let own: Vec<String> = own
        .into_iter()
        .filter(|u| units.contains(u) || snap.red.contains(u))
        .collect();
    let short_runs = snap
        .part
        .map(|p| p.runs.clone())
        .or_else(|| again(t, snap, &own, output.as_deref()));
    let whole = short_runs.is_none();
    let runs = short_runs.unwrap_or_else(|| self::whole(t, snap, &own));
    let asked = Asked {
        narrowed: snap.part.is_none() && !whole,
        ..Asked::of(snap)
    };
    let tip = git(snap.tree, &["rev-parse", STAGING]).unwrap_or_default();
    let known = lane.iter().any(|l| {
        l["event"] == crate::moot::RECHECK
            && l["id"] == snap.id
            && l["staging"] == tip.trim()
            && l["code"] != 0
            && (l["part"] == true) == snap.part.is_some()
            && runs_of(l).targets() == runs.targets()
    });
    if known {
        return Ok(None);
    }
    let tests = question::tests(t, snap, &runs);
    Ok(
        passes(t, &asked, (&runs, &tests), For::Search)?.map(|(tip, green)| Fixed {
            commit: tip,
            of: if whole {
                Answered::All
            } else {
                Answered::Runs(runs.clone())
            },
            how: format!(
                "on staging by a later commit that touches the files of {}, which goes on with it, {green}",
                short(sha)
            ),
            repair: None,
        }),
    )
}

// Whether a commit that came onto `staging` after the snapshot touches a file of the change `sha`.
fn followed(snap: &Snap, sha: &str) -> bool {
    let shown = [
        "diff-tree",
        "--no-commit-id",
        "--no-renames",
        "--name-only",
        "-r",
        sha,
    ];
    let files = git(snap.tree, &shown).unwrap_or_default();
    let since = ["diff", "--no-renames", "--name-only", snap.s, STAGING];
    let moved = git(snap.tree, &since).unwrap_or_default();
    files.lines().any(|f| moved.lines().any(|m| m == f))
}

// The snapshot's red checks among `units`, or all of them where the units name none, each run whole, the quick ones first.
fn whole(t: &Tier, snap: &Snap, units: &[String]) -> Runs {
    let mut red = snap.red.to_vec();
    if units.iter().any(|u| red.contains(u)) {
        red.retain(|c| units.contains(c));
    }
    let order = order::of(t, snap.tree, &red);
    let checks = order.quick.iter().chain(&order.slow);
    Runs {
        checks: checks
            .map(|c| untested::words(&named::target(c, units), snap.since))
            .collect(),
        afresh: Afresh::default(),
    }
}

// Whether `path` is a file of one of `runs`' crates, or one named for a suite's guard: the guard itself or its tests.
fn touches(runs: &Afresh, path: &str) -> bool {
    let stem = |g: &str| g.split('.').next().unwrap_or_default().to_owned();
    let under = |c: &String| {
        path.strip_prefix(c.as_str())
            .is_some_and(|r| r.starts_with('/'))
    };
    runs.crates.iter().any(under) || runs.suites.iter().any(|g| path.contains(&stem(g)))
}

// The snapshot a red was found in: its id, its commit, and a file its attempts lie beside.
struct Asked<'a> {
    id: &'a str,
    s: &'a str,
    beside: &'a Path,
    // the part of the red alone that is asked, where it is one
    part: Option<&'a Snap<'a>>,
    // whether the runs answer the red of one prefix, which may be less than the snapshot's
    narrowed: bool,
}

// Whom a run on the tip is for: a search, a repair by its id, or an open task by its name.
#[derive(Clone, Copy)]
enum For<'a> {
    Search,
    Repair(&'a str),
    Task(&'a str),
}

impl<'a> For<'a> {
    // The repair or the task it is for.
    fn name(self) -> Option<&'a str> {
        match self {
            Self::Search => None,
            Self::Repair(n) | Self::Task(n) => Some(n),
        }
    }
}

impl<'a> Asked<'a> {
    // The file its runs on the tip `tip` write to, for the repair or the task `name` where there is one.
    fn attempt(&self, name: Option<&str>, tip: &str) -> std::path::PathBuf {
        self.beside.with_file_name(format!(
            "{}-{}-tip.log",
            self.id,
            name.unwrap_or(&short(tip)).replace(' ', "-")
        ))
    }

    fn of(snap: &'a Snap<'a>) -> Self {
        Self {
            id: snap.id,
            s: snap.s,
            beside: snap.attempt,
            part: snap.part.map(|_| snap),
            narrowed: false,
        }
    }

    // The one a `recheck` line asked.
    fn again(last: &'a Value) -> Self {
        let text = |k: &str| last[k].as_str().unwrap_or_default();
        Self {
            id: text("id"),
            s: text("snapshot"),
            beside: Path::new(text("attempt")),
            part: None,
            narrowed: false,
        }
    }
}

// `runs` made on `staging`'s tip in the tier's tree, `tests` by name (`tip/question.rs`), their `recheck` line written: the tip and what was
// found, in words, where every one is green. None at the first red one, or where the tree cannot be brought.
fn passes(
    t: &Tier,
    asked: &Asked,
    (runs, tests): (&Runs, &question::Tests),
    whose: For,
) -> Result<Option<(String, String)>, String> {
    let Some((tree, tip)) = (t.tree)("")
        .ok()
        .and_then(|p| git(&p, &["rev-parse", "HEAD"]).map(|tip| (p, tip.trim().to_owned())))
    else {
        return Ok(None);
    };
    let attempt = asked.attempt(whose.name(), &tip);
    let began = (t.now)();
    let made = question::made(&tree, (runs, tests, asked.part), &attempt, &|target| {
        crate::snapshot::waited(t, &tree, target, &attempt)
    });
    let took = (attempt.as_path(), began, false);
    noted(t, asked, (runs, tests, &tip), whose, (&made, took))
}

// The `recheck` line of what `runs` came to on the tip `tip`, begun at `began` and `beside` a search or not: the tip and what was found, in
// words, where every one is green.
fn noted(
    t: &Tier,
    asked: &Asked,
    (runs, tests, tip): (&Runs, &question::Tests, &str),
    whose: For,
    (made, (attempt, began, beside)): (&question::Made, (&Path, f64, bool)),
) -> Result<Option<(String, String)>, String> {
    let (repair, task) = match whose {
        For::Search => (None, None),
        For::Repair(r) => (Some(r), None),
        For::Task(n) => (None, Some(n)),
    };
    line(
        t.common,
        crate::moot::RECHECK,
        &json!({"id": asked.id, "snapshot": asked.s, "repair": repair, "task": task, "narrowed": asked.narrowed, "staging": tip, "whole": runs.checks, "crates": runs.afresh.crates, "suites": runs.afresh.suites, "checks": made.ran, "code": made.code, "part": asked.part.is_some(),
                "beside": beside, "minutes": crate::snapshot::minutes_since(t, began), "attempt": attempt.to_string_lossy()}),
    )?;
    if made.code != 0 || made.left {
        return Ok(None);
    }
    let targets = runs.targets().into_iter().map(|target| {
        let of = |(dir, _): &&(String, Vec<String>)| probe(dir) == target;
        match tests.iter().find(of) {
            Some((dir, names)) => format!("{} of {dir}", names.join(", ")),
            None => target,
        }
    });
    let green = format!(
        "its red tests, run afresh, pass on staging's tip {} ({}; {})",
        short(tip),
        targets.collect::<Vec<_>>().join(", "),
        attempt.display()
    );
    Ok(Some((tip.to_owned(), green)))
}

// The runs that answer every red of `units`: the quick checks among them whole, and what [`afresh`] finds for the others. None where it finds none.
// Where a prefix's `output` is given, the crates and suites that it does not name are left out.
fn again(t: &Tier, snap: &Snap, units: &[String], output: Option<&str>) -> Option<Runs> {
    let (red, mut others): (Vec<String>, Vec<String>) = units
        .iter()
        .cloned()
        .partition(|u| snap.is_check(u) && !named::runs_hooks(u));
    let order = order::of(t, snap.tree, &red);
    others.extend(order.slow);
    let checks = order.quick;
    let mut afresh = if others.is_empty() && !checks.is_empty() {
        Afresh::default()
    } else {
        afresh(t.common, snap, &others, &checks)?
    };
    let shown = |c: &String| output.is_some_and(|o| o.contains(c.as_str()));
    if afresh.crates.iter().chain(&afresh.suites).any(shown) {
        afresh.crates.retain(shown);
        afresh.suites.retain(shown);
    }
    Some(Runs { checks, afresh })
}

// The crates and suites that answer every red of `units`, those of the `quick` checks left out: a target of the snapshot (`rust-changed`, as a bisection's repair names) stands for every
// red read of the snapshot. None where a unit was read as no red, or a red is one no such run answers ([`Red::rerun`]).
fn afresh(common: &Path, snap: &Snap, units: &[String], quick: &[String]) -> Option<Afresh> {
    let events = events(common, snap.span);
    let output = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    let place = Place::read(snap.tree, &events);
    let mut reds = attribute::reds(&events, snap.span, &place, &output);
    reds.retain(|r| !REPORTED_STEPS.iter().any(|s| r.of_step(s)));
    reds.retain(|r| !quick.iter().any(|q| r.unit == *q || r.of_step(q)));
    let mut asked: Vec<&Red> = Vec::new();
    for u in units {
        if snap.is_check(u) {
            // a red of the target's own kind was read, or the reds read are not all there are
            let hooks = named::runs_hooks(u);
            reds.iter().find(|r| named::is_suite(&r.unit) == hooks)?;
            asked.extend(&reds);
        } else {
            asked.push(reds.iter().find(|r| r.unit == *u)?);
        }
    }
    let afresh = Afresh::of(asked.into_iter().map(Some), snap.tree);
    afresh.whole.then_some(afresh)
}

pub(super) mod question;
#[cfg(test)]
mod tests;
