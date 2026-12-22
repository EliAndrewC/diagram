// THE BUILDERS ACTIVE (477 T417; the GM 2026-12-12: "instead of X build slots, it will say Y / X builders active"): Y of the line's
// head is the builders working now - each builders' tree of the pool's registry a task holds (`builder_pool::read`: the lane's, the
// correctness tier's, the coordinator's and the tools' role trees left out; a repair's tree the lane's runner briefed kept in) that a
// LIVE BUILDER WORKS IN (501 T68, `l7r_queue::handout::idle::at_work`): a `claude` process in the tree, or a session's in-process
// builder's recent event-log line carrying it (492 T02), and no recorded end of it since. WHY: until 501 T68 a held tree also counted
// for a recent line of its task or naming it as its `clone`, and for any process in it (477 T745), so on 2026-12-22 the line said 6
// with 3 builders at work, the trees of four stopped at their context cap among them, which hid that they stood empty.
//
// THE HELD TREES WITH NO BUILDER ARE NAMED ([`Active::empty`]; the line's `empty`, `3 / 8 builders (empty: b1, b2)`), whatever they
// wait for - a brief again (`handout::idle::stopped`), the session, a restart's review - but one whose brief is under way or was made
// within `stopped::GRACE_S`, its builder being started.
//
// THE LANE'S OWN BUILDERS STAND APART (489 T72; the GM 2026-12-18: "instead of saying e.g. `7 / 6 builders active` then when there is
// a lane repair builder running, I'd prefer to see e.g. `6 + 1LR / 6 builders active`"): the builders the lane's runners started are
// outside the builder count (468 T219, `repairs::runner_held`), so each active one is counted by its kind ([`mark`]) after the ones
// the count bounds ([`Active`]). A repair the runner gave back to the session counts as any. One a stage's phrase names as running
// has no mark (489 T87, `segment.rs`'s EACH THING IS SAID ONCE), nor has one whose brief is still under way (497 T08): its tree is
// being made ready, no builder in it yet.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use l7r_base::builder_pool::Tree;
use l7r_lane::lane_wake::{briefing, Reading};
use l7r_queue::builder_queue::repairs::{self, Repair};
use l7r_queue::handout::idle::{at_work, held_idle_in, stopped};

// The feature a pool tree held by a repair carries (`make builder-done T=r<n> F=main`).
const MAIN: &str = "main";

// The marks of the builders outside the count, in the order the line says them: a lane repair's (a repair of no task's, `main
// r<n>`, and any the landing lane filed), a batch's fix-up's, and a repair of a change the correctness tier ejected.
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

// The builders active: those the builder count bounds, then those outside it, by [`MARKS`]. Said as the line's head opens (its fields
// `builders`, `doc`, `lr`, `fu`, `cr`, 499 T44): `6`, or `6 + 1fix`, `4 + 3fix` (one sum since 499 T81, each kind still its field) - the light builders, which compile nothing (497 T07), next after the first count: `6 + 2doc`, the GM's
// form of 2026-12-19 (specs/497-lane-builder-followups-6/request.md).
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Active {
    pub(super) counted: usize,
    // The light builders (497 T07), bounded by their own count.
    pub(super) light: usize,
    pub(super) outside: [usize; 3],
    // The held trees with no builder in them, by name (501 T68).
    pub(super) empty: Vec<String>,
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
    let mut held: Vec<Tree> = l7r_base::builder_pool::read(common)
        .into_iter()
        .filter(|t| !t.free())
        .collect();
    let mut out = Active::default();
    if held.is_empty() {
        return out;
    }
    let ended: Vec<PathBuf> = held_idle_in(common, proc, &held)
        .into_iter()
        .map(|(t, _)| t.tree.clone())
        .collect();
    let working: Vec<Tree> = at_work::at_work(common, (&at_work::dirs(proc), now), &held, &ended)
        .into_iter()
        .cloned()
        .collect();
    let readied = briefing::under_way(common);
    held.retain(|t| !working.contains(t));
    out.empty = empty(common, now, &ended, &held)
        .filter(|t| !t.tasks.iter().any(|x| readied.contains(x)))
        .map(|t| {
            let name = t.tree.file_name().unwrap_or_default();
            name.to_string_lossy().into_owned()
        })
        .collect();
    let outside = repairs::runner_held_for(logs, &working);
    // a light task's repair holds a light tree: outside the count by its mark, never a light builder as well (497 T07)
    let light = |t: &&Tree| t.light() && !outside.iter().any(|(o, _)| o.tree == t.tree);
    out.light = working.iter().filter(light).count();
    out.counted = working.len() - out.light - outside.len();
    for (i, m) in MARKS.iter().enumerate() {
        out.outside[i] = outside
            .iter()
            .filter(|(_, r)| mark(r) == *m && !named.contains(&r.id) && !readied.contains(&r.id))
            .count();
    }
    out
}

// The trees of `idle`, held with no builder at work, that stand empty at `now`: one whose builder's end is recorded (`ended`), and any
// other once its hold and its last brief are past `stopped::GRACE_S`.
fn empty<'a>(
    common: &Path,
    now: SystemTime,
    ended: &'a [PathBuf],
    idle: &'a [Tree],
) -> impl Iterator<Item = &'a Tree> {
    let log = common.join(l7r_base::names::POOL_LOG);
    let briefs = l7r_lane::lane_log::lines_with(&log, &["\"brief\""]);
    let secs = now.duration_since(SystemTime::UNIX_EPOCH);
    let since = secs.unwrap_or_default().as_secs_f64() - stopped::GRACE_S;
    let recent = move |utc: &str| l7r_base::iso::parse(utc).is_some_and(|at| at > since);
    idle.iter().filter(move |t| {
        let tree = t.tree.display().to_string();
        let mut own = briefs.iter().rev().filter(|l| l["tree"] == tree.as_str());
        let started = own.next().and_then(|l| l["utc"].as_str());
        ended.contains(&t.tree) || !(recent(&t.since) || started.is_some_and(recent))
    })
}
