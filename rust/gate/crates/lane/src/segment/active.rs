// The builders at work now, for the line's head. Of the pool's trees that a task holds (the lane's, the correctness tier's, the
// coordinator's and the tools' trees are no builders' trees), it counts those that a live builder works in
// (`karo_queue::handout::idle::at_work`): a `claude` process in the tree or, for a builder inside a session's own process, a
// recent line of the event log that carries the tree, with no end of that builder recorded since. A recent line that only names
// the tree, or some other process in it, does not count: a tree whose builder has stopped would then read as busy and hide that
// it stands empty.
//
// A held tree with no builder in which its own hand-in or filing still runs ([`own_work`]) is named by that work
// ([`Active::handing_in`], [`Active::filing`]). The other held trees with no builder are named as waiting ([`Active::waiting`])
// where each task of theirs is held by `make pool-hold` or held off until what their builder's report names
// (`orphan::on_hold`), since such a tree stands idle on purpose, and as empty ([`Active::empty`]) otherwise, its task and the cause
// beside it ([`Active::empty_why`]). A tree whose builder ended with a question for the session (`orphan::asked`) is never empty, since the
// session holds it: once the question has stood unanswered for [`ASKING_S`] it is named as waiting for an answer
// ([`Active::asking`]), and until then the line leaves it out ([`Active::asked`]). Once the session has answered in a handoff
// (`karo_queue::handout::idle::answered`) nothing is owed any more: it waits to be taken up again. Left out of both is a tree whose brief is under way, and, unless its builder's end is
// recorded, one that was taken or briefed within `stopped::GRACE_S`: its builder is being started.
//
// The builders that the lane's runners started for a repair are outside the builder count (`repairs::runner_held_for`), so they
// are counted apart, by kind ([`mark`]). Counted with the rest, they would make the line show more builders than the system
// allows. A repair that the runner gave back to the session counts as any task does. Not counted at all is one that a stage's
// phrase already names as running, and one whose brief is still under way, since no builder is in its tree yet.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use karo_lane::lane_wake::{briefing, Reading};
use karo_queue::builder_queue::policy::early;
use karo_queue::builder_queue::repairs::{self, Repair};
use karo_queue::handout::idle::answered::answered;
use karo_queue::handout::idle::own_work::{self, Work};
use karo_queue::handout::idle::{at_work, held_idle_in, stopped};
use karo_text::builder_pool::Tree;
use serde_json::Value;

use super::why;
use crate::watchdog::orphan;

// The feature a pool tree held by a repair carries (`make builder-done T=r<n> F=main`).
const MAIN: &str = "main";

// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.outside_count_apart
// The marks of the builders outside the count, in the order of [`Active::outside`]: a lane repair's (which takes in every repair
// that is of neither other kind), a batch's fix-up's, and that of a repair of a change the correctness tier ejected.
const MARKS: [&str; 3] = ["LR", "FU", "CR"];

// The mark of repair `r`'s builder.
fn mark(r: &Repair) -> &'static str {
    if r.kind == repairs::FIXUP {
        "FU"
    } else if r.key != MAIN && r.batch.starts_with("check-") {
        "CR"
    } else {
        "LR"
    }
}

// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.at_work_over_allowed
// The builders at work, each in one count.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Active {
    pub(super) counted: usize,
    // The light builders, which compile nothing and have a count of their own.
    pub(super) light: usize,
    // Those outside the count, by [`MARKS`].
    pub(super) outside: [usize; 3],
    // The names of the held trees with no builder in them whose hand-in runs, then of those whose filing does.
    pub(super) handing_in: Vec<String>,
    pub(super) filing: Vec<String>,
    // The names of those with neither a builder nor such work in them that wait, on a hold, on what their builder's report names or, their
    // question answered, on a builder; then of the rest.
    pub(super) waiting: Vec<String>,
    pub(super) empty: Vec<String>,
    // The task of each of [`Active::empty`], and why nobody works on it ([`why`]).
    pub(super) empty_why: Vec<String>,
    // The names of those whose builder's question to the session has stood for [`ASKING_S`], and of those whose question is younger.
    pub(super) asking: Vec<String>,
    pub(super) asked: Vec<String>,
}

// How long a builder's question to the session stands before the line names its tree, in seconds: the knob [`ASKING_KNOB`], or a GUESS of
// 15 minutes, within which the session's next turn mostly answers it.
// PROCESS: GUESS
// PROCESS: STATUS_SEGMENT_KEPT.asking_not_empty
const ASKING_S: f64 = 15.0 * 60.0;
const ASKING_KNOB: &str = "STATUS_ASKING_S";

// [`ASKING_S`], or the seconds the knob's value `set` gives where it is a number.
pub(super) fn asking_s(set: Option<String>) -> f64 {
    set.and_then(|v| v.trim().parse().ok()).unwrap_or(ASKING_S)
}

// The builders' trees held under `logs`' git common directory whose builder is active at `now`, the processes read under `proc`
// (`/proc`); a runner's builder of a repair the line's phrases name (`named`) is in neither count.
pub(super) fn count(
    logs: &Reading,
    proc: &Path,
    now: SystemTime,
    named: &BTreeSet<String>,
) -> Active {
    let common = logs.common();
    let mut held: Vec<Tree> = karo_text::builder_pool::read(common)
        .into_iter()
        .filter(|t| !t.free())
        .collect();
    let mut out = Active::default();
    if held.is_empty() {
        return out;
    }
    let ends: Vec<(PathBuf, Option<f64>)> = held_idle_in(common, proc, &held)
        .into_iter()
        .map(|(t, at)| (t.tree.clone(), karo_os::iso::parse(&at)))
        .collect();
    let ended: Vec<PathBuf> = ends.iter().map(|(t, _)| t.clone()).collect();
    let working: Vec<Tree> = at_work::at_work(common, (&at_work::dirs(proc), now), &held, &ended)
        .into_iter()
        .cloned()
        .collect();
    let readied = briefing::under_way(common);
    held.retain(|t| !working.contains(t));
    let runs = own_work::runs(proc);
    held.retain(|t| {
        match own_work::of(t, &runs) {
            Some(Work::HandIn) => out.handing_in.push(name(t)),
            Some(Work::Filing) => out.filing.push(name(t)),
            None => return true,
        }
        false
    });
    let briefs = briefs(common);
    let on_hold = karo_lane::pool_hold::read_at_work(common);
    let idle =
        empty(&briefs, now, &ended, &held).filter(|t| !t.tasks.iter().any(|x| readied.contains(x)));
    let secs = now.duration_since(SystemTime::UNIX_EPOCH);
    let secs = secs.unwrap_or_default().as_secs_f64();
    let clone = karo_lane_facts::knobs::clone_of(common);
    let off = early::standing(common, &clone, secs);
    // PROCESS: STATUS_SEGMENT_KEPT.answered_waits
    let (waiting, empty): (Vec<&Tree>, Vec<&Tree>) =
        idle.partition(|t| orphan::on_hold(&on_hold, &off, &briefs, t));
    out.waiting = waiting.into_iter().map(name).collect();
    let bound = asking_s(karo_text::env::opt(ASKING_KNOB));
    // PROCESS: STATUS_SEGMENT_KEPT.asking_not_empty
    for t in empty {
        let end = ends.iter().find(|(e, _)| *e == t.tree);
        let end = end.and_then(|(_, at)| *at);
        match orphan::asked(common, &briefs, t) {
            // PROCESS: STATUS_SEGMENT_KEPT.answered_waits
            Some(_) if end.is_some_and(|e| answered(common, t, e).is_some()) => {
                out.waiting.push(name(t));
            }
            Some(at) if secs - at >= bound => out.asking.push(name(t)),
            Some(_) => out.asked.push(name(t)),
            None => {
                out.empty.push(name(t));
                out.empty_why.push(why::said(common, &briefs, t, end));
            }
        }
    }
    let outside = repairs::runner_held_for(logs, &working);
    // the repair of a light task holds a light tree, and is counted by its mark alone
    let light = |t: &&Tree| t.light() && !outside.iter().any(|(o, _)| o.tree == t.tree);
    out.light = working.iter().filter(light).count();
    out.counted = working.len() - out.light - outside.len();
    // PROCESS: STATUS_LINE_SAYS_EACH_ONCE.said_once
    for (i, m) in MARKS.iter().enumerate() {
        out.outside[i] = outside
            .iter()
            .filter(|(_, r)| mark(r) == *m && !named.contains(&r.id) && !readied.contains(&r.id))
            .count();
    }
    out
}

// The name of `t`'s directory, `b1`.
pub(super) fn name(t: &Tree) -> String {
    let name = t.tree.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

// The brief lines of the pool's log under `common`.
fn briefs(common: &Path) -> Vec<Value> {
    let log = common.join(karo_text::names::POOL_LOG);
    karo_lane::lane_log::kept::lines_kept(&log, common, &["\"brief\""])
}

// The trees of `idle`, held with no builder at work, that stand empty at `now` by the pool's log's `briefs`: one whose
// builder's end is recorded (`ended`), and any other once its hold and its last brief are past `stopped::GRACE_S`.
fn empty<'a>(
    briefs: &'a [Value],
    now: SystemTime,
    ended: &'a [PathBuf],
    idle: &'a [Tree],
) -> impl Iterator<Item = &'a Tree> {
    let secs = now.duration_since(SystemTime::UNIX_EPOCH);
    let since = secs.unwrap_or_default().as_secs_f64() - stopped::GRACE_S;
    let recent = move |utc: &str| karo_os::iso::parse(utc).is_some_and(|at| at > since);
    idle.iter().filter(move |t| {
        let tree = t.tree.display().to_string();
        let mut own = briefs.iter().rev().filter(|l| l["tree"] == tree.as_str());
        let started = own.next().and_then(|l| l["utc"].as_str());
        ended.contains(&t.tree) || !(recent(&t.since) || started.is_some_and(recent))
    })
}
