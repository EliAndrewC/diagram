// A HELD TREE WHOSE BUILDER ENDED COUNTS NOTHING. A task can go on holding its tree with no builder in it, its work kept there while it
// waits on another task. Were such a tree counted, the builder count would be full with fewer builders at work, and the next task on the
// run list refused a tree. So it is HELD IDLE: the handout's count and cap, `make builder-next`'s "in flight" and the status line pass it
// over, and the tree, its work and its build cache stay as they are. A tree is held idle where all of these hold:
// - its builder's end is recorded since the hold began. For a run-list builder that is the lane's runner's move ([`ENDED`], at or after
//   the hold's `since`, its dispatch ([`DISPATCHED`]) naming the hold's holder and the tree); for any other, the session's own or a
//   headless one briefed by hand or for a repair, the end recorded at its stop ([`hand`]);
// - no brief of the tree was made since: the `brief` line of the pool's log, which every `make builder-brief` writes, the runner's resume
//   and a hand brief alike. So the task's next brief makes its tree count again;
// - no builder is alive in it, by the runner's launch record (`karo_lane_facts::launched::working`) or by a live `claude` in the tree.
//
// A RESTART UNDER REVIEW KEEPS ITS PLACE: an end whose restart the runner is having reviewed is no idle hold ([`restarting`]), until the
// review's verdict is STOP or SPLIT. Given away meanwhile, the place would be filled, and the resume on CONTINUE would make a builder
// past the count. A CONTINUE or an override keeps it too, briefed or not yet, and so do a verdict of NONE and a brief again that did not
// start: after either the runner resumes nothing by itself and wakes the session, whose `make restart-override` alone briefs the task
// again in the tree (the lane's `dispatch/run/restart.rs`).

use std::collections::HashMap;
use std::path::Path;

use serde_json::Value;

use karo_text::builder_pool::Tree;

use crate::builder_queue::memo;

pub mod answered;
pub mod hand;

pub mod at_work;
pub mod left;
pub mod outside;
pub mod own_work;
pub mod stopped;
pub mod turned_back;

// The move the lane's runner logs for each run-list builder it started (the lane's `dispatch::run::DISPATCHED`).
pub const DISPATCHED: &str = "run-dispatch";
// The move the lane's runner logs once a run-list builder ended, keyed by its output file (the lane's `dispatch::run::ENDED`).
pub const ENDED: &str = "run-ended";
// The field of a run-list dispatch naming the tree its builder works in (the lane's `dispatch::builder::FIELD`).
pub const TREE: &str = "builder";
// Where the live builders of the held trees are looked for. A test build looks where no process is, since the host's table is long and
// not the test's: a test of what a live builder changes hands a table of its own to [`held_idle`] or [`held_idle_in`].
#[cfg(not(test))]
pub const PROC: &str = "/proc";
#[cfg(test)]
pub const PROC: &str = "/proc/no-processes";
// The restart's moves, each naming the ended builder's output as its `of` (the lane's `dispatch::run::restart`, which writes them by
// these names): its review asked, the verdict, the session's override and the brief again it came to.
pub const REVIEW: &str = "restart-review";
pub const VERDICT: &str = "restart-verdict";
pub const OVERRIDE: &str = "restart-override";
pub const BRIEFED: &str = "restart-brief";
// The verdicts a reviewer gives (the lane's `restart::CONTINUE`, `SPLIT`, `STOP`): the last two give the place away.
pub const CONTINUE: &str = "CONTINUE";
pub const SPLIT: &str = "SPLIT";
pub const STOP: &str = "STOP";

// Whether the end of the builder whose output is `log` holds its place by the lane's log `lane` (the module's doc): a restart move
// of it stands, and its last is no STOP or SPLIT verdict (a brief again that started is counted by its `brief` line as well).
// PROCESS: MEASURED_MAX_BUILDERS.idle_hold_uncounted
#[must_use]
pub fn restarting(lane: &[Value], log: &Value) -> bool {
    let is = |l: &Value, m: &str| l["event"] == "move" && l["move"] == m;
    let last = lane
        .iter()
        .filter(|l| {
            l["of"] == *log
                && [REVIEW, VERDICT, OVERRIDE, BRIEFED]
                    .iter()
                    .any(|m| is(l, m))
        })
        .next_back();
    last.is_some_and(|l| !(is(l, VERDICT) && [STOP, SPLIT].iter().any(|v| l["verdict"] == *v)))
}

// The lines of the lane's and the pool's logs that a hold is asked of, found by its tree in one pass over each log: a pass for each held tree
// was a twelfth of `make builder-next`'s work (S1810).
struct Lines<'a> {
    lane: &'a [Value],
    // The run list's dispatches by their tree, and the first end of each by its builder's output.
    sent: HashMap<&'a str, Vec<&'a Value>>,
    ends: HashMap<Option<&'a str>, &'a Value>,
    // The pool's lines by their tree.
    pool: HashMap<&'a str, Vec<&'a Value>>,
}

impl<'a> Lines<'a> {
    fn of(lane: &'a [Value], pool: &'a [Value]) -> Self {
        let mut sent: HashMap<_, Vec<_>> = HashMap::new();
        let mut ends = HashMap::new();
        for l in lane.iter().filter(|l| l["event"] == "move") {
            match l["move"].as_str() {
                Some(DISPATCHED) => {
                    let tree = l[TREE].as_str().unwrap_or_default();
                    sent.entry(tree).or_default().push(l);
                }
                Some(ENDED) => {
                    ends.entry(l["agent_log"].as_str()).or_insert(l);
                }
                _ => {}
            }
        }
        let mut by: HashMap<_, Vec<_>> = HashMap::new();
        for l in pool {
            let tree = l["tree"].as_str().unwrap_or_default();
            by.entry(tree).or_default().push(l);
        }
        Self {
            lane,
            sent,
            ends,
            pool: by,
        }
    }

    // The dispatches into `tree` and the pool's lines on it, each in its log's order.
    fn on(&self, tree: &str) -> (&[&'a Value], &[&'a Value]) {
        let sent = self.sent.get(tree).map_or(&[][..], Vec::as_slice);
        (sent, self.pool.get(tree).map_or(&[][..], Vec::as_slice))
    }
}

// Whether the dispatch `d` is of the hold of `holder`: a repair's names `<holder> (repair <id>)`.
fn names(d: &Value, holder: &str) -> bool {
    d["task"].as_str().is_some_and(|x| {
        x.strip_prefix(holder)
            .is_some_and(|r| r.is_empty() || r.starts_with(" (repair "))
    })
}

// The time (as written) of the end that makes the hold `t` held idle by the logs' lines `lines`: its
// run-list builder's last `run-ended` at or after its `since`, with no `brief` line of its tree at or after that end; none where
// the tree is free, its `since` does not parse, no such end is logged, or a brief followed it.
fn ended(lines: &Lines, t: &Tree) -> Option<String> {
    let (at, log) = last_end(lines, t)?;
    (!restarting(lines.lane, log)).then_some(at)
}

// [`ended`]'s end and its builder's output, whether or not its restart is under review.
fn last_end<'a>(lines: &Lines<'a>, t: &Tree) -> Option<(String, &'a Value)> {
    let since = karo_os::iso::parse(&t.since).filter(|_| !t.free())?;
    let (holder, tree) = (t.holder(), t.tree.display().to_string());
    let at = |l: &Value| l["utc"].as_str().and_then(karo_os::iso::parse);
    let (sent, pool) = lines.on(&tree);
    let end = sent
        .iter()
        .filter(|d| names(d, &holder))
        .filter_map(|d| lines.ends.get(&d["agent_log"].as_str()))
        .filter_map(|e| Some((at(e)?, e["utc"].as_str()?.to_owned(), &e["agent_log"])))
        .filter(|(when, ..)| *when >= since)
        .max_by(|a, b| a.0.total_cmp(&b.0))?;
    let briefed = pool
        .iter()
        .any(|l| l["event"] == "brief" && at(l).is_some_and(|b| b >= end.0));
    (!briefed).then_some((end.1, end.2))
}

// Whether the builder last briefed into the hold `t` is the run list's, by the logs' lines `lines`. Its stop records an end as any headless
// builder's does, but that end is the runner's to read ([`ended`]): until it has, the runner may brief the task again there, so the place is
// not free. A dispatch is known by its task and tree, never by its time: its line carries its sweep's start, from before the tree was taken.
// PROCESS: MEASURED_MAX_BUILDERS.idle_hold_uncounted
fn by_run_list(lines: &Lines, t: &Tree) -> bool {
    let (sent, pool) = lines.on(&t.tree.display().to_string());
    let last = pool.iter().rev().find(|l| l["event"] == "brief");
    let theirs = last.is_some_and(|l| l["hand"] == true || l["runner"] == true);
    !theirs && sent.iter().any(|d| names(d, &t.holder()))
}

// The held-idle trees of `trees` (the module's doc) by the logs under the git common directory `common`, each with its end's time.
// `proc` (`/proc`) is read for a builder the runner's launch record names alive, and for a live `claude` in the tree: a headless
// builder's background check can wake it after a stop. `lane` and `pool` are those logs' lines.
// PROCESS: MEASURED_MAX_BUILDERS.idle_hold_uncounted
#[must_use]
pub fn held_idle<'a>(
    common: &Path,
    proc: &Path,
    (lane, pool): (&[Value], &[Value]),
    trees: &'a [Tree],
) -> Vec<(&'a Tree, String)> {
    let record = karo_lane_facts::launched::path(common);
    let dirs = at_work::dirs(proc);
    let lines = Lines::of(lane, pool);
    let inside = |t: &Tree| dirs.iter().any(|d| d.starts_with(&t.tree));
    trees
        .iter()
        .filter(|t| !t.reserved())
        .filter_map(|t| {
            let on = lines.on(&t.tree.display().to_string()).1;
            let own = || hand::ended(on, t).filter(|_| !by_run_list(&lines, t));
            Some((t, ended(&lines, t).or_else(own)?))
        })
        .filter(|(t, _)| karo_lane_facts::launched::working(&record, proc, &t.tree).is_none())
        .filter(|(t, _)| !inside(t))
        .collect()
}

// [`held_idle`] over the logs read afresh under `common`, only the lines it reads parsed (`lane_log::kept`): the lane's
// (`karo-lane/lane.jsonl`) run-list and restart moves and the pool's (`builder-pool.log`) briefs and builders' ends. The
// `lane_wake::Reading` a caller may hold keeps neither.
#[must_use]
pub fn held_idle_in<'a>(common: &Path, proc: &Path, trees: &'a [Tree]) -> Vec<(&'a Tree, String)> {
    let held: Vec<Tree> = trees
        .iter()
        .filter(|t| !t.free() && !t.reserved())
        .cloned()
        .collect();
    if held.is_empty() {
        return Vec::new();
    }
    // kept by the holds asked of, whole: a command's askers each give the pool's trees, some with the free ones and some without, and a
    // tree taken or released between two of them is another question
    let asked = format!("{}\n{}\n{held:?}", common.display(), proc.display());
    let ends = memo::kept("held idle", Path::new(&asked), || {
        let idle = read_idle(common, proc, &held).into_iter();
        idle.map(|(t, at)| (t.tree.clone(), at)).collect::<Vec<_>>()
    });
    trees
        .iter()
        .filter_map(|t| Some((t, ends.iter().find(|(e, _)| *e == t.tree)?.1.clone())))
        .collect()
}

// [`held_idle`] of the held trees `trees`, over the logs' lines read here.
fn read_idle<'a>(common: &Path, proc: &Path, trees: &'a [Tree]) -> Vec<(&'a Tree, String)> {
    let (lane, pool) = logs(common);
    held_idle(common, proc, (&lane, &pool), trees)
}

// The lines of the lane's and the pool's logs under `common` that a hold is asked of.
fn logs(common: &Path) -> (Vec<Value>, Vec<Value>) {
    let lane = karo_lane::lane_log::kept::lines_kept(
        &karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG),
        common,
        &[
            "\"run-dispatch\"",
            "\"run-ended\"",
            "\"restart-review\"",
            "\"restart-verdict\"",
            "\"restart-override\"",
            "\"restart-brief\"",
        ],
    );
    let pool = karo_lane::lane_log::kept::lines_kept(
        &common.join(karo_text::names::POOL_LOG),
        common,
        &["\"brief\"", "\"builder-ended\""],
    );
    (lane, pool)
}

// How a reader names the held-idle trees `idle`: `b2 (477 T656, its builder ended 2026-12-17T12:25:04Z)`, comma-separated.
#[must_use]
pub fn said(idle: &[(&Tree, String)]) -> String {
    idle.iter()
        .map(|(t, at)| {
            let name = t.tree.file_name().unwrap_or_default().to_string_lossy();
            format!("{name} ({}, its builder ended {at})", t.holder())
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests;
