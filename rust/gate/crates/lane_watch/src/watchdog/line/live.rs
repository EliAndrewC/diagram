// What the status line is compared with, read live (`super`): the recorded counts, the holds of the trees it calls empty, the processes
// of the stages it shows at work, and the GM's priorities with their last moves.
//
// THE PRIORITIES JUDGED: every task `make prioritize NAMED=` marked with the GM's words, wherever it stands; and of the priority list
// (a run list's prioritized head, else `make prioritize`'s own) the first names still open, as many as the recorded builder count,
// since those past the places cannot start and the list can hold a hundred names, with each one handed in and not yet on `develop`.
// One without a mark that `make pool-hold` holds is stopped on record: it is left out and takes no place.
//
// One whose line `staging` does not hold is no priority yet, takes no place and starts no clock: a task filed in a builder's tree stands
// there alone until that builder hands in, so no free tree could take it.
//
// A MOVE of a task is a line of the pool's log that takes, briefs or hands it in, or a line of the lane's log naming its commit. A
// builder at work in its tree is moving it now, so its clock starts when that builder stops. It has LANDED once its box is ticked and
// its commit, where the pool's log holds one, is on `develop`.
//
// UNDER `make designate` what is left outside the set stands still on purpose: a priority outside it, or a last one that waits for the
// rest, is not judged and takes no place, and a tree held for such work alone is no empty one. A lane repair is always in.
//
// A WAIT EXPLAINED ([`wait`]) wakes no one: its clock starts again, so it is asked again after another whole bound.

use std::cell::LazyCell;
use std::collections::HashSet;
use std::path::Path;

use karo_lane::lane_wake::ancestry;
use karo_lane::pool_hold;
use karo_lane_facts::agent;
use karo_queue::builder_queue::policy::{
    self,
    awaits::{awaits, Awaits},
    designated::{self, Set},
    run::{left_out, mark, Mark},
};
use karo_text::builder_pool::Tree as Held;
use serde_json::Value;

use super::{Asked, Shown, Tree, Waiting};
use crate::watchdog::{orphan, Finding};

// The stages' names in a finding.
const PROMOTION: &str = "promotion";
const VALIDATION: &str = "validation";

// The pool log's events that move a task. A handout refused moves none.
const MOVES: [&str; 4] = ["take", "brief", "done", "hand-in-conflict"];

// What `shown` is compared with, read under `common` with the processes under `proc` (`/proc`); `briefs` the running agents' of the
// session, `log` the watchdog's own.
#[must_use]
pub fn asked(common: &Path, proc: &Path, shown: &Shown, briefs: &[String], log: &[Value]) -> Asked {
    let clone = crate::git::pool_tree(common);
    let held: Vec<Held> = karo_text::builder_pool::read(common)
        .into_iter()
        .filter(|t| !t.free())
        .collect();
    let count =
        karo_queue::builder_queue::recorded(Some(&clone), karo_queue::builder_queue::BUILDERS);
    let off = off(common);
    let mut idle = Vec::new();
    let promoting = shown.promoting.as_ref();
    if let Some(step) = promoting.filter(|_| !stands(common, proc, "check")) {
        idle.push((PROMOTION, step.clone()));
    }
    let validating = shown.validating.as_ref().filter(|_| off.is_none());
    if let Some(step) = validating.filter(|_| !validates(common, proc, &held, briefs)) {
        idle.push((VALIDATION, step.clone()));
    }
    // worked out only where a tree or a priority asks for it
    let all = LazyCell::new(|| designated::standing(&clone));
    let stands = empty(common, &held, shown, log, &|| all.as_ref());
    let priorities = priorities(common, &clone, &held, shown, count, &|| all.as_ref());
    drop(all);
    let lights = karo_lane::tiers::lights(common);
    // the pool's log is read only where one is past its count
    let (count_then, lights_then) = if shown.builders > count || shown.light > lights {
        counts_then(common)
    } else {
        (None, None)
    };
    Asked {
        count,
        lights,
        count_then,
        lights_then,
        empty: stands,
        off,
        idle,
        priorities,
        beside: crate::project_work::idle(common, proc),
    }
}

// The counts in force when the newest builder's task and the newest light one's took their trees, each as its line of the pool's log
// carries it. A tree taken for a builder the lane's runner starts, its brief marked `outside`, stands outside the count and is passed over.
fn counts_then(common: &Path) -> (Option<usize>, Option<usize>) {
    let lines = crate::log::pool_holding(common, &["\"take\"", "\"make\"", "\"brief\""]);
    let mut outside = HashSet::new();
    let (mut count, mut lights) = (None, None);
    for l in lines.iter().rev() {
        let path = l["tree"].as_str().unwrap_or_default();
        if l["event"] == "brief" {
            if l["outside"] == true {
                outside.insert(path);
            } else {
                outside.remove(path);
            }
            continue;
        }
        // one made for a role of the lane's names no task
        let task = l["detail"].as_str().is_some_and(|d| d.contains(' '));
        if outside.remove(path) || !task {
            continue;
        }
        let light = karo_text::builder_pool::is_light(Path::new(path));
        let (then, field) = if light {
            (&mut lights, "lights")
        } else {
            (&mut count, "builders")
        };
        if then.is_none() {
            // a line with no such count leaves it unsaid, never an older line's
            *then = Some(l[field].as_u64().and_then(|n| usize::try_from(n).ok()));
        }
        if count.is_some() && lights.is_some() {
            break;
        }
    }
    (count.flatten(), lights.flatten())
}

// The last part of tree `t`'s path, as the line names it.
fn name(t: &Held) -> String {
    let name = t.tree.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

// The holds of the trees `shown` calls empty, but each the watchdog's log `log` has said as an orphan and each left by work outside
// the designated set `all`.
fn empty<'a>(
    common: &Path,
    held: &[Held],
    shown: &Shown,
    log: &[Value],
    all: &dyn Fn() -> Option<&'a Set>,
) -> Vec<Tree> {
    let said = orphan::said(log, f64::MIN);
    let mut held: Vec<Held> = held.to_vec();
    held.retain(|t| shown.empty.contains(&name(t)));
    let briefs = || crate::log::pool_holding(common, &["\"brief\""]);
    orphan::told(&mut held, all, &briefs);
    held.iter()
        .map(|t| Tree {
            path: t.tree.display().to_string(),
            holder: t.holder(),
            since: t.since.clone(),
        })
        .filter(|t| !said.contains(&(t.path.clone(), t.since.clone())))
        .collect()
}

// How validation is switched off under `common`, by its switch or by `make lane-hold`; none where it is on.
fn off(common: &Path) -> Option<String> {
    if karo_lane::validation::off(common) {
        return Some("make tiers SET=validation=off".to_owned());
    }
    crate::hold::standing(common).map(|h| format!("make lane-hold, {}", h.reason))
}

// Whether a process stands in the tree of `role`, where that stage's commands run.
fn stands(common: &Path, proc: &Path, role: &str) -> bool {
    let tree = karo_text::layout::Layout::from_common(common).role_tree(role);
    !orphan::standing(proc, &tree).is_empty()
}

// Whether anything of the lane's open batch lives: a process in the lane's tree, an agent the lane's log records as dispatched for
// it, a builder in the tree held for its repair, or a running agent of the session's whose brief names it.
fn validates(common: &Path, proc: &Path, held: &[Held], briefs: &[String]) -> bool {
    if stands(common, proc, "land") {
        return true;
    }
    let mut log = crate::wake::seen::Seen::of(common);
    let batches = crate::log::batches(log.read());
    batches.iter().filter(|b| b.open()).any(|b| {
        let repairs: Vec<&str> = b
            .lines
            .iter()
            .filter_map(|l| l["repair"].as_str())
            .collect();
        let dispatched = |l: &Value| {
            l["pid"]
                .as_u64()
                .is_some_and(|p| agent::lives(proc, p, &b.id))
        };
        let built = |t: &Held| {
            t.tasks.iter().any(|x| repairs.contains(&x.as_str()))
                && !orphan::standing(proc, &t.tree).is_empty()
        };
        b.lines.iter().any(dispatched)
            || held.iter().any(built)
            || briefs.iter().any(|x| x.contains(&b.id))
    })
}

// Whether `detail` of a pool line (`511 T21,T22`) names the task `name` (`511 T21`).
fn details(detail: &str, name: &str) -> bool {
    let (Some((key, ids)), Some((k, id))) = (detail.split_once(' '), name.split_once(' ')) else {
        return detail == name;
    };
    key == k && ids.split(',').any(|x| x.trim() == id)
}

// Whether a builder works in a tree of `held` that holds the task `task`: held, and not one `shown` names as standing with
// no builder. A repair's tree names another feature's task with its feature (`names::own`).
fn worked(held: &[Held], shown: &Shown, task: &str) -> bool {
    held.iter().any(|t| {
        let key = t.feature.split('-').next().unwrap_or_default();
        let mut idle = shown
            .empty
            .iter()
            .chain(&shown.waiting)
            .chain(&shown.asking);
        let holds = |x: &String| {
            let (k, id) = karo_text::names::own(key, x);
            task == format!("{k} {id}")
        };
        t.tasks.iter().any(holds) && !idle.any(|n| *n == name(t))
    })
}

// The priorities judged (the module's doc), the marked ones first.
fn priorities<'a>(
    common: &Path,
    clone: &Path,
    held: &[Held],
    shown: &Shown,
    count: usize,
    all: &dyn Fn() -> Option<&'a Set>,
) -> Vec<Waiting> {
    let moves = MOVES.map(|m| format!("\"{m}\""));
    let pool = crate::log::pool_holding(common, &moves.each_ref().map(String::as_str));
    let marks = pool_hold::named::read(common);
    let listed = match pool_hold::run::read(common) {
        Some(r) => r.priority,
        None => pool_hold::run::standing_priority(common),
    };
    let stopped = pool_hold::read(common);
    let mut names: Vec<(String, Option<String>)> = marks
        .iter()
        .map(|m| (m.name.clone(), Some(m.words.clone())))
        .collect();
    let unmarked = listed.into_iter().filter(|n| {
        !marks.iter().any(|m| m.name == *n) && pool_hold::holding(&stopped, n).is_none()
    });
    names.extend(unmarked.map(|n| (n, None)));
    if names.is_empty() {
        return Vec::new();
    }
    if let Some(all) = all() {
        // a name of one word is a lane repair's
        names.retain(|(n, _)| !n.contains(' ') || all.told(n));
    }
    // each name's last commit handed in, and those `develop` holds
    let done = |n: &str| {
        pool.iter()
            .rev()
            .filter(|l| l["event"] == "done")
            .find(|l| details(l["detail"].as_str().unwrap_or_default(), n))
            .and_then(|l| l["commit"].as_str())
    };
    let commits: Vec<Option<&str>> = names.iter().map(|(n, _)| done(n)).collect();
    let landed: HashSet<String> = ancestry::contained(
        common,
        commits.iter().flatten().copied(),
        "refs/heads/develop",
    );
    let mut places = count;
    let mut out = Vec::new();
    for ((n, words), commit) in names.into_iter().zip(commits) {
        let placed = words.is_none();
        // past the places only a task handed in is still judged, so no box of the rest is read
        if placed && places == 0 && commit.is_none() {
            continue;
        }
        let ticked = match mark(clone, &n) {
            Mark::Absent => continue,
            m => m == Mark::Ticked,
        };
        if ticked && commit.is_none_or(|c| landed.contains(c)) {
            continue;
        }
        if placed && !ticked {
            if places == 0 {
                continue;
            }
            places -= 1;
        }
        if worked(held, shown, &n) {
            continue;
        }
        out.push(Waiting {
            moved: moved(common, &pool, &n, commit),
            held: pool_hold::holding(&stopped, &n).map(|h| h.reason.clone()),
            name: n,
            words,
        });
    }
    out
}

// What explains why a priority has not moved, so that nobody owes it an act.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wait {
    // Something in motion.
    Moving,
    // These tasks its line waits on, still open, though no builder is at work on them.
    Open(Vec<String>),
    // Nothing but its tick: its hand-in, this commit, has landed with its box open.
    Tick(String),
}

// What explains why the priority `name` has not moved; none where something is owed but its tick alone, which is told. Something in motion does:
// - it is handed in and its hand-in was not ejected: promotion carries it, whose own stalls the watchdog says (`super::super::stall`);
// - the ranking leaves it out because it is in work, waits for a time its line gives, or waits for a task a builder is at work on
//   now ([`worked`]) - the one that holds its files, or any its line waits on, or one that such a task waits on in its turn. A tree
//   that stands empty explains nothing.
//
// So does a task its line waits on that is still open, since the priority cannot start before that lands. No act on the priority itself
// would help, and the open task has its own place in the ranking; the wait is told in a line that wakes no one ([`super::noted`]).
//
// It reads the kept ranking, which made afresh takes seconds, so it is asked only of a priority about to be said.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
#[must_use]
pub fn wait(common: &Path, shown: &Shown, name: &str) -> Option<Wait> {
    let pool = crate::log::pool_lean(common);
    let done = pool
        .iter()
        .rev()
        .filter(|l| MOVES.iter().any(|m| l["event"] == *m))
        .find(|l| details(l["detail"].as_str().unwrap_or_default(), name))
        .filter(|l| l["event"] == "done")
        .and_then(|l| l["commit"].as_str());
    if let Some(commit) = done {
        let landed = ancestry::contained(common, [commit], "refs/heads/develop");
        let out = |l: &Value| l["event"] == "eject" && l["change"] == commit;
        let ejected = || crate::log::read(common).iter().any(out);
        if !landed.contains(commit) {
            return (!ejected()).then_some(Wait::Moving);
        }
    }
    let ranking = policy::kept::ranked(
        &crate::git::pool_tree(common),
        &karo_lane::lane_wake::Reading::new(common.to_path_buf()),
    );
    // passed over as handed in, which would keep it silent for good
    let owed = ranking
        .owed
        .iter()
        .find(|o| o.name() == name && !o.promotion());
    if let Some(o) = owed.filter(|_| !worked(&ranking.held, shown, name)) {
        return Some(Wait::Tick(o.commit.clone()));
    }
    let waits = |task: &str| {
        let key = task.split(' ').next().unwrap_or_default();
        left_out(&ranking, task).map(|why| awaits(key, &why))
    };
    let (mut todo, open) = match waits(name)? {
        Awaits::Itself => return Some(Wait::Moving),
        Awaits::Tasks(on) => (on, None),
        Awaits::Landing(on) => (on.clone(), Some(Wait::Open(on))),
        Awaits::Other => return None,
    };
    let mut seen = HashSet::from([name.to_owned()]);
    while let Some(task) = todo.pop() {
        if worked(&ranking.held, shown, &task) {
            return Some(Wait::Moving);
        }
        if let Some(Awaits::Tasks(on) | Awaits::Landing(on)) =
            waits(&task).filter(|_| seen.insert(task))
        {
            todo.extend(on);
        }
    }
    open
}

// The tasks among the priority findings `found` whose wait is explained, each with what explains it ([`wait`]).
#[must_use]
pub fn explained(common: &Path, shown: &Shown, found: &[Finding]) -> Vec<(String, Wait)> {
    found
        .iter()
        .filter(|f| f.kind == super::PRIORITY)
        .filter_map(|f| f.evidence["task"].as_str())
        .filter_map(|t| Some((t.to_owned(), wait(common, shown, t)?)))
        .collect()
}

// The time of the task `name`'s last move: its newest line of the pool's log `pool`, or of the lane's log naming its commit.
fn moved(common: &Path, pool: &[Value], name: &str, commit: Option<&str>) -> Option<f64> {
    let at = |l: &Value| l["utc"].as_str().and_then(karo_os::iso::parse);
    let own = pool
        .iter()
        .rev()
        .filter(|l| MOVES.iter().any(|m| l["event"] == *m))
        .find(|l| details(l["detail"].as_str().unwrap_or_default(), name))
        .and_then(at);
    let lane = commit.and_then(|c| {
        let short = c.get(..10).unwrap_or(c);
        let mut last = None;
        crate::log::each(&crate::log::path(common), &[short], &mut |l| last = at(&l));
        last
    });
    own.into_iter().chain(lane).reduce(f64::max)
}

#[cfg(test)]
mod tests;
