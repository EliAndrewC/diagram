// A HELD TREE WITH NO LIVE BUILDER AND A RECORDED WAIT COUNTS NOTHING (477 T698): a builders' tree a task still holds - its
// finished or unfinished work kept there - whose run-list builder the lane's runner logged ended ([`ENDED`], at or after the hold's
// `since`, its dispatch ([`DISPATCHED`]) naming the hold's holder and the tree), with no brief of that tree since that end (the
// pool's log's `brief` line, which every `make builder-brief` writes, the runner's resume and a hand brief alike) and no builder
// the runner's launch record names alive in it (`lane_wake::launched::working`), is HELD IDLE: the handout's count and cap, `make
// builder-next`'s "in flight" and the pool-idle Stop's count pass it over, and the tree, its work and its build cache stay as they
// are. Its task's next brief writes a `brief` line, and from then the tree counts again. WHY: on 2026-12-17 ~05:0xZ b5 held 477
// T633's work waiting on T695 and counted 5 of 5 while 4 built, so T695, first on the run list, was refused "5 builders' trees are
// held"; at 13:36Z b2 held T656's finished work waiting on T726 the same way, and the count was raised by hand to 5 for 4 at work
// (the GM: "Is the scheduler not assigning new tasks as they free up?!"). DECISION (477 T698): the recorded wait is the runner's
// `run-ended` of the hold's own builder; a session's hand-dispatched builder, which the runner never sees, has its end recorded at
// its stop instead ([`hand`], 501 T09).
// GUARD_EDIT_OK: feature 477 T698 - adding an operation: the held-idle trees the handout's count and the pool-idle Stop pass over
//
// A RESTART UNDER REVIEW KEEPS ITS PLACE (497 T21): an end whose restart the runner is reviewing (489 T98: its review asked, no
// verdict yet) is no recorded wait ([`restarting`]); the place stays its task's until the review's verdict is STOP or SPLIT. A
// CONTINUE or an override, briefed or not yet (a brief's `brief` line counts the tree besides), keeps it too, and so do a
// verdict of NONE and a brief again that did not start: after either the runner resumes nothing by itself and wakes the session,
// whose `make restart-override` alone briefs it again in the tree (`lane_dispatch`'s `restart.rs`: `read`, `owed_briefs`), so a
// place filled meanwhile would make a builder past the count. WHY: on 2026-12-19 at
// 22:08:07Z 497 T07's builder ended a fourth time and its review began, b7 held; at 22:08:38Z the runner briefed 495 T31 into the
// place b7's idle hold left, six builders alive and the status line at `7 / 6`, and T07's resume on CONTINUE made seven.
// DECISION (497 T21, unmeasured): the restart's own moves decide, the last of them standing.
// GUARD_EDIT_OK: feature 497 T21 - a tree whose restart is under review counts as held, so no task takes its place

use std::path::Path;

use serde_json::Value;

use l7r_base::builder_pool::Tree;

// GUARD_EDIT_OK: feature 501 T09 - adding an operation: a hand-dispatched builder's end, recorded at its stop
pub mod hand;
// GUARD_EDIT_OK: feature 501 T68 - adding operations: a builder at work in a tree, and the stopped tasks briefed again first
pub mod at_work;
pub mod stopped;

// The move the lane's runner logs for each run-list builder it started (the lane's `dispatch::run::DISPATCHED`).
pub const DISPATCHED: &str = "run-dispatch";
// The move the lane's runner logs once a run-list builder ended, keyed by its output file (the lane's `dispatch::run::ENDED`).
pub const ENDED: &str = "run-ended";
// The field of a run-list dispatch naming the tree its builder works in (the lane's `dispatch::builder::FIELD`).
pub const TREE: &str = "builder";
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
    let since = l7r_base::iso::parse(&t.since).filter(|_| !t.free())?;
    let (holder, tree) = (t.holder(), t.tree.display().to_string());
    let at = |l: &Value| l["utc"].as_str().and_then(l7r_base::iso::parse);
    let is = |l: &Value, m: &str| l["event"] == "move" && l["move"] == m;
    // a repair's dispatch names `<holder> (repair <id>)` (477 T582)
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
    // 497 T21: a restart under review keeps its place
    if restarting(lane, end.2) {
        return None;
    }
    let briefed = pool.iter().any(|l| {
        l["event"] == "brief" && l["tree"] == tree.as_str() && at(l).is_some_and(|b| b >= end.0)
    });
    (!briefed).then_some(end.1)
}

// Whether the builder last briefed into the hold `t` is the run list's, by the lane's log `lane` and the pool's `pool`: its own end, which its
// stop records as any headless builder's (501 T68), is then the runner's to read ([`ended`]), a restart under review keeping its place.
fn by_run_list(lane: &[Value], pool: &[Value], t: &Tree) -> bool {
    let tree = t.tree.display().to_string();
    let briefed = |l: &&Value| l["event"] == "brief" && l["tree"] == tree.as_str();
    let last = pool.iter().rev().find(briefed);
    let theirs = last.is_some_and(|l| l["hand"] == true || l["runner"] == true);
    let sent = |l: &Value| l["move"] == DISPATCHED && l[TREE] == tree.as_str();
    let since = |l: &Value| l["utc"].as_str() >= Some(t.since.as_str());
    !theirs && lane.iter().any(|l| sent(l) && since(l))
}

// The held-idle trees of `trees` (the module's doc) by the logs under the git common directory `common`, each with its end's time;
// `proc` (`/proc`) read for a builder the runner's launch record names alive, or a live `claude` in the tree (501 T68: a
// headless builder whose background check wakes it after a stop). `lane` and `pool` are those logs' lines.
#[must_use]
pub fn held_idle<'a>(
    common: &Path,
    proc: &Path,
    (lane, pool): (&[Value], &[Value]),
    trees: &'a [Tree],
) -> Vec<(&'a Tree, String)> {
    let record = l7r_lane::lane_wake::launched::path(common);
    let dirs = at_work::dirs(proc);
    let inside = |t: &Tree| dirs.iter().any(|d| d.starts_with(&t.tree));
    trees
        .iter()
        .filter(|t| !t.reserved())
        .filter_map(|t| {
            let own = || hand::ended(pool, t).filter(|_| !by_run_list(lane, pool, t));
            Some((t, ended(lane, pool, t).or_else(own)?))
        })
        .filter(|(t, _)| l7r_lane::lane_wake::launched::working(&record, proc, &t.tree).is_none())
        .filter(|(t, _)| !inside(t))
        .collect()
}

// [`held_idle`] over the logs read afresh under `common`, only the lines it reads parsed (`lane_log::lines_with`): the lane's
// (`l7r-lane/lane.jsonl`) run-list and restart moves and the pool's (`builder-pool.log`) briefs and hand-dispatched builders' ends - a Stop's `lane_wake::Reading` keeps neither.
#[must_use]
pub fn held_idle_in<'a>(common: &Path, proc: &Path, trees: &'a [Tree]) -> Vec<(&'a Tree, String)> {
    if trees.iter().all(Tree::free) {
        return Vec::new();
    }
    let lane = l7r_lane::lane_log::lines_with(
        &l7r_base::names::lane_dir(common).join(l7r_base::names::LANE_LOG),
        &[
            "\"run-dispatch\"",
            "\"run-ended\"",
            "\"restart-review\"",
            "\"restart-verdict\"",
            "\"restart-override\"",
            "\"restart-brief\"",
        ],
    );
    let pool = l7r_lane::lane_log::lines_with(
        &common.join(l7r_base::names::POOL_LOG),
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
