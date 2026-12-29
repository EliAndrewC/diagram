// A TASK WHOSE BUILDER STOPPED IS BRIEFED AGAIN FIRST: a held tree with no builder at work in it ([`super::at_work`]) whose task is
// unfinished goes to a fresh builder ahead of any new pick - by `make builder-next`, whose first lines name it, and by the lane's runner
// (the lane crate's `dispatch::run::stopped`). A builder stopped at its context cap has left its work and its handoff there, and the tree
// would stand empty until someone noticed; where the task is a batch's fix-up, the landing would wait with it.
//
// WHOSE: every brief but the runner's own run-list ones, which it briefs again itself (the lane crate's `dispatch::run::resume`): a hand
// or stand-in brief (`hand`) and the runner's of a repair or fix-up (`runner`), as the pool's log names them. A run-list brief too, once
// it is [`GRACE_S`] old, whose builder the lane's log holds no start of ([`launched`]): its runner was killed between the two, and
// `resume` knows a builder by its start alone, so the tree would be held empty for good. And a run-list brief whose builder was held off
// since, its hold now ended (`policy::early`): `resume` left it to that hold, and the ranking offers no task that holds a tree. NOT YET where the last
// brief is under [`GRACE_S`] old with no end recorded since: its builder is being started. But a brief of the runner's whose runner is
// gone ([`cut_off`]) starts none, so it waits for nothing: the next runner briefs it at once. NOT YET either while the tree's own
// hand-in or filing still runs ([`own_work`]), which a fresh builder would work over. NEVER where the builder's report says its
// hand-in was refused (that is the session's to answer, by the reading `resume` takes too, [`turned_back`]) or the task is held
// (`make pool-hold`).
//
// ONCE THE SESSION HAS ANSWERED ([`super::answered`]) such a task is briefed again too, a run-list one as well: the answer stands in a
// handoff that the next builder is sent to read. The answer must have stood for [`GRACE_S`], so that one still being written, or a hold about
// to be set beside it, is waited for; and it starts nothing while a hold stands, by `make pool-hold` or by the report's own wait
// (`policy::early`), so an answer that names what the task waits for is acted on once that has come.
//
// THE LIMIT is the restart review's: after [`RESUMES`] briefs again in one hold no more is offered, and it is said as the session's
// ([`Stopped::over`]), but one that only waited is no failed try; one the runner took meanwhile goes on to its reviewer, these briefs counted.

use std::path::Path;
use std::time::SystemTime;

use karo_lane::lane_wake::briefing;
use karo_text::builder_pool::Tree;
use serde_json::Value;

use super::{at_work, held_idle_in, own_work, turned_back};
use crate::builder_queue::policy::early;
use crate::builder_queue::repairs::{self, Repair};

// How many times a stopped task is briefed again in its held tree before its restart is judged, the lane's `dispatch::run::RESUMES`: a
// guess, resting on two tasks that each needed one fresh builder.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
pub const RESUMES: usize = 2;

// How old, in seconds, the last brief must be for a tree with no builder and no recorded end to read as stopped: a guess. The stand-in and
// the runner start their builders in seconds, and a session's dispatch follows its brief in a turn.
// PROCESS: GUESS
pub const GRACE_S: f64 = 300.0;

// A held tree whose builder stopped.
#[derive(Debug, Clone, PartialEq)]
pub struct Stopped {
    pub tree: Tree,
    // Its hold's last brief, the pool's log's line.
    pub brief: Value,
    // How many briefs the hold has had, that one among them.
    pub briefs: usize,
    // When its builder's end was recorded; none for one that died without a stop.
    pub ended: Option<String>,
    // Whether its builder stopped to wait, and what it waited for has come; the session's answer to a refused hand-in is such a thing.
    pub waited: bool,
    // For a repair that a later ejection joined since that brief: its open entry, whose tasks are no longer those the tree is held for.
    pub joined: Option<Repair>,
}

impl Stopped {
    // Whether it was briefed again [`RESUMES`] times already, its last builder's stop no wait.
    #[must_use]
    pub fn over(&self) -> bool {
        !self.waited && self.briefs > RESUMES
    }

    // Its name as the runner briefs it: `491 T36`, a repair's `491 T19 (repair r692)`.
    #[must_use]
    pub fn name(&self) -> String {
        if let Some(r) = &self.joined {
            return r.name();
        }
        let holder = self.tree.holder();
        match self.brief["repair"].as_str() {
            Some(r) => format!("{holder} (repair {r})"),
            None => holder,
        }
    }

    // [`Stopped::name`] short enough for a line: a fix-up names every task of its batch, so a repair is named by its id alone.
    #[must_use]
    pub fn short(&self) -> String {
        let repair = self.brief["repair"].as_str();
        repair.map_or_else(|| self.tree.holder(), |r| format!("repair {r}"))
    }

    // The command that briefs it again, as it was briefed: its `args`, kept on the brief's line, or its kind alone where the line has none.
    // A joined repair's is its entry's own, since `make builder-brief` refuses a repair under any tasks but its entry's.
    #[must_use]
    pub fn command(&self) -> String {
        if let Some(r) = &self.joined {
            return r.command();
        }
        let word = |k: &str| self.brief[k].as_str().unwrap_or_default();
        let (tasks, feature) = (self.tree.tasks.join(","), &self.tree.feature);
        let mut out = format!(
            "make builder-brief T={tasks} F={feature} KIND={}",
            word("kind")
        );
        for (var, k) in [(" REPAIR=", "repair"), (" ", "args")] {
            if !word(k).is_empty() {
                out.push_str(var);
                out.push_str(word(k));
            }
        }
        out
    }

    // How `make builder-next` names it: first of all, or past the limit as the session's.
    #[must_use]
    pub fn said(&self, verb: &str) -> String {
        let tree = self.tree.tree.file_name().unwrap_or_default();
        let ended = self.ended.as_ref().map_or_else(
            || "its builder died without a stop".to_owned(),
            |at| format!("its builder ended {at}"),
        );
        let what = format!(
            "{} holds {} with no builder in it ({ended})",
            self.short(),
            tree.to_string_lossy()
        );
        if self.over() {
            return format!("{verb}: {what}, briefed again {RESUMES} times already, so it is yours to judge: read its handoffs and reports; still moving, brief it by hand; too big, split it; else free its tree (make builder-tree-release)\n");
        }
        let again = if self.waited {
            "what it waited for has come".to_owned()
        } else {
            format!("resume {} of {RESUMES}", self.briefs)
        };
        format!(
            "{verb}: FIRST, ahead of any new pick - {what}: brief it again there ({again})\n  {}\n",
            self.command()
        )
    }
}

// The held trees under `common` whose builder stopped, oldest hold first (the module's doc), read at `now` with `proc` (`/proc`).
#[must_use]
pub fn stopped(common: &Path, proc: &Path, now: SystemTime) -> Vec<Stopped> {
    let mut out = standing(common, proc, now);
    super::outside::kept_in(common, &mut out);
    for s in out.iter_mut().filter(|s| !marked(&s.brief)) {
        let since = at(&s.brief).unwrap_or(f64::MAX);
        s.waited = early::waited(common, &s.tree.holder(), since);
    }
    let secs = now.duration_since(SystemTime::UNIX_EPOCH);
    let secs = secs.unwrap_or_default().as_secs_f64();
    out.retain_mut(|s| {
        // PROCESS: `POOL_TREES_KEPT_BUSY.answered_taken_up`
        if answered(common, secs, s) {
            // a refused hand-in was no failed try once what refused it is answered
            s.waited |= refused(common, s);
            return true;
        }
        (marked(&s.brief) || s.waited || !launched(common, s) || put_off(common, s))
            && !refused(common, s)
    });
    join(common, &mut out);
    out
}

// Gives each repair of `out` that a later ejection joined its open entry ([`Stopped::joined`]). The entries are read only where a
// repair is among them.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
fn join(common: &Path, out: &mut [Stopped]) {
    if !out.iter().any(|s| s.brief["repair"].is_string()) {
        return;
    }
    let open = repairs::open(common);
    for s in out {
        let entry = open.iter().find(|r| s.brief["repair"] == r.id.as_str());
        s.joined = entry.filter(|r| r.tasks != s.tree.tasks).cloned();
    }
}

// Whether the held tree `tree` has no builder in it and none being started, at `now` with `proc` (`/proc`): the one reading that both
// offers its task again ([`stopped`]) and lets the brief of it pass (`one_builder` of the task_brief crate's `repair_of.rs`), so that
// nothing offered here is refused there for a builder that is gone.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
#[must_use]
pub fn left(common: &Path, proc: &Path, now: SystemTime, tree: &Path) -> bool {
    empty(common, proc, now).iter().any(|s| s.tree.tree == tree)
}

// The held trees with no builder in them, oldest hold first, whoever is to brief them again: [`stopped`]'s, with those left to the
// runner's `resume` and those whose hand-in was refused. The wait names a repair among them that stands too long (the lane_watch
// crate's `wake::promotion`).
#[must_use]
pub fn standing(common: &Path, proc: &Path, now: SystemTime) -> Vec<Stopped> {
    let on_hold = karo_lane::pool_hold::read_at_work(common);
    let mut out = empty(common, proc, now);
    out.retain(|s| !kept_back(&on_hold, s));
    out
}

// The held trees with no builder in them, oldest hold first, a task on hold among them.
#[must_use]
pub fn empty(common: &Path, proc: &Path, now: SystemTime) -> Vec<Stopped> {
    let mut held = karo_text::builder_pool::read(common);
    held.retain(|t| !t.free() && !t.reserved());
    if held.is_empty() {
        return Vec::new();
    }
    let ends: Vec<_> = held_idle_in(common, proc, &held)
        .into_iter()
        .map(|(t, at)| (t.tree.clone(), at))
        .collect();
    let ended: Vec<_> = ends.iter().map(|(t, _)| t.clone()).collect();
    let working = at_work::at_work(common, (&at_work::dirs(proc), now), &held, &ended);
    let runs = own_work::runs(proc);
    let pool = karo_lane::lane_log::kept::pool_lines(common, &["\"brief\""]);
    let secs = now.duration_since(SystemTime::UNIX_EPOCH);
    let secs = secs.unwrap_or_default().as_secs_f64();
    let mut out: Vec<Stopped> = held
        .iter()
        .filter(|t| !working.contains(t) && own_work::of(t, &runs).is_none())
        .filter_map(|t| {
            let ended = ends.iter().find(|(e, _)| *e == t.tree);
            let cut = |s: &Stopped| cut_off(common, proc, s);
            of(t, &pool, ended.map(|(_, at)| at.clone()), (secs, &cut))
        })
        .collect();
    out.sort_by(|a, b| a.tree.since.cmp(&b.tree.since));
    out
}

// GUARD_EDIT_OK: feature 511 T23 - adding an operation, a run-list brief whose runner was killed before its builder's start
// Whether the pool's log marks the brief line `l` as a hand's, or the runner's of a repair or fix-up: a run-list brief has neither.
fn marked(l: &Value) -> bool {
    l["hand"] == true || l["runner"] == true
}

// Whether a run-list builder was started in `s`'s tree since its last brief and the lane's log holds its start. The time is the launch
// record's (`karo_lane_facts::launched`), which is taken as the builder starts: the log's line carries its sweep's, from before the
// brief.
fn launched(common: &Path, s: &Stopped) -> bool {
    let record = karo_lane_facts::launched::path(common);
    let mut starts = karo_lane::lane_log::lines_with(&record, &["\"agent_log\""]);
    starts.retain(|l| l["tree"] == s.brief["tree"] && at(l) >= at(&s.brief));
    let log = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
    let logged = karo_lane::lane_log::lines_with(&log, &["\"run-dispatch\""]);
    let known = |l: &Value| logged.iter().any(|d| d["agent_log"] == l["agent_log"]);
    starts.iter().any(known)
}

// Whether the runner that made `s`'s last brief died before its builder's start was logged (`proc` is `/proc`). A hand's brief is started
// by its session, which leaves no word of its end.
fn cut_off(common: &Path, proc: &Path, s: &Stopped) -> bool {
    if marked(&s.brief) {
        let repair = s.brief["repair"]
            .as_str()
            .filter(|_| s.brief["runner"] == true);
        return repair.is_some_and(|r| briefing::turn_cut_off(common, r));
    }
    briefing::cut_off(common, proc, &s.tree.feature, &s.tree.tasks) && !launched(common, s)
}

// The field of a run-list builder's recorded end that says its task was outside the designated work, and so not briefed again then.
pub const PUT_OFF: &str = "outside";

// Whether `s`'s builder ended while its task was outside the designated work, since its last brief: once the designation is over nothing
// else would brief it again.
fn put_off(common: &Path, s: &Stopped) -> bool {
    let log = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
    let ends = karo_lane::lane_log::lines_with(&log, &["\"outside\""]);
    ends.iter()
        .any(|l| l[PUT_OFF] == true && l["task"] == s.name().as_str() && at(l) >= at(&s.brief))
}

// Whether the session's answer to `s`'s builder has stood for [`GRACE_S`] at `now` (epoch seconds), and no wait of the task's own report
// stands (one `make pool-hold` keeps is out already, [`standing`]).
fn answered(common: &Path, now: f64, s: &Stopped) -> bool {
    let ended = s.ended.as_deref().and_then(karo_os::iso::parse);
    let said = ended.and_then(|e| super::answered::answered(common, &s.tree, e));
    if said.is_none_or(|a| now - a < GRACE_S) {
        return false;
    }
    let clone = karo_lane_facts::knobs::clone_of(common);
    let holder = s.tree.holder();
    !early::standing(common, &clone, now)
        .iter()
        .any(|e| e.name == holder)
}

// How many briefs of the hold `t` the pool's log under `common` has.
#[must_use]
pub fn briefed(common: &Path, t: &Tree) -> usize {
    let pool = karo_lane::lane_log::kept::pool_lines(common, &["\"brief\""]);
    briefs_of(t, &pool).len()
}

// The brief lines of the hold `t` among the pool's log's brief lines `pool`.
pub(super) fn briefs_of<'a>(t: &Tree, pool: &'a [Value]) -> Vec<&'a Value> {
    let since = karo_os::iso::parse(&t.since);
    let tree = t.tree.display().to_string();
    pool.iter()
        .filter(|l| l["event"] == "brief" && l["tree"] == tree.as_str())
        .filter(|l| since.is_some() && at(l) >= since)
        .collect()
}

// When the line `l` was written, epoch seconds.
fn at(l: &Value) -> Option<f64> {
    l["utc"].as_str().and_then(karo_os::iso::parse)
}

// The hold `t` as a stopped one by the pool's log's brief lines `pool`, at `now`; none where its last brief is under [`GRACE_S`] old, unless
// it is no run-list one and its builder ended, or `cut` says its runner died.
fn of(
    t: &Tree,
    pool: &[Value],
    ended: Option<String>,
    (now, cut): (f64, &dyn Fn(&Stopped) -> bool),
) -> Option<Stopped> {
    let briefs = briefs_of(t, pool);
    let last = *briefs.last()?;
    let old = at(last).is_some_and(|b| now - b >= GRACE_S);
    let over = old || (marked(last) && ended.is_some());
    let s = Stopped {
        tree: t.clone(),
        brief: last.clone(),
        briefs: briefs.len(),
        ended,
        waited: false,
        joined: None,
    };
    (over || cut(&s)).then_some(s)
}

// Whether the report `s`'s last builder wrote leaves its task to the session, its hand-in refused ([`turned_back`]).
fn refused(common: &Path, s: &Stopped) -> bool {
    let first = s.tree.tasks.first().map_or("", String::as_str);
    let repair = s.brief["repair"].as_str().unwrap_or_default();
    let name = report_name(&s.tree.feature, first, repair);
    let file = common.join("karo-reports").join(format!("{name}.md"));
    let briefed = at(&s.brief).unwrap_or(f64::MAX);
    let written = super::hand::moved(&file).filter(|m| *m >= briefed);
    let text = written.and_then(|_| std::fs::read_to_string(&file).ok());
    text.is_some_and(|t| turned_back::left_to_session(common, &t, briefed))
}

// Whether the session holds `s` (`make pool-hold`): its repair by its id, else one of its tasks.
fn kept_back(on_hold: &[karo_lane::pool_hold::Held], s: &Stopped) -> bool {
    let names: Vec<String> = match s.brief["repair"].as_str() {
        Some(r) => vec![r.to_owned()],
        None => {
            let named = |t: &String| format!("{} {t}", s.tree.feature);
            s.tree.tasks.iter().map(named).collect()
        }
    };
    names
        .iter()
        .any(|n| karo_lane::pool_hold::holding(on_hold, n).is_some())
}

// The report file's name (`.md` left off) of a brief of feature `key` whose first task is `first`, serving lane repair `repair`
// (empty for none): `<key>-<first>`, a repair's id after it where its task is not that id (`486-T12-r526`). Two repairs of one task would
// otherwise share a file, and the runner would read the first one's `handed in, nothing owed` as the second's.
#[must_use]
pub fn report_name(key: &str, first: &str, repair: &str) -> String {
    if repair.is_empty() || repair == first {
        format!("{key}-{first}")
    } else {
        format!("{key}-{first}-{repair}")
    }
}

#[cfg(test)]
mod tests;
