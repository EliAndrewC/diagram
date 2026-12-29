// PROCESS: `POOL_TREES_KEPT_BUSY.run_list`
// THE RUN LIST IN THE RANKING ([`karo_lane::pool_hold::run`]): while `make pool-run TASKS=` stands, the ranking offers only the
// tasks it lists, in its order, and every lane repair owed; every other piece of work is passed over, said as off the list
// ([`confine`]). A listed task is put forward whatever its feature's form or class ([`listed`], read by `unlisted_of`), while
// every other check still applies - a ruling, a parked stage, a wait, a held tree's paths, a hand-in already made. Its rank is
// its place in the list, an owed repair first ([`order`]), so the brief's departure test ranks a task off the list, or later in
// it, below the pick. A listed task ticked or handed in is skipped; when every one is, the run is DONE and its line
// ([`State::done`]) is what `make builder-next` and the pool-idle Stop say.

use std::path::Path;

// the reader of a box's line whatever its mark, and staging's branch, for [`mark`]
use super::super::light::Lights;
use super::super::staging_start::{task_line, task_lines, STAGING};
use super::designated::{self, Member, Set};
use super::{boxes, dir_of, Ground, Passed, Ranked, Source, Work};
use karo_lane::pool_hold::run::Run;

// The run standing and what is left of it, as a ranking read it.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct State {
    // The run list as recorded.
    pub run: Run,
    // Its tasks not yet ticked or handed in, in its order (an in-flight task among them).
    pub left: Vec<String>,
    // The open designated tasks with why each is in, where `run` is the designated work's; `left` then names those not handed in.
    #[serde(default)]
    pub members: Vec<Member>,
}

impl State {
    // The line saying the run is done, none while a listed task is left. It counts the follow-ups that joined.
    #[must_use]
    pub fn done(&self) -> Option<String> {
        let r = &self.run;
        if let Some(d) = &r.designated {
            let named: Vec<&str> = d.names.iter().chain(&d.last).map(String::as_str).collect();
            return self.left.is_empty().then(|| format!("the designated work is done ({}): nothing else is handed out until the week's usage resets, make designate ADD=\"...\" adds to it or CLEAR=1 ends it", named.join(", ")));
        }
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
        if self.run.designated.is_some() {
            return (!self.left.is_empty()).then(|| format!("only the designated work is handed out, {} open (make designate lists it, CLEAR=1 ends it)", self.left.len()));
        }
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
    karo_lane::pool_hold::run::read(&super::super::common_of(g.clone))
}

// The tasks the run lists, `<key> <task>` (a repair's id left out), or with no run standing the priority's: put forward by
// `unlisted_of` whatever their feature's form, since a task ranked first is of no use where its feature is not put forward.
pub(super) fn listed(g: &Ground) -> Vec<String> {
    if let Some(all) = designated::of(g) {
        return all.members.into_iter().map(|m| m.name).collect();
    }
    let mut names = standing(g).map_or_else(|| priority_of(g.clone), |r| r.tasks);
    names.retain(|t| t.contains(' '));
    names
}

// Is the work `w` the run's: a listed task, or any lane repair, listed or not. A repair is the lane's own work: passed over here,
// it would be neither the runner's pick nor an owed repair, and the lane would stand still until someone saw it.
fn ours(run: &Run, w: &Work) -> bool {
    matches!(w.source, Source::Repair(_))
        || w.tasks
            .iter()
            .any(|t| run.place(&format!("{} {t}", w.key)).is_some())
}

// THE ALLOW-LIST: where a run stands, each piece of `out` that is not the run's dropped, said in `passed` as [`OFF`];
// with what is left of the run. None where no run stands.
pub(super) fn confine(out: &mut Vec<Work>, g: &Ground, passed: &mut Vec<Passed>) -> Option<State> {
    if let Some(all) = designated::of(g) {
        return Some(confined(out, g, passed, all));
    }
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
    // each listed feature's tasks are read once, from the ranking's reads: read afresh for each name, a long list starts
    // thousands of git processes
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
            // a name with no box on a branch read yet is still left to do; only a ticked one is not
            f.open.iter().any(|t| t == id) || f.mark(g, id) == Mark::Absent
        })
        .cloned()
        .collect();
    Some(State {
        run,
        left,
        members: Vec::new(),
    })
}

// [`confine`] to the designated work `all`: what is outside is dropped as [`designated::OFF`], and a last one as [`designated::LAST`] while
// another member will still be done.
fn confined(out: &mut Vec<Work>, g: &Ground, passed: &mut Vec<Passed>, all: Set) -> State {
    out.retain(|w| {
        let names: Vec<String> = w.tasks.iter().map(|t| format!("{} {t}", w.key)).collect();
        let repair = matches!(w.source, Source::Repair(_));
        let Some(why) = all.passed(&names).filter(|_| !repair) else {
            return true;
        };
        // one no brief would take could not start were it taken in
        let large = super::passed::command_refusal(&w.command).filter(|_| why == designated::OFF);
        passed.push(Passed {
            name: w.name(),
            why: large.map_or_else(|| why.to_owned(), |r| format!("too large for a brief, {r}")),
        });
        false
    });
    State {
        run: standing(g).unwrap_or_default(),
        left: all.left,
        members: all.members,
    }
}

// A feature the run lists, as one ranking reads it: read once for all its listed names, where [`mark`] reads each name's feature
// afresh.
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
            g.reads.spec(d, karo_records::features::tasks::OPEN)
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

// Whether the listed `name` (`477 T344`) has an open box in its feature's tasks under `clone`, as [`mark`] reads them. A ticked
// box and no box at all both read not open; [`mark`] tells them apart. A repair's id (`r224`) is the lane's, never a box: always
// open here.
#[must_use]
pub fn open(clone: &Path, name: &str) -> bool {
    mark(clone, name) == Mark::Open
}

// What a listed name's box reads ([`mark`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    // An open box, or a repair's id.
    Open,
    // A ticked box, in its feature's tasks or their archive.
    Ticked,
    // No box: a wrong id or feature, or a line not on the branch read yet (a builder's tree holds it). `make pool-run` refuses
    // such a name, so a mistyped one never counts as done.
    Absent,
}

// The box of the listed `name` (`477 T424`) under `clone`, read where the ranking reads a feature's tasks
// ([`crate::builder_queue::facts::spec_text`]: `staging`), its archive beside it. A feature whose
// directory the clone's tree lacks is found on `staging`, so one just filed there can be listed before the coordinator's tree
// takes it. A repair's id is [`Mark::Open`].
#[must_use]
pub fn mark(clone: &Path, name: &str) -> Mark {
    let Some((key, id)) = name.split_once(' ') else {
        return Mark::Open;
    };
    let Some(d) = feature_dir(clone, key) else {
        return Mark::Absent;
    };
    mark_of(boxes_of(&d).get(id).map(String::as_str))
}

// What the task `name` (`462 T533`) says of itself under `clone`, read where [`mark`] reads its box: its line, and the text of its own
// file where it has one, less the notes folded into it: whoever files one says nothing of why a builder stopped (S2446), and a file
// with none reads as before it had any. None for a repair's id, and where no box of it is read.
pub(super) fn said_of(clone: &Path, name: &str) -> Option<String> {
    let (key, id) = name.split_once(' ')?;
    let d = feature_dir(clone, key)?;
    let line = boxes_of(&d).get(id).cloned()?;
    let texts = own_texts(&d);
    let text = texts.get(&karo_records::features::tasks::id_key(id));
    let text = text.map_or("", String::as_str);
    let text = karo_records::features::task_view::notes_of(text).1;
    Some(format!("{line}\n{}", text.trim_start_matches('\n')))
}

// The text of each task of the feature directory `d` that is a file of its own, by its id's key; a malformed one's is none. Kept a ranking:
// the standalone tasks are thousands of files, and each done task the designated walk meets asked for a copy of them all.
fn own_texts(d: &Path) -> std::rc::Rc<std::collections::HashMap<String, String>> {
    crate::builder_queue::memo::kept("own task texts", d, || {
        let mut texts = std::collections::HashMap::new();
        for f in crate::builder_queue::facts::task_files(d) {
            let own = karo_records::features::task_view::own_id(&f);
            let key = karo_records::features::tasks::id_key(own);
            texts
                .entry(key)
                .or_insert_with(|| f.task.map_or_else(|_| String::new(), |t| t.text));
        }
        std::rc::Rc::new(texts)
    })
}

// The box's line of the task `name` under `clone`, its title and tags alone ([`said_of`]).
pub(in crate::builder_queue) fn line_of(clone: &Path, name: &str) -> Option<String> {
    said_of(clone, name)?.lines().next().map(str::to_owned)
}

// The box lines of the feature directory `d` by their tasks' ids, a task's line in `tasks.md` before one in its archive. Kept a ranking: each
// standalone task a wait names asked for all of them again, every task's file read each time.
fn boxes_of(d: &Path) -> std::rc::Rc<std::collections::HashMap<String, String>> {
    crate::builder_queue::memo::kept("box lines", d, || {
        let open = crate::builder_queue::facts::spec_text(d, karo_records::features::tasks::OPEN);
        let mut lines = task_lines(&crate::builder_queue::facts::done_text(d));
        lines.extend(task_lines(&open));
        std::rc::Rc::new(lines)
    })
}

// What a box's `line` reads: open, ticked, or no line at all.
fn mark_of(line: Option<&str>) -> Mark {
    match line.map(str::trim_start) {
        Some(l) if l.starts_with("- [ ]") => Mark::Open,
        Some(_) => Mark::Ticked,
        None => Mark::Absent,
    }
}

// The open boxes (id and the rest of the line) of the feature keyed `key` under `clone` as [`mark`] finds it (a feature only `staging`
// holds too), read where the ranking reads them; none where no such feature is.
#[must_use]
pub fn feature(clone: &Path, key: &str) -> Option<Vec<(String, String)>> {
    let d = feature_dir(clone, key)?;
    let read = |n: &str| crate::builder_queue::facts::spec_text(&d, n);
    Some(super::boxes_by(&read).0)
}

// The directory under `clone` of the feature keyed `key` as `staging` names it, where the clone's tree lacks it; none where
// `staging` holds none.
pub(super) fn staged_dir(clone: &Path, key: &str) -> Option<std::path::PathBuf> {
    karo_records::features::spec_dir::all_at(clone, STAGING)
        .iter()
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

// Why a listed task is passed over where no reading of the ranking names a cause.
pub const UNSAID: &str =
    "not offered by the ranking: its box is on no branch read yet, or a ruling holds its feature";

// THE LISTED TASKS PASSED OVER ABOVE THE PICK: each task left of the run list `r` read that stands before `pick` (the work handed
// out; where it is none, or a lane repair, the list's first task the ranking offers; where none is offered, the list's end), that
// the ranking does not offer and no tree holds, by its place in the list (from 1), with why. Unsaid, trees fill from later places
// while the list's first task stands unoffered and nobody is told.
#[must_use]
pub fn passed_over(r: &super::Ranking, pick: Option<&Work>) -> Vec<(usize, Passed)> {
    let Some(State { run, left, .. }) = &r.run else {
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

// Why the ranking `r` offers no work of the task `name`: its own reason for passing it over, the sizing rule's,
// else [`UNSAID`].
fn why_of(r: &super::Ranking, name: &str) -> String {
    let said = r.passed.iter().find(|p| {
        let (key, tasks) = p.name.split_once(' ').unwrap_or_default();
        tasks.split(',').any(|t| name == format!("{key} {t}"))
    });
    said.map(|p| p.why.clone())
        // an unlisted task set aside by the sizing rule is said with its reason
        .or_else(|| {
            r.oversized
                .iter()
                .find(|u| u.name == name)
                .map(|u| sized_out(&u.why))
        })
        .unwrap_or_else(|| UNSAID.to_owned())
}

// THE PRIORITY'S TASKS LEFT OUT: each task `make prioritize` ranks with no run standing that the ranking `r` offers no work of,
// by its place in the priority (from 1), with why - wherever the pick stands, since the priority confines nothing and a task left
// out of it is seen nowhere else while there is a pick. A ticked one is no longer the priority's ([`unticked`]).
#[must_use]
pub fn priority_over(r: &super::Ranking) -> Vec<(usize, Passed)> {
    r.priority
        .iter()
        .filter_map(|(n, t)| {
            let (name, why) = (t.clone(), left_out(r, t)?);
            Some((*n, Passed { name, why }))
        })
        .collect()
}

// Why the ranking `r` offers no work of the task `name`; none where it offers it.
#[must_use]
pub fn left_out(r: &super::Ranking, name: &str) -> Option<String> {
    let offered = |w: &Ranked| has(&w.work.key, &w.work.tasks, name);
    if r.work.iter().any(offered) {
        return None;
    }
    let tree = r.held.iter().find(|h| has(&h.feature, &h.tasks, name));
    let owed = r.owed.iter().find(|o| o.name() == name);
    Some(match (tree, owed) {
        (Some(h), _) => format!("in flight ({})", h.tree.display()),
        (None, Some(o)) => format!("handed in: {}", o.why()),
        (None, None) => why_of(r, name),
    })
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

// The `move` the lane's runner logs where its brief of a listed task was refused or its builder did not start (the lane crate's
// `dispatch::run::REFUSED`): that task is the session's again under that run list ([`runners`]).
pub const RUNNER_REFUSED: &str = "run-refused";

// Why the session's offer passes over a run-list pick the lane's runner takes ([`runners`]).
pub const RUNNER_TAKES: &str = "the lane's runner takes it (run-dispatch=runner), briefing the run list's next task as a tree frees";

// GUARD_EDIT_OK: feature 511 T23 - adding an operation, the ranking's picks taken by the runner with no run list standing
// How many of the runner's picks are said by name: with no run list the runner takes the whole ranking, hundreds of tasks.
// PROCESS: NONE
const TAKEN_SAID: usize = 5;

// THE PICKS THE LANE'S RUNNER TAKES: where the run list `run` stands, or its stand-in where the runner works the ranking with
// none (`karo_lane::pool_hold::run::dispatching`), the `run-dispatch` knob is `runner` (`karo_lane::tiers::run_dispatches`) and
// the runner that starts the builders lives or is being restarted (`karo_lane::lane_wake::dispatcher_lives`), each piece of `work`
// that runner's sweep would brief itself - a task the run takes or a lane repair, whose command is a `make builder-brief`, as the
// lane crate's `dispatch::run::listed` takes it - is passed over (named by [`runner_name`]). The work kept, and each piece passed
// over by name.
//
// A listed task that runner logged a [`RUNNER_REFUSED`] move for under this list is given back to the session. Under the stand-in
// nothing is: the session set no list and waits for none of its tasks, the runner tries each refused one again itself, and handing
// them back would name to the session, one after another, whatever the ranking holds that cannot be briefed yet.
//
// A research task is no pick of this walk under the stand-in ([`left_research`]).
//
// Asked for the session alone - its offers (`make builder-next`, the pool-idle Stop, `make lane-wait`'s offer and the watchdog's
// free tree) and the departure test of its own `make builder-brief` - never by the runner's own walk
// (`super::super::runner_walk_in`). Those offers would else name the pick the runner takes within its few seconds' poll, and a
// session that briefed it in that window would give the task to a second builder; `repairs::runner_owned` passes the runner's own
// repairs over for the same reason. Where no runner lives (or the knob is `session`) the session is offered all of the work.
#[must_use]
pub fn runners<'a>(
    read: &karo_lane::lane_wake::Reading,
    run: Option<&State>,
    work: Vec<&'a Ranked>,
) -> (Vec<&'a Ranked>, Vec<String>) {
    let common = read.common();
    // a runner its supervisor restarts takes its picks within the grace
    let serves =
        karo_lane::tiers::run_dispatches(common) && karo_lane::lane_wake::dispatcher_lives(common);
    let list = run.map(|s| s.run.clone());
    let run = list.or_else(|| karo_lane::pool_hold::run::dispatching(common));
    let Some(run) = run.filter(|_| serves) else {
        return (work, Vec::new());
    };
    let clone = karo_text::layout::Layout::from_common(common).coordinator();
    let lights = Lights::new(&clone, common);
    // its own kept lines: a `run-refused` move holds no token of the reading's `LANE_READ`
    let lane = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
    let refused = karo_lane::lane_log::kept::lines_kept(&lane, common, &["\"run-refused\""]);
    let given_back = |name: &str| {
        !run.stands_in()
            && refused.iter().any(|l| {
                l["event"] == "move"
                    && l["move"] == RUNNER_REFUSED
                    && l["run"] == run.utc.as_str()
                    && l["task"] == name
            })
    };
    // the run's lane repairs are the runner's too, said and given back by their own name
    let (taken, kept): (Vec<&Ranked>, Vec<&Ranked>) = work.into_iter().partition(|w| {
        let name = runner_name(&w.work);
        let repair = matches!(w.work.source, Source::Repair(_));
        let ours = repair || run.takes(&name);
        ours && w.work.command.starts_with("make builder-brief ")
            && !given_back(&name)
            && (repair || !left_research(&run, &lights, &w.work.key, &w.work.tasks))
    });
    (
        kept,
        taken.into_iter().map(|w| runner_name(&w.work)).collect(),
    )
}

// GUARD_EDIT_OK: feature 511 T23 - adding an operation, a light task left by the runner with no run list standing
// Whether the runner's walk leaves `tasks` of feature `key` under `run`: research, every one of them, under the stand-in alone. Its session
// is started in a pages tree, by the lane's own research places (`lane_dispatch`'s `research/start.rs`). A list that names one asks for it.
#[must_use]
pub fn left_research(run: &Run, lights: &Lights, key: &str, tasks: &[String]) -> bool {
    run.stands_in() && lights.research(key, tasks)
}

// The lines that say the picks `taken` by the runner ([`runners`]): the first few by name, the rest counted.
#[must_use]
pub fn taken_said(taken: &[String]) -> Vec<String> {
    let named = taken.iter().take(TAKEN_SAID);
    let mut out: Vec<String> = named
        .map(|n| format!("passed over: {n} - {RUNNER_TAKES}"))
        .collect();
    if let Some(more) = taken.len().checked_sub(TAKEN_SAID).filter(|n| *n > 0) {
        out.push(format!("passed over: {more} more - {RUNNER_TAKES}"));
    }
    out
}

// The name the lane's runner briefs the work `w` by, and gives it back by ([`RUNNER_REFUSED`]): a listed task's `477 T416`, a
// lane repair's `477 T455 (repair r492)` - so a repair's refusal gives back the repair alone, never its task.
#[must_use]
pub fn runner_name(w: &Work) -> String {
    match &w.source {
        Source::Repair(id) => format!("{} (repair {id})", w.name()),
        _ => w.name(),
    }
}

// [`runners`] over the ranking `r`, under the git common directory `common`: each piece passed over said as a line (`passed over:
// <name> - ` [`RUNNER_TAKES`]).
#[must_use]
pub fn runners_said<'a>(common: &Path, r: &'a super::Ranking) -> (Vec<&'a Ranked>, Vec<String>) {
    let read = crate::builder_queue::memo::reading(common);
    let (kept, taken) = runners(&read, r.run.as_ref(), r.work.iter().collect());
    (kept, taken_said(&taken))
}

// The priority set with no run standing over the clone `clone` (`make prioritize`,
// [`karo_lane::pool_hold::run::standing_priority`]).
#[must_use]
pub fn priority_of(clone: &Path) -> Vec<String> {
    karo_lane::pool_hold::run::standing_priority(&super::super::common_of(clone))
}

// The rank of the names put first, and of the work that goes before them.
// PROCESS: BUILDER_SCHEDULING_POLICY.status_line_bug_next
const NAMES: usize = 3;
fn ahead_of_names(w: &super::Work) -> Option<usize> {
    let of = [w.blocking, w.status_line];
    of.iter().position(|is| *is).map(|n| n + 1)
}

// THE PRIORITY WITH NO RUN STANDING: what the GM asks to be done first is ranked first by the tooling, so no session has to
// remember it. Each of `ranked` holding a name of `first` ranks after the owed repairs the blocking work, which stops everything, and the bugs of the status line,
// and before all other work, in `first`'s order; every other piece keeps the policy's order behind them. Of the blocking work, and of
// those bugs, a name of `first` goes first. Nothing is passed over: the pool still hands out by policy once
// the priority is worked.
// PROCESS: BUILDER_SCHEDULING_POLICY.rank_order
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
        let ahead = ahead_of_names(&r.work);
        let Some(n) = at else {
            if let Some(slot) = ahead {
                r.key.0 = slot;
                r.key.2 += 2 * first.len();
            } else {
                r.key.0 += NAMES;
            }
            continue;
        };
        r.key.0 = ahead.unwrap_or(NAMES);
        r.key.1 = std::cmp::Reverse(None);
        let closes = super::half::closes(&r.work);
        r.key.2 = n + if closes { 0 } else { first.len() };
        r.why = format!(
            "place {} of the priority, make prioritize - first after an owed repair, [blocking] work and the status line's bugs{}",
            n + 1,
            if closes { super::half::AHEAD } else { "" }
        );
        r.short.clone_from(&r.why);
    }
    ranked.sort_by(|a, b| a.key.cmp(&b.key));
}

// THE RUN LIST'S ORDER: each of `ranked` given its rank under the run - an owed repair first as the policy ranks it (0), then the
// list's order, work off the list last - and sorted by it. Where the list has prioritized names, what the GM called out among them, its
// blocking work and then its bugs of the status line go before them all, as they do with no list ([`prioritized`]); a list with none keeps its order whole.
// PROCESS: BUILDER_SCHEDULING_POLICY.rank_order
pub fn order(ranked: &mut [Ranked], run: &Run) {
    for r in ranked.iter_mut() {
        if matches!(r.work.source, Source::Repair(_)) {
            continue;
        }
        let at = place(run, &r.work);
        let closes = super::half::closes(&r.work);
        let begun = if closes { 0 } else { run.tasks.len() };
        let ahead = ahead_of_names(&r.work).filter(|_| !run.priority.is_empty());
        r.key.0 = at.map_or(usize::MAX, |n| ahead.unwrap_or(n + NAMES + begun));
        r.key.1 = std::cmp::Reverse(None);
        r.key.2 = at.filter(|_| ahead.is_some()).unwrap_or(0);
        if let Some(n) = at {
            let ahead = if closes { super::half::AHEAD } else { "" };
            r.why = format!("place {} of the run list, make pool-run{ahead}", n + 1);
            r.short.clone_from(&r.why);
        }
    }
    ranked.sort_by(|a, b| a.key.cmp(&b.key));
}
