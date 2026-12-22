// PROCESS: `POOL_TREES_KEPT_BUSY.run_list`
// THE RUN LIST IN THE RANKING (477 T344, [`l7r_lane::pool_hold::run`]): while `make pool-run TASKS=` stands, the ranking offers only
// the tasks it lists, in the GM's order, and every lane repair owed (477 T493: once only a listed task's, or one listed by its id);
// every other piece of work is passed over, said as off the list ([`confine`]).
// GUARD_EDIT_OK: feature 477 T493 - the module's account of the lane repairs a run list keeps A listed task is put forward whatever its feature's form or class
// ([`listed`], read by `unlisted_of`), every other check standing as before - a ruling, a parked stage, a wait, a held tree's
// paths, a hand-in already made. Its rank is its place in the list, an owed repair first as ever ([`order`]), so the brief's
// departure test ranks a task off the list, or later in it, below the pick. A listed task ticked or handed in is skipped; when every
// one is, the run is DONE and its line ([`State::done`]) is what `make builder-next` and the pool-idle Stop say.
// GUARD_EDIT_OK: feature 477 T344 - adding an operation, the run list's allow-list and order in the ranking

use std::path::Path;

// GUARD_EDIT_OK: feature 477 T424 - the box's line read whatever its mark, and staging's branch, for mark
use super::super::staging_start::{task_line, STAGING};
use super::{boxes, dir_of, Ground, Passed, Ranked, Source, Work};
use l7r_lane::pool_hold::run::Run;

// The run standing and what is left of it, as a ranking read it.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct State {
    // The run list as recorded.
    pub run: Run,
    // Its tasks not yet ticked or handed in, in its order (an in-flight task among them).
    pub left: Vec<String>,
}

impl State {
    // The line saying the run is done, none while a listed task is left and it runs. It counts
    // the follow-ups that joined.
    #[must_use]
    pub fn done(&self) -> Option<String> {
        let r = &self.run;
        let joined = match r.joined.len() {
            0 if !r.follow => String::new(),
            n => format!(", {n} follow-up(s) joined"),
        };
        let then = "nothing else is handed out until make pool-run TASKS=\"...\" names a new list, or make pool-resume (or make pool-run CLEAR=1) returns the pool to the scheduling policy";
        self.left.is_empty().then(|| {
            format!(
                "the run list is done ({}{joined}): {then}",
                r.tasks.join(", ")
            )
        })
    }

    // The line naming what is left of the run, none once it is done.
    #[must_use]
    pub fn standing(&self) -> Option<String> {
        (!self.left.is_empty()).then(|| {
            format!(
                "the run list stands, {} of {} left: {} (make pool-run lists it, make pool-run CLEAR=1 ends it)",
                self.left.len(),
                self.run.tasks.len(),
                self.left.join(", ")
            )
        })
    }
}

// Why a piece of work off the list is passed over.
pub const OFF: &str =
    "not on the run list, make pool-run (make pool-run CLEAR=1 or make pool-resume ends it)";

// The run standing over the clone `g` reads, if any.
fn standing(g: &Ground) -> Option<Run> {
    l7r_lane::pool_hold::run::read(&super::super::common_of(g.clone))
}

// The tasks the run lists, `<key> <task>` (a repair's id left out), or with no run standing the priority's (501 T62: ranked first,
// a task of a feature not put forward was yet dropped): put forward by `unlisted_of` whatever their feature's form.
pub(super) fn listed(g: &Ground) -> Vec<String> {
    let mut names = standing(g).map_or_else(|| priority_of(g.clone), |r| r.tasks);
    names.retain(|t| t.contains(' '));
    names
}

// GUARD_EDIT_OK: feature 477 T493 - every lane repair is the run's: the lane's own work, never confined by the list
// Is the work `w` the run's: a listed task, or any lane repair (477 T493: 477 T344 kept only a repair listed by its id or of a
// listed task, and on 2026-12-13 the lane's fix-up r499, its tasks unlisted, waited 4 h with `origin/main` still - passed over
// here, no run-list pick of the runner's, and no owed repair to the count's pass, 470 T66).
fn ours(run: &Run, w: &Work) -> bool {
    matches!(w.source, Source::Repair(_))
        || w.tasks
            .iter()
            .any(|t| run.place(&format!("{} {t}", w.key)).is_some())
}

// THE ALLOW-LIST: where a run stands, each piece of `out` that is not the run's dropped, said in `passed` as [`OFF`];
// with what is left of the run. None where no run stands.
pub(super) fn confine(out: &mut Vec<Work>, g: &Ground, passed: &mut Vec<Passed>) -> Option<State> {
    let run = standing(g)?;
    out.retain(|w| {
        if ours(&run, w) {
            return true;
        }
        passed.push(Passed {
            name: w.name(),
            why: OFF.to_owned(),
        });
        false
    });
    // GUARD_EDIT_OK: feature 477 T640 - a slow ranking: each listed feature's tasks read once, from the ranking's reads (2,969 `git
    // show` and 460 `git cat-file` starts of one `make queue`, 2026-12-17)
    let mut features: std::collections::BTreeMap<&str, Listed> = std::collections::BTreeMap::new();
    let left = run
        .tasks
        .iter()
        .filter(|name| {
            let Some((key, id)) = name.split_once(' ') else {
                return false;
            };
            if g.on_main.contains(*name) || g.uncarried.contains(&format!("{key}-{id}")) {
                return false;
            }
            let f = features.entry(key).or_insert_with(|| Listed::read(g, key));
            // GUARD_EDIT_OK: feature 477 T424 - a name make pool-run keeps with no box read yet is left; only a ticked one is not
            f.open.iter().any(|t| t == id) || f.mark(g, id) == Mark::Absent
        })
        .cloned()
        .collect();
    Some(State { run, left })
}

// A feature the run lists, as one ranking reads it (477 T640): read once for all its listed names, where [`mark`] reads each
// name's feature afresh.
struct Listed {
    // Its open boxes' ids, read in the clone's tree's directory as the ranking reads them; none where the tree lacks it.
    open: Vec<String>,
    // Its directory as [`mark`] finds it (a feature only `staging` holds too), none where there is no such feature.
    dir: Option<std::path::PathBuf>,
    // Its tasks, every part, as [`mark`] reads them.
    tasks: String,
    // Its archived tasks, read at the first name its tasks do not hold.
    done: std::cell::OnceCell<String>,
}

impl Listed {
    // The feature keyed `key` under the clone `g` reads, its files read through the ranking's reads.
    fn read(g: &Ground, key: &str) -> Self {
        let own = dir_of(g.clone, key);
        let open = own
            .as_deref()
            .map(|d| boxes(d, g.reads).0.into_iter().map(|(t, _)| t).collect())
            .unwrap_or_default();
        let dir = own.or_else(|| staged_dir(g.clone, key));
        let tasks = dir.as_deref().map_or_else(String::new, |d| {
            l7r_records::features::archive::tasks_parts::full_with(&|n| Some(g.reads.spec(d, n)))
        });
        Self {
            open,
            dir,
            tasks,
            done: std::cell::OnceCell::new(),
        }
    }

    // [`mark`] of its task `id`.
    fn mark(&self, g: &Ground, id: &str) -> Mark {
        let Some(d) = &self.dir else {
            return Mark::Absent;
        };
        let line = task_line(&self.tasks, id)
            .or_else(|| task_line(self.done.get_or_init(|| g.reads.done(d)), id));
        mark_of(line.as_deref())
    }
}

// Whether the listed `name` (`477 T344`) has an open box in its feature's tasks under `clone`, as [`mark`] reads them: `make
// pool-run` refuses a name with no box at all (a plan review of 477 T344: a typo counted done, and the done line named it
// finished). A repair's id (`r224`) is the lane's, never a box: always open here.
#[must_use]
pub fn open(clone: &Path, name: &str) -> bool {
    mark(clone, name) == Mark::Open
}

// GUARD_EDIT_OK: feature 477 T424 - adding an operation, a listed name's box read open, ticked or absent, a feature only staging holds too
// What a listed name's box reads ([`mark`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    // An open box, or a repair's id.
    Open,
    // A ticked box, in its feature's tasks or their archive.
    Ticked,
    // No box: a wrong id or feature, or a line not on the branch read yet (a builder's tree holds it).
    Absent,
}

// The box of the listed `name` (`477 T424`) under `clone`, read where the ranking reads a feature's tasks
// ([`crate::builder_queue::facts::spec_text`]: `staging` at `hand-in-base` `staged`), its archive beside it; a feature whose
// directory the clone's tree lacks is found on `staging` (477 T424: on 2026-12-12 485, filed onto `staging`, was refused by `make
// pool-run` until the coordinator's tree took it). A repair's id is [`Mark::Open`].
#[must_use]
pub fn mark(clone: &Path, name: &str) -> Mark {
    let Some((key, id)) = name.split_once(' ') else {
        return Mark::Open;
    };
    let Some(d) = feature_dir(clone, key) else {
        return Mark::Absent;
    };
    let read = |n: &str| crate::builder_queue::facts::spec_text(&d, n);
    let tasks = l7r_records::features::archive::tasks_parts::full_with(&|n| Some(read(n)));
    let line = task_line(&tasks, id)
        .or_else(|| task_line(&crate::builder_queue::facts::done_text(&d), id));
    mark_of(line.as_deref())
}

// GUARD_EDIT_OK: feature 477 T640 - mark's reading of a box's line shared with a ranking's listed features
// What a box's `line` reads: open, ticked, or no line at all.
fn mark_of(line: Option<&str>) -> Mark {
    match line.map(str::trim_start) {
        Some(l) if l.starts_with("- [ ]") => Mark::Open,
        Some(_) => Mark::Ticked,
        None => Mark::Absent,
    }
}

// GUARD_EDIT_OK: feature 477 T436 - adding an operation, a feature's open boxes read where mark reads a box, for make prioritize
// The feature keyed `key` under `clone` as [`mark`] finds it (a feature only `staging` holds too): its open boxes (id and the rest
// of the line) and its `queue.txt`'s text (empty where it has none), read where the ranking reads them; none where no such feature
// is.
#[must_use]
pub fn feature(clone: &Path, key: &str) -> Option<(Vec<(String, String)>, String)> {
    let d = feature_dir(clone, key)?;
    let read = |n: &str| crate::builder_queue::facts::spec_text(&d, n);
    Some((super::boxes_by(&read).0, read("queue.txt")))
}

// The directory under `clone/specs` of the feature keyed `key` as `staging` names it, where the clone's tree lacks it; none where
// `staging` holds none.
pub(super) fn staged_dir(clone: &Path, key: &str) -> Option<std::path::PathBuf> {
    let names = super::super::facts::git_ok(clone, &["ls-tree", "--name-only", STAGING, "specs/"])?;
    names
        .lines()
        .map(|n| clone.join(n))
        .find(|d| super::super::key_of(d) == key)
}

// The feature keyed `key`'s directory, the clone's own or the one `staging` alone holds ([`staged_dir`]).
pub(in crate::builder_queue) fn feature_dir(clone: &Path, key: &str) -> Option<std::path::PathBuf> {
    dir_of(clone, key).or_else(|| staged_dir(clone, key))
}

// The run's place of the work `w`: its first listed task's; none off the list. A repair is never asked: [`order`] ranks an owed
// repair first, as the policy does.
fn place(run: &Run, w: &Work) -> Option<usize> {
    w.tasks
        .iter()
        .filter_map(|t| run.place(&format!("{} {t}", w.key)))
        .min()
}

// GUARD_EDIT_OK: feature 494 T67 - adding an operation, the listed tasks passed over above the pick, each with its reason
// Why a listed task is passed over where no reading of the ranking names a cause.
pub const UNSAID: &str =
    "not offered by the ranking: its box is on no branch read yet, or a ruling holds its feature";

// THE LISTED TASKS PASSED OVER ABOVE THE PICK (494 T67): each task left of the run list `r` read that stands before `pick` (the work
// handed out; where it is none, or a lane repair, the list's first task the ranking offers; where none is offered, the list's end),
// that the ranking does not offer and no tree holds, by its place in the list (from 1), with why. WHY: on 2026-12-19 07:16Z to
// 07:30Z the runner filled five trees from places 2, 5, 6 and 53 on while place 1 stood unoffered, and no reader said so.
#[must_use]
pub fn passed_over(r: &super::Ranking, pick: Option<&Work>) -> Vec<(usize, Passed)> {
    let Some(State { run, left }) = &r.run else {
        return Vec::new();
    };
    let at = |w: &Work| match w.source {
        Source::Repair(_) => None,
        _ => place(run, w),
    };
    let end = pick
        .and_then(at)
        .or_else(|| r.work.iter().find_map(|w| at(&w.work)))
        .unwrap_or(run.tasks.len());
    run.tasks
        .iter()
        .take(end)
        .enumerate()
        .filter(|(_, t)| left.contains(t))
        .filter(|(_, t)| !r.held.iter().any(|h| has(&h.feature, &h.tasks, t)))
        .filter(|(_, t)| !r.work.iter().any(|w| has(&w.work.key, &w.work.tasks, t)))
        .map(|(n, t)| {
            let (name, why) = (t.clone(), why_of(r, t));
            (n + 1, Passed { name, why })
        })
        .collect()
}

// Why a prioritized task with a hand-in ref is left out ([`unticked`]).
pub const HANDED: &str = "handed in, its hand-in waiting on the lane";

// Is `name` (`462 T301`) one of `tasks` of the feature keyed `key`?
fn has(key: &str, tasks: &[String], name: &str) -> bool {
    tasks.iter().any(|t| name == format!("{key} {t}"))
}

// Why the ranking `r` offers no work of the task `name`: its own reason for passing it over, its queue line's, the sizing rule's,
// else [`UNSAID`].
fn why_of(r: &super::Ranking, name: &str) -> String {
    let said = r.passed.iter().find(|p| {
        let (key, tasks) = p.name.split_once(' ').unwrap_or_default();
        tasks.split(',').any(|t| name == format!("{key} {t}"))
    });
    said.map(|p| p.why.clone())
        .or_else(|| r.boards.iter().find_map(|b| entry_why(b, name)))
        // GUARD_EDIT_OK: feature 499 T17 - an unlisted task set aside by the sizing rule said with its reason
        .or_else(|| {
            r.oversized
                .iter()
                .find(|u| u.name == name)
                .map(|u| sized_out(&u.why))
        })
        .unwrap_or_else(|| UNSAID.to_owned())
}

// GUARD_EDIT_OK: feature 501 T62 - adding an operation, every prioritized task left out of the offers named with its reason
// THE PRIORITY'S TASKS LEFT OUT (501 T62): each task `make prioritize` ranks with no run standing that the ranking `r` offers no work
// of, by its place in the priority (from 1), with why - wherever the pick stands, since the priority confines nothing and a task
// left out of it is seen nowhere else. A ticked one is no longer the priority's ([`unticked`]). WHY: on 2026-12-21 501 T49, place 1,
// stood left out while lower-ranked tasks were built, and `make builder-next` said its reason only where it named no pick at all.
#[must_use]
pub fn priority_over(r: &super::Ranking) -> Vec<(usize, Passed)> {
    let offered = |t: &str| r.work.iter().any(|w| has(&w.work.key, &w.work.tasks, t));
    let why = |t: &str| {
        let tree = r.held.iter().find(|h| has(&h.feature, &h.tasks, t));
        let owed = r.owed.iter().find(|o| o.name() == t);
        match (tree, owed) {
            (Some(h), _) => format!("in flight ({})", h.tree.display()),
            (None, Some(o)) => format!("handed in: {}", o.why()),
            (None, None) => why_of(r, t),
        }
    };
    r.priority
        .iter()
        .filter(|(_, t)| !offered(t))
        .map(|(n, t)| {
            let (name, why) = (t.clone(), why(t));
            (*n, Passed { name, why })
        })
        .collect()
}

// The names of the priority `first` whose box is not ticked, each with its place in it (from 1); one whose hand-in waits on the
// lane, which the ranking drops in silence, said in `passed`.
pub(super) fn unticked(
    g: &Ground,
    first: &[String],
    passed: &mut Vec<Passed>,
) -> Vec<(usize, String)> {
    let mut features: std::collections::BTreeMap<&str, Listed> = std::collections::BTreeMap::new();
    let mut out = Vec::new();
    for (n, name) in first.iter().enumerate() {
        let (key, id) = name.split_once(' ').unwrap_or_default();
        let f = features.entry(key).or_insert_with(|| Listed::read(g, key));
        if f.mark(g, id) == Mark::Ticked {
            continue;
        }
        if g.uncarried.contains(&format!("{key}-{id}")) {
            passed.push(Passed {
                name: name.clone(),
                why: HANDED.to_owned(),
            });
        }
        out.push((n + 1, name.clone()));
    }
    out
}

// How a task set aside by the brief's sizing rule for `why` is said.
fn sized_out(why: &str) -> String {
    format!("its own brief is refused by the sizing rule: {why}")
}

// Why the queue `b` hands out no entry of the task `name`: what its first open entry waits on, the task in flight it overlaps, or
// the sizing rule's refusal of its brief; none where no open entry names it.
fn entry_why(b: &super::Board, name: &str) -> Option<String> {
    use super::super::State as Entered;
    let id = name.strip_prefix(&format!("{} ", b.key))?;
    let mut ours = b.entries.iter().zip(&b.states).enumerate();
    ours.find_map(|(i, (e, s))| match s {
        _ if !e.tasks.iter().any(|t| t == id) => None,
        Entered::Waiting(on) => Some(format!("its queue line waits on {on}")),
        Entered::Ready => {
            let clash = b.next.clashing.iter().find(|(n, _)| *n == i);
            clash.map(|(_, why)| why.clone()).or_else(|| {
                let why = super::refusal(e)?;
                Some(sized_out(&why))
            })
        }
        _ => None,
    })
}

// GUARD_EDIT_OK: feature 477 T419 - adding an operation, the run list's picks the lane's runner takes passed over for the session
// The `move` the lane's runner logs where its brief of a listed task was refused or its builder did not start (the lane crate's
// `dispatch::run::REFUSED`, 477 T416): that task is the session's again under that run list ([`runners`]).
pub const RUNNER_REFUSED: &str = "run-refused";

// Why the session's offer passes over a run-list pick the lane's runner takes ([`runners`]).
pub const RUNNER_TAKES: &str = "the lane's runner takes it (run-dispatch=runner), briefing the run list's next task as a tree frees";

// GUARD_EDIT_OK: feature 477 T482 - adding an operation: the run's lane repairs passed over as the runner's too
// THE RUN LIST'S PICKS THE LANE'S RUNNER TAKES (477 T419): where the run list `run` stands, the `run-dispatch` knob is `runner`
// (`l7r_lane::tiers::run_dispatches`) and the lane's runner lives (`l7r_lane::lane_wake::runner_lives`), each piece of `work` the
// runner's sweep would brief itself - a listed task, or a lane repair the run keeps ([`confine`]: of a listed task or listed by
// its id; 477 T482), whose command is a `make builder-brief`, as the lane crate's `dispatch::run::listed` takes it - is passed
// over (named by [`runner_name`]), unless that runner logged a [`RUNNER_REFUSED`] move for it under this run
// list (it gave the task back). The work kept, and each piece passed over by name. Asked by the session's offers alone - `make
// builder-next`, the pool-idle Stop, `make lane-wait`'s offer and the watchdog's free tree - never by the runner's own walk
// (`super::super::runner_walk_in`). WHY: those offers named the pick the runner takes within its 5 s poll, so a session that
// briefed it in that window gave the task's held tree to a second builder - as `repairs::runner_owned` passes the runner's
// repairs over (468 T141). Where no runner lives (or the knob is `session`) the session's offer is as before. And the run's
// lane repairs (477 T482): on 2026-12-13 lane-446's per-task eject repairs r492-r498, ranked "an owed repair first of all", were
// offered to the session alone, which briefed them as builder subagents of its own, each waking it.
// GUARD_EDIT_OK: feature 477 T482 - the doc's why for the repairs passed over
#[must_use]
pub fn runners<'a>(
    read: &l7r_lane::lane_wake::Reading,
    run: Option<&State>,
    work: Vec<&'a Ranked>,
) -> (Vec<&'a Ranked>, Vec<String>) {
    // GUARD_EDIT_OK: feature 477 T419 - adding an operation: the session's offers pass over the run list's picks the runner takes
    let common = read.common();
    let Some(run) = run
        .map(|s| &s.run)
        // GUARD_EDIT_OK: feature 486 T23 - a runner its supervisor restarts takes its picks within the grace
        .filter(|_| {
            l7r_lane::tiers::run_dispatches(common)
                && l7r_lane::lane_wake::runner_or_restart(common)
        })
    else {
        return (work, Vec::new());
    };
    // its own kept lines: a `run-refused` move holds no token of the reading's `LANE_READ` (GUARD_EDIT_OK: feature 477 T419)
    let lane = l7r_base::names::lane_dir(common).join(l7r_base::names::LANE_LOG);
    let refused = l7r_lane::lane_log::kept::lines_kept(&lane, common, &["\"run-refused\""]);
    let given_back = |name: &str| {
        refused.iter().any(|l| {
            l["event"] == "move"
                && l["move"] == RUNNER_REFUSED
                && l["run"] == run.utc.as_str()
                && l["task"] == name
        })
    };
    // GUARD_EDIT_OK: feature 477 T482 - the run's lane repairs are the runner's too, said and given back by their own name
    let (taken, kept): (Vec<&Ranked>, Vec<&Ranked>) = work.into_iter().partition(|w| {
        let name = runner_name(&w.work);
        let ours = matches!(w.work.source, Source::Repair(_)) || run.place(&name).is_some();
        ours && w.work.command.starts_with("make builder-brief ") && !given_back(&name)
    });
    (
        kept,
        taken.into_iter().map(|w| runner_name(&w.work)).collect(),
    )
}

// GUARD_EDIT_OK: feature 477 T482 - adding an operation, the name the runner briefs and gives back a piece of work by
// The name the lane's runner briefs the work `w` by, and gives it back by ([`RUNNER_REFUSED`]): a listed task's `477 T416`, a lane
// repair's `477 T455 (repair r492)` - so a repair's refusal gives back the repair alone, never its task (477 T482).
#[must_use]
pub fn runner_name(w: &Work) -> String {
    match &w.source {
        Source::Repair(id) => format!("{} (repair {id})", w.name()),
        _ => w.name(),
    }
}

// GUARD_EDIT_OK: feature 477 T419 - adding an operation, the runner's picks as make builder-next says them
// [`runners`] over the ranking `r`, as `make builder-next` asks it under the git common directory `common`: each piece passed over
// said as a line (`passed over: <name> - ` [`RUNNER_TAKES`]).
#[must_use]
pub fn runners_said<'a>(common: &Path, r: &'a super::Ranking) -> (Vec<&'a Ranked>, Vec<String>) {
    let read = l7r_lane::lane_wake::Reading::new(common.to_path_buf());
    let (kept, taken) = runners(&read, r.run.as_ref(), r.work.iter().collect());
    let said = taken
        .iter()
        .map(|n| format!("passed over: {n} - {RUNNER_TAKES}"));
    (kept, said.collect())
}

// GUARD_EDIT_OK: feature 477 T436 - adding an operation, the priority with no run standing ranked first after an owed repair
// The priority set with no run standing over the clone `clone` (`make prioritize`, [`l7r_lane::pool_hold::run::standing_priority`]).
#[must_use]
pub fn priority_of(clone: &Path) -> Vec<String> {
    l7r_lane::pool_hold::run::standing_priority(&super::super::common_of(clone))
}

// THE PRIORITY WITH NO RUN STANDING (477 T436; the GM 2026-12-12: "when I ask for something to be prioritized that's not something
// our tooling supports, i.e. you need to remember to do something about it?"): each of `ranked` holding a name of `first` ranked
// after the owed repairs and before all other work, in `first`'s order; every other piece keeps the policy's order behind them.
// Nothing is passed over: the pool still hands out by policy once the priority is worked.
pub fn prioritized(ranked: &mut [Ranked], first: &[String]) {
    if first.is_empty() {
        return;
    }
    for r in ranked.iter_mut() {
        if matches!(r.work.source, Source::Repair(_)) {
            continue;
        }
        let at = r
            .work
            .tasks
            .iter()
            .filter_map(|t| {
                first
                    .iter()
                    .position(|f| *f == format!("{} {t}", r.work.key))
            })
            .min();
        let Some(n) = at else {
            r.key.0 += 1;
            continue;
        };
        r.key.0 = 1;
        r.key.1 = std::cmp::Reverse(None);
        r.key.2 = n;
        r.why = format!(
            "place {} of the priority, make prioritize - first after an owed repair",
            n + 1
        );
        r.short.clone_from(&r.why);
    }
    ranked.sort_by(|a, b| a.key.cmp(&b.key));
    // GUARD_EDIT_OK: feature 477 T436 - merge with T419's runners, both operations kept
}

// THE GM'S ORDER: each of `ranked` given its rank under the run - an owed repair first as the policy ranks it (0), then the list's
// order (1 on), work off the list last - and sorted by it.
pub fn order(ranked: &mut [Ranked], run: &Run) {
    for r in ranked.iter_mut() {
        if matches!(r.work.source, Source::Repair(_)) {
            continue;
        }
        let at = place(run, &r.work);
        r.key.0 = at.map_or(usize::MAX, |n| n + 1);
        r.key.1 = std::cmp::Reverse(None);
        r.key.2 = 0;
        if let Some(n) = at {
            r.why = format!("place {} of the run list, make pool-run", n + 1);
            r.short.clone_from(&r.why);
        }
    }
    ranked.sort_by(|a, b| a.key.cmp(&b.key));
}
