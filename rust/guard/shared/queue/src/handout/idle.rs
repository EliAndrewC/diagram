// A HELD TREE WHOSE BUILDER ENDED COUNTS NOTHING. A task can go on holding its tree with no builder in it, its work kept there while it
// waits on another task. Were such a tree counted, the builder count would be full with fewer builders at work, and the next task on the
// run list refused a tree. So it is HELD IDLE: the handout's count and cap, `make builder-next`'s "in flight" and the status line pass it
// over, and the tree, its work and its build cache stay as they are. A tree is held idle where all of these hold:
// - its builder's end is recorded since the hold began. For a run-list builder that is the lane's runner's move ([`ENDED`], at or after
//   the hold's `since`, its dispatch ([`DISPATCHED`]) naming the hold's holder and the tree); for any other, the session's own or a
//   headless one briefed by hand or for a repair, the end recorded at its stop ([`hand`]);
// - no brief of the tree was made since: the `brief` line of the pool's log, which every `make builder-brief` writes, the runner's resume
//   and a hand brief alike. So the task's next brief makes its tree count again;
// - no builder is alive in it, by the runner's launch record (`l7r_lane_facts::launched::working`) or by a live `claude` in the tree.
//
// A RESTART UNDER REVIEW KEEPS ITS PLACE: an end whose restart the runner is having reviewed is no idle hold ([`restarting`]), until the
// review's verdict is STOP or SPLIT. Given away meanwhile, the place would be filled, and the resume on CONTINUE would make a builder
// past the count. A CONTINUE or an override keeps it too, briefed or not yet, and so do a verdict of NONE and a brief again that did not
// start: after either the runner resumes nothing by itself and wakes the session, whose `make restart-override` alone briefs the task
// again in the tree (the lane's `dispatch/run/restart.rs`).

use std::path::Path;

use serde_json::Value;

use l7r_text::builder_pool::Tree;

use crate::builder_queue::memo;

pub mod hand;

pub mod at_work;
pub mod own_work;
pub mod stopped;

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

// The time (as written) of the end that makes the hold `t` held idle by the lane's log `lane` and the pool's log `pool`: its
// run-list builder's last `run-ended` at or after its `since`, with no `brief` line of its tree at or after that end; none where
// the tree is free, its `since` does not parse, no such end is logged, or a brief followed it.
#[must_use]
pub fn ended(lane: &[Value], pool: &[Value], t: &Tree) -> Option<String> {
    let since = l7r_os::iso::parse(&t.since).filter(|_| !t.free())?;
    let (holder, tree) = (t.holder(), t.tree.display().to_string());
    let at = |l: &Value| l["utc"].as_str().and_then(l7r_os::iso::parse);
    let is = |l: &Value, m: &str| l["event"] == "move" && l["move"] == m;
    // a repair's dispatch names `<holder> (repair <id>)`
    let named = |d: &Value| {
        d["task"].as_str().is_some_and(|x| {
            x == holder
                || x.strip_prefix(holder.as_str())
                    .is_some_and(|r| r.starts_with(" (repair "))
        })
    };
    let end = lane
        .iter()
        .filter(|d| is(d, DISPATCHED) && named(d) && d[TREE] == tree.as_str())
        .filter_map(|d| {
            lane.iter()
                .find(|e| is(e, ENDED) && e["agent_log"] == d["agent_log"])
        })
        .filter_map(|e| Some((at(e)?, e["utc"].as_str()?.to_owned(), &e["agent_log"])))
        .filter(|(when, ..)| *when >= since)
        .max_by(|a, b| a.0.total_cmp(&b.0))?;
    if restarting(lane, end.2) {
        return None;
    }
    let briefed = pool.iter().any(|l| {
        l["event"] == "brief" && l["tree"] == tree.as_str() && at(l).is_some_and(|b| b >= end.0)
    });
    (!briefed).then_some(end.1)
}

// Whether the builder last briefed into the hold `t` is the run list's, by the lane's log `lane` and the pool's `pool`. Its stop records
// an end as any headless builder's does, but that end is the runner's to read ([`ended`]), or a restart under review would lose its place.
fn by_run_list(lane: &[Value], pool: &[Value], t: &Tree) -> bool {
    let tree = t.tree.display().to_string();
    let briefed = |l: &&Value| l["event"] == "brief" && l["tree"] == tree.as_str();
    let last = pool.iter().rev().find(briefed);
    let theirs = last.is_some_and(|l| l["hand"] == true || l["runner"] == true);
    let sent = |l: &Value| l["move"] == DISPATCHED && l[TREE] == tree.as_str();
    let since = |l: &Value| l["utc"].as_str() >= Some(t.since.as_str());
    !theirs && lane.iter().any(|l| sent(l) && since(l))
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
    let record = l7r_lane_facts::launched::path(common);
    let dirs = at_work::dirs(proc);
    let inside = |t: &Tree| dirs.iter().any(|d| d.starts_with(&t.tree));
    trees
        .iter()
        .filter(|t| !t.reserved())
        .filter_map(|t| {
            let own = || hand::ended(pool, t).filter(|_| !by_run_list(lane, pool, t));
            Some((t, ended(lane, pool, t).or_else(own)?))
        })
        .filter(|(t, _)| l7r_lane_facts::launched::working(&record, proc, &t.tree).is_none())
        .filter(|(t, _)| !inside(t))
        .collect()
}

// [`held_idle`] over the logs read afresh under `common`, only the lines it reads parsed (`lane_log::kept`): the lane's
// (`l7r-lane/lane.jsonl`) run-list and restart moves and the pool's (`builder-pool.log`) briefs and builders' ends. The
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
    let lane = l7r_lane::lane_log::kept::lines_kept(
        &l7r_text::names::lane_dir(common).join(l7r_text::names::LANE_LOG),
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
    let pool = l7r_lane::lane_log::kept::lines_kept(
        &common.join(l7r_text::names::POOL_LOG),
        common,
        &["\"brief\"", "\"builder-ended\""],
    );
    held_idle(common, proc, (&lane, &pool), trees)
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
