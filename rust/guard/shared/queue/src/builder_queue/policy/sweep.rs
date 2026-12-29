// ONE RANKING FOR A SWEEP OF STARTS. The lane's runner fills every free tree in one sweep, a pick for each. Each tree it takes changes the
// registry, which the kept ranking's print holds ([`super::kept`]), so without this each pick ranked every open task afresh, seconds each,
// while the other trees stood empty. While a [`Sweep`] stands on a thread, its first ranking is given again to each later pick, less what
// the trees taken since rule out ([`less`]). The walk still asks the handout of each pick as it is made (the count, the memory line).
//
// The runner's own brief ranks nothing (`builder_brief/departure.rs`), so a stale pick is bounded here alone: the ranking
// is made again where work was filed, landed, held, freed or put first, a repair of the lane came to be owed, or a task came to be held
// off as too early or is so no longer ([`super::early`]), since it ([`Asked`]), and past [`super::kept::HELD_SECS`] whatever moved, since
// a sweep waits on its briefs. What neither shows (a settings file edited, a place the lane's log frees) waits out that time.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::Path;
use std::time::Instant;

use karo_lane::lane_wake::Reading;

use super::{held, Ranking, Tree};
use crate::builder_queue::facts::git_ok;

thread_local! {
    // The sweep under way on this thread, if any, with the ranking it made and when.
    // PROCESS: NONE
    static SWEEP: RefCell<Option<Option<Made>>> = const { RefCell::new(None) };
}

// The ranking a sweep made: when, over what, and what it is.
#[derive(Clone)]
struct Made {
    at: Instant,
    asked: Asked,
    ranking: Ranking,
}

// The files of [`super::kept::COMMON`] that a start itself moves, so a sweep that watched them would rank for each tree: [`less`] reads
// the trees' registry, and a repair is asked of the lane's records as the offer asks it, not of their files.
const STARTS_MOVE: [&str; 6] = [
    "builder-pool.json",
    "builder-pool.log",
    "task-starts.jsonl",
    "karo-lane/lane.jsonl",
    "karo-lane/repairs.jsonl",
    "worktrees",
];

// What makes other work the first: the commits the tasks are read at, the files of the holds, the passes and the priorities, and the
// repairs of the lane a builder may take, which rank before all else and move no commit. And the tasks held off as too early: a builder's
// end, read beside the sweep, writes its hold in the lane's log, which is not watched ([`STARTS_MOVE`]), and a ranking made before it
// gave the task to the next tree (S1955).
// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
#[derive(Clone)]
struct Asked {
    head: Option<String>,
    lines: Option<String>,
    files: Vec<Option<super::kept::Stat>>,
    repairs: Vec<String>,
    early: Vec<String>,
}

impl Asked {
    fn read(clone: &Path, logs: &Reading) -> Self {
        let _tips = karo_os::ref_tips::Reading::begin(); // as `repairs::offer`'s
        let common = logs.common();
        let mut held = karo_text::builder_pool::read(common);
        held.retain(|t| !t.free());
        let ready = crate::builder_queue::repairs::offer_in(&held, logs).ready;
        let lines = [
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            crate::builder_queue::facts::STAGING,
            crate::builder_queue::staging_start::DEVELOP,
        ];
        Self {
            head: git_ok(clone, &["rev-parse", "HEAD"]),
            lines: git_ok(clone, &lines),
            files: super::kept::COMMON
                .iter()
                .filter(|f| !STARTS_MOVE.contains(f))
                .map(|f| super::kept::stat(&common.join(f)))
                .collect(),
            repairs: ready.into_iter().map(|r| r.id).collect(),
            early: super::early::standing(common, clone, karo_os::iso::now())
                .into_iter()
                .map(|e| e.name)
                .collect(),
        }
    }

    // Whether a ranking made over `self` still stands at `now`. A repair gone is no new work: a tree took it, or it was answered.
    fn stands(&self, now: &Self) -> bool {
        self.head == now.head
            && self.lines == now.lines
            && self.files == now.files
            && self.early == now.early
            && now.repairs.iter().all(|r| self.repairs.contains(r))
    }
}

// A sweep's length: its ranking is dropped with it. One begun while another stands on the thread is part of that one, whose ranking it
// shares and leaves standing.
#[must_use = "the ranking is kept only while the sweep is held"]
pub struct Sweep {
    outer: bool,
}

impl Sweep {
    // A sweep begun on this thread.
    pub fn begin() -> Self {
        let outer = SWEEP.with_borrow(Option::is_none);
        if outer {
            SWEEP.set(Some(None));
        }
        Self { outer }
    }
}

impl Drop for Sweep {
    fn drop(&mut self) {
        if self.outer {
            SWEEP.set(None);
        }
    }
}

// The ranking of `clone` for this thread: `rank`'s, or under a [`Sweep`] the one it made last, less what was taken since.
pub(super) fn ranked(clone: &Path, logs: &Reading, rank: impl FnOnce() -> Ranking) -> Ranking {
    if SWEEP.with_borrow(Option::is_none) {
        return rank();
    }
    // read before a ranking is made, so what moves while it is made is seen at the next pick
    let asked = Asked::read(clone, logs);
    let made = SWEEP.with_borrow(|s| s.as_ref()?.clone());
    if let Some(m) = made {
        if m.asked.stands(&asked) && m.at.elapsed().as_secs() < super::kept::HELD_SECS {
            return less(m.ranking, clone, logs);
        }
    }
    let ranking = rank();
    SWEEP.set(Some(Some(Made {
        at: Instant::now(),
        asked,
        ranking: ranking.clone(),
    })));
    ranking
}

// `r` over the pool as it now stands: the work of each tree taken since it was made is gone, and so is what overlaps that tree
// ([`held::unclash`]), said as a ranking says it.
fn less(mut r: Ranking, clone: &Path, logs: &Reading) -> Ranking {
    let mut now = karo_text::builder_pool::read(logs.common());
    now.retain(|t| !t.free());
    let was = std::mem::replace(&mut r.held, now);
    let new: Vec<Tree> = r
        .held
        .iter()
        .filter(|t| !was.contains(t))
        .cloned()
        .collect();
    if new.is_empty() {
        return r;
    }
    for t in &new {
        let ours = |key: &str, tasks: &[String]| {
            t.feature == key && tasks.iter().any(|x| t.tasks.contains(x))
        };
        r.work.retain(|w| !ours(&w.work.key, &w.work.tasks));
    }
    let reads = crate::builder_queue::Reads::over(clone, logs);
    let mut work = r.work.iter().map(|w| w.work.clone()).collect();
    held::unclash(&mut work, clone, &reads, &new, &mut r.passed);
    let left: HashSet<String> = work.iter().map(super::Work::name).collect();
    r.work.retain(|w| left.contains(&w.work.name()));
    r
}

#[cfg(test)]
mod tests;
