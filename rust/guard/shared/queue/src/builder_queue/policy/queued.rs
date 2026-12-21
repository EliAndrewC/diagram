// THE RUN LIST'S TASKS QUEUED FOR A BUILDER (489 T72): how many listed tasks will get a builder as trees free, for the status line's
// `6 / 6 builders active, 17 queued`. The GM, 2026-12-18: "tasks which are not currently held. So things that the scheduler is
// prioritizing that will get a builder when one becomes available"; and of a wait: "if something is waiting on another task and that
// task is held, then I don't want the task to count because that task is itself effectively held. But if we have five tasks where
// they are all sequential ... all-- but the first one is queued, then I want the others to count as queued as well".
//
// A LISTED TASK IS QUEUED where its box is open, no tree holds it, its work is not handed in, nothing holds it, a builder is what
// it needs, and each task it waits on clears:
// - HELD: by `make pool-hold` or a process reviewer's note, a ruling on it or its feature, a parked stage, or an open GM question;
// - NO BUILDER'S WORK: the session's own step (`waits=session`, a tick of other tasks), or a queue line whose brief the sizing refuses;
// - A WAIT CLEARS where the task waited on is ticked, held by a tree or handed in, or is itself queued by this same rule, so a chain
//   behind queued work is queued whole and a chain behind a held task, or one off the list, is not. The session's own step clears
//   by the same rule (494 T48): listed, nothing holding it and its own waits clearing, it needs no builder and holds nothing
//   behind it. Tasks waiting on one another are none of them queued. A task its hand-in left open clears with its rests, and holds no rest of its own (489 T31).
//
// - A FEATURE'S OPEN TOOLING FIX (477 T643) gates its every hand-in, so each of its tasks waits on the task that builds the fix: the
//   one it is made and pending on, else each open one citing its trigger.
//
// NOT READ AS HOLDS, each ending by itself with no task or GM behind it: a held tree's overlapping paths, a line not yet promoted
// to `develop`, a wait on a lane batch, the day a line gives after a landing, a `SCHED_OK`'s pass. So the count can stand above what `make builder-next`
// offers this minute, and it is no pick: the ranking ([`super::ranked`]) stays the one reader a handout asks.
//
// WITH NO RUN LIST STANDING (499 T85; the GM 2026-12-21: "I've stopped seeing the number of queued tasks"): the tasks the scheduling
// policy's ranking offers a free builder now ([`ready`]) - what `make builder-next` hands out, its waits and the tasks held off as too
// early ([`super::early`]) passed over by the ranking itself - each task of an entry counted, a lane repair left out (the `lr` and `fu`
// counts say those). Read through the pool-idle Stop's kept ranking ([`super::kept`]), so a refresh while no input moves ranks nothing.
//
// KEPT CHEAP (a status line refresh every 10 s): no ranking, but the files of the listed features and of those that handed in work (a
// wait may name any), preloaded in one git call, and the logs the [`l7r_lane::lane_wake::Reading`] parses.
// GUARD_EDIT_OK: feature 489 T72 - adding an operation, the run list's queued tasks counted for the status line
// GUARD_EDIT_OK: feature 494 T48 - the session's own step no hold on the tasks behind it
// GUARD_EDIT_OK: feature 499 T85 - with no run list, the ranking's ready tasks counted where none were

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::super::repairs::Aside;
use super::super::{elsewhere, facts, gm, lined, states, Entry, Facts, Reads, State};
use super::on_main::{self, Left};
use super::{blocked, boxes, dir_of, refusal, run};
use crate::guards::set_down_hooks;
use l7r_base::builder_pool::Tree;
use l7r_base::names::QUEUE_FILE;
use l7r_lane::pool_hold;

// One feature as the count reads it.
struct Feature {
    // Its directory's name.
    name: String,
    // Its queue's entries, their waits joined with their tasks' lines' ([`lined::joined`]) and resolved; none where it has no queue.
    entries: Vec<Entry>,
    states: Vec<State>,
    facts: Facts,
    // Whether a ruling holds its work, and the tasks one holds by name.
    held: bool,
    ruled: Vec<String>,
}

// The count's readings, each feature read at its first ask.
struct Walk<'a> {
    clone: &'a Path,
    reads: Reads,
    trees: Vec<Tree>,
    listed: BTreeSet<String>,
    holds: BTreeSet<String>,
    // The tasks handed in, their box open, owed their tick or promotion; and those left open to their rests.
    owed: BTreeSet<String>,
    left: BTreeMap<String, Left>,
    // The features' open tooling fixes.
    fixes: Aside<'a>,
    features: BTreeMap<String, Option<Feature>>,
    // Each task judged, false while it is being judged: a task met again there waits on itself.
    judged: BTreeMap<String, bool>,
    // The tasks judged that are the session's own steps, no builder's.
    steps: BTreeSet<String>,
}

// The run list's tasks queued for a builder (the module's doc), in its order, over the clone `clone` and its logs' reading `logs`;
// where no run list stands, the ranking's ready tasks ([`ready`]).
#[must_use]
pub fn queued(clone: &Path, logs: &l7r_lane::lane_wake::Reading) -> Vec<String> {
    let common = logs.common();
    let Some(list) = pool_hold::run::read(common) else {
        return ready(clone, logs);
    };
    let _memo = super::super::memo::Scope::begin();
    let reads = Reads::over(clone, logs);
    let keys: BTreeSet<&str> = list
        .tasks
        .iter()
        .filter_map(|t| Some(t.split_once(' ')?.0))
        .collect();
    let dirs: Vec<PathBuf> = keys
        .union(&reads.hand_in_keys())
        .filter_map(|k| dir_of(clone, k))
        .collect();
    reads.preload(&dirs);
    let open_of = |k: &str| -> Vec<String> {
        dir_of(clone, k)
            .map(|d| boxes(&d, &reads).0.into_iter().map(|(id, _)| id).collect())
            .unwrap_or_default()
    };
    let (owed, left) =
        on_main::read_from(clone, reads.fix_ups(), reads.pool(), reads.lane(), &open_of);
    let mut walk = Walk {
        clone,
        trees: l7r_base::builder_pool::read(common),
        listed: list.tasks.iter().cloned().collect(),
        holds: pool_hold::read(common)
            .into_iter()
            .chain(pool_hold::reviewer::read(clone))
            .map(|h| h.name)
            .collect(),
        owed: owed.iter().map(on_main::Owed::name).collect(),
        left: left.into_iter().map(|l| (l.name(), l)).collect(),
        features: BTreeMap::new(),
        judged: BTreeMap::new(),
        steps: BTreeSet::new(),
        fixes: Aside::new(common),
        reads,
    };
    let mut out = list.tasks;
    out.retain(|t| walk.queued(t));
    out
}

// The tasks the ranking of the clone `clone` over `logs` offers a free builder now, in its order, as `<key> <task>`: each task of
// each entry, no lane repair (the module's doc, WITH NO RUN LIST STANDING).
fn ready(clone: &Path, logs: &l7r_lane::lane_wake::Reading) -> Vec<String> {
    super::kept::ranked(clone, logs)
        .work
        .iter()
        .filter(|r| !matches!(r.work.source, super::Source::Repair(_)))
        .flat_map(|r| r.work.tasks.iter().map(|t| format!("{} {t}", r.work.key)))
        .collect()
}

impl Walk<'_> {
    // The feature keyed `key`, read once; none where no directory holds it, in the clone or on `staging`.
    fn feature(&mut self, key: &str) -> Option<&Feature> {
        if !self.features.contains_key(key) {
            let read = run::feature_dir(self.clone, key).map(|d| self.read(&d));
            self.features.insert(key.to_owned(), read);
        }
        self.features[key].as_ref()
    }

    // The feature at `dir`. A queue that does not parse names no entry, as the ranking reads none of its lines.
    fn read(&self, dir: &Path) -> Feature {
        let name = dir
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let mut facts = facts::facts_in(self.clone, dir, &self.trees, &self.reads);
        let text = std::fs::read_to_string(dir.join(QUEUE_FILE)).unwrap_or_default();
        let entries = super::super::parse(&text).unwrap_or_default();
        facts.gm_asked = gm::all(self.clone, &facts.key, &entries);
        let entries = elsewhere::resolved(self.clone, &facts.key, lined::joined(&entries, &facts));
        Feature {
            states: states(&entries, &facts),
            held: set_down_hooks::holds::held(self.clone, &name).is_some(),
            ruled: set_down_hooks::holds::named(self.clone, &name),
            name,
            entries,
            facts,
        }
    }

    // Whether the listed task `name` (`489 T72`) is queued for a builder.
    fn queued(&mut self, name: &str) -> bool {
        self.unheld(name) && !self.steps.contains(name)
    }

    // Whether nothing holds the listed task `name`, the session's own step too, and each task it waits on clears.
    fn unheld(&mut self, name: &str) -> bool {
        if let Some(known) = self.judged.get(name) {
            return *known;
        }
        self.judged.insert(name.to_owned(), false);
        let is = self
            .waits(name)
            .is_some_and(|on| on.iter().all(|w| self.clears(w)));
        self.judged.insert(name.to_owned(), is);
        is
    }

    // What the listed task `name` waits on, each as `<key> <task>`; none where it is off the list, its box not open, held, in flight,
    // handed in, or one whose brief is refused. The session's own step is kept in `steps`.
    fn waits(&mut self, name: &str) -> Option<Vec<String>> {
        let (key, id) = name.split_once(' ')?;
        if !self.listed.contains(name) || self.under_way(key, id) {
            return None;
        }
        let (clone, common) = (self.clone, self.reads.common.clone());
        let holds = self.holds.clone();
        let f = self.feature(key)?;
        let title = f.facts.open.get(id)?;
        let mut step = l7r_lane::builder_brief::tick_only(&format!("- [ ] {id} {title}"));
        let entry = if f.named(id) {
            let e = f.current(id)?;
            step |= e.session;
            if gm::waits(e, &f.facts).is_some() || (!step && refusal(e).is_some()) {
                return None;
            }
            e.clone()
        } else {
            // its title left out: the GM's question alone is asked here, its line's waits read below
            let mut lands = set_down_hooks::Lands::new();
            let asked = set_down_hooks::waits_on(clone, &f.name, &[], (id, ""), &mut lands);
            if f.held
                || blocked::ruled_or_parked(clone, &common, &f.ruled, (id, title)).is_some()
                || asked.is_ok_and(|a| a.is_some())
            {
                return None;
            }
            let bare = Entry {
                tasks: vec![id.to_owned()],
                ..Entry::default()
            };
            lined::joined(&[bare], &f.facts).remove(0)
        };
        if step {
            self.steps.insert(name.to_owned());
        }
        let held = |t: &String| holds.contains(&format!("{key} {t}"));
        if entry.tasks.iter().any(held) {
            return None;
        }
        let mut on: Vec<String> = entry.waits.iter().map(|w| full(key, w)).collect();
        for (trigger, made) in self.fixes.gates(key, &entry.tasks, None, true) {
            match made {
                Some((k, t)) => on.push(format!("{k} {t}")),
                None => on.extend(self.citing(key, &trigger)),
            }
        }
        // a task left open to this one waits on it, never the reverse
        on.retain(|w| !blocked::rests(&self.left, w).contains(name));
        Some(on)
    }

    // The open tasks of the feature keyed `key` whose lines cite the tooling fix `trigger`: those that build it.
    fn citing(&mut self, key: &str, trigger: &str) -> Vec<String> {
        let open = self.feature(key).map(|f| &f.facts.open);
        open.into_iter()
            .flatten()
            .filter(|(_, l)| {
                l7r_records::checks::arbiter::cited(l)
                    .iter()
                    .any(|c| c == trigger)
            })
            .map(|(id, _)| format!("{key} {id}"))
            .collect()
    }

    // Whether a builder has the task `id` of the feature keyed `key`, or handed it in: a tree holds it, or its hand-in waits on its
    // promotion, its tick or its rests.
    fn under_way(&mut self, key: &str, id: &str) -> bool {
        let name = format!("{key} {id}");
        let held = self
            .trees
            .iter()
            .any(|t| t.feature == key && t.tasks.iter().any(|x| x == id));
        if held || self.owed.contains(&name) || self.left.contains_key(&name) {
            return true;
        }
        let kept = self.reads.refs.contains(&format!("{key}-{id}"));
        // an entry's earlier half handed in leaves its next to build; a task no queue line names is done with its hand-in
        self.feature(key).is_some_and(|f| {
            if f.named(id) {
                f.current(id).is_none()
            } else {
                kept
            }
        })
    }

    // Whether a wait on the task `name` clears with no hold behind it.
    fn clears(&mut self, name: &str) -> bool {
        // a task left open ticks with its rests, a rest left open in turn with its own
        let rests = blocked::rests(&self.left, name);
        if !rests.is_empty() {
            return rests
                .iter()
                .filter(|r| !self.left.contains_key(*r))
                .cloned()
                .collect::<Vec<_>>()
                .iter()
                .all(|r| self.clears(r));
        }
        let (key, id) = name.split_once(' ').unwrap_or((name, ""));
        let ticked = self
            .feature(key)
            .is_some_and(|f| f.facts.ticked.contains(id));
        ticked || self.under_way(key, id) || self.unheld(name)
    }
}

// The wait `w` of a task of the feature keyed `key`, as `<key> <task>`: another feature's where it names one (`477:T5`).
fn full(key: &str, w: &str) -> String {
    match w.split_once(':') {
        Some((f, t)) => format!("{f} {t}"),
        None => format!("{key} {w}"),
    }
}

impl Feature {
    // Whether a queue line names the task `id`.
    fn named(&self, id: &str) -> bool {
        self.entries.iter().any(|e| e.tasks.iter().any(|t| t == id))
    }

    // The first entry of the task `id` neither landed nor built; none where every one is.
    fn current(&self, id: &str) -> Option<&Entry> {
        self.entries
            .iter()
            .zip(&self.states)
            .find(|(e, s)| {
                e.tasks.iter().any(|t| t == id) && !matches!(s, State::Landed | State::Built(_))
            })
            .map(|(e, _)| e)
    }
}
