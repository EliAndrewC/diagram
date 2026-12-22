// PROCESS: `LANDING_ONLY_IN_LANE`
//
// THE ONE ROUTE TO LAND (feature 461 T29, plan D11 phase 4; FR-001, FR-003): `make land` runs only in the landing lane's tree - the
// tree the pool's registry holds under the reserved holder `lane` (`builder_pool::LANE`, 461 T13), matched by its canonical path - so
// no gate runs in the coordinator's clone (FR-001, by where gates run: plan D10) and every landing is the lane's (FR-003). Anywhere
// else it is refused before anything runs, naming the route: the work handed in by `make builder-done`, the lane started by
// `make lane-start`. WHY a tree and not a variable: `L7R_LANE_BATCH` and `L7R_LAND_ALONE` are plain exports anyone can set, so
// letting either through would be an unrecorded escape (as the red-gate tripwire's stand-down reads the tree too, `tree/src/state.rs`'s
// `lane_run`). The lane's runner (`lane_batch/src/run.rs`, step 3) runs in that tree (`<clone>-land`, the tree D1 adopted as the lane's) and
// passes unasked.
//
// THE ESCAPE, `LAND_HERE_OK="<reason>"`, for the lane's own failure (D11: on 2026-11-28 the coordinator landed by hand while the lane
// was learning to handle failures - halving, T25's conflict repair, T90's build-half rule): read first, held to the reason floor
// (`escape::enough`), and recorded either way in the guard log as `land-here` (`make guard-log GUARD=land-here`). A landing let
// through outside the lane goes on as before, from a clean tree: since T30 retired land-alone a dirty one is refused by the first pass,
// naming each change (`writers.rs`).
//
// A LANDING LET THROUGH HOLDS THE LANE ITSELF (461 T160, [`HandHold`]): it places the lane's hold (461 T152) at its start where none
// stands and lifts what it placed at its end, red or green - where the coordinator ran `make lane-hold` before it and `make
// lane-release` after, a forgotten hold caught only by the pool-idle Stop rule past `LANE_HOLD_STALE_S` and a forgotten placing by
// nothing. A hold already standing (placed by hand, on purpose) is left standing. The hold's writers are the lane crate's, which builds
// on this one, so the binary hands them in.
// PROCESS: `LANE_HOLD_RELEASED.hand_landing_holds`

use std::path::{Path, PathBuf};

use l7r_base::env::Rooted;
use l7r_base::escape::enough;
use l7r_base::log::Entry;
use l7r_base::py_text::strip;
use serde_json::Value;

// The escape: a landing outside the lane's tree, for the lane's own failure.
// PROCESS: LANDING_ONLY_IN_LANE.escape_for_lane_failure
pub(super) const ESCAPE: &str = "LAND_HERE_OK";
// The guard-log name its firings are recorded under.
// PROCESS: LANDING_ONLY_IN_LANE.firings_recorded
pub(super) const GUARD: &str = "land-here";

// The lane's hold as a hand landing places and lifts it (461 T160): the lane crate's `hold::Hand`, handed in by the binary.
pub trait HandHold {
    // At the landing's start: the hold placed for `reason` where none stands, a standing one left as it is.
    fn place(&self, reason: &str);
    // At its end, red or green: the hold [`HandHold::place`] placed lifted, and nothing else.
    fn lift(&self);
    // After `make land-stop` stopped this tree's landing and it ended (461 T186): the hold standing lifted where a hand landing
    // of this tree placed it ([`HAND_HOLD`] its reason's start), and nothing else; nothing where no hold is placed.
    fn lift_stopped(&self) {}
    // A lane repair answered moot on `reason`, as `make repair-moot R=<repair> REASON=` answers it (468 T143: `make builder-done
    // ALREADY_BUILT=` from a repair's tree): the lane's verb, which this crate cannot reach (the lane depends on it); refused here.
    fn moot(&self, repair: &str, _reason: &str) -> l7r_gate_core::Reply {
        l7r_gate_core::Reply {
            stdout: String::new(),
            stderr: format!("repair-moot: no lane answers {repair} here - make repair-moot R={repair} REASON=\"<why>\" in the clone\n"),
            code: 2,
        }
    }
}

// The start of the reason a hand landing's hold carries: `the hand landing of <feature> <tasks>`.
pub const HAND_HOLD: &str = "the hand landing of ";

// No hold placed: a landing asked of the land crate alone.
pub struct NoHold;

impl HandHold for NoHold {
    fn place(&self, _: &str) {}
    fn lift(&self) {}
}

// What the route rules of a landing: in the lane's tree, let through by the escape (with the line to print), or refused.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Route {
    Lane,
    Escaped(String),
    Refused(String),
}

// The lane's tree as the registry of the clone whose common git directory is `common` names it, if one is adopted.
// PROCESS: LANDING_ONLY_IN_LANE.tree_from_registry
fn lane_tree(common: &Path) -> Option<PathBuf> {
    l7r_base::builder_pool::read_all(common)
        .into_iter()
        .find(l7r_base::builder_pool::Tree::lane)
        .map(|t| t.tree)
}

// Is `root` the lane's tree: the registry's lane entry, both paths canonical.
// PROCESS: LANDING_ONLY_IN_LANE.tree_from_registry
fn in_lane(root: &Path, lane: Option<&Path>) -> bool {
    let canon = |p: &Path| std::fs::canonicalize(p).ok();
    lane.is_some_and(|l| canon(l).is_some() && canon(l) == canon(root))
}

// The route of a landing of `tasks` of `feature` from `root`, recorded where it is not the lane's.
// PROCESS: LANDING_ONLY_IN_LANE.lane_tree_only
// PROCESS: LANDING_ONLY_IN_LANE.escape_for_lane_failure
pub(super) fn rule(root: &Rooted, feature: &str, tasks: &[String]) -> Route {
    // the common directory by the layout resolver, from the files (463 T048): a worktree's `.git` is a FILE
    let lane = l7r_base::layout::common_dir(root).and_then(|c| lane_tree(&c));
    if in_lane(root, lane.as_deref()) {
        return Route::Lane;
    }
    let here = root.display();
    let t = tasks.join(" ");
    let why = strip(&root.var(ESCAPE)).to_owned();
    if !why.is_empty() {
        if !enough(&why) {
            record(root, "blocked", &why, "LAND_HERE_OK-no-reason");
            return Route::Refused(format!("land: refused - {ESCAPE} needs a REASON, not just a value - two words and eight characters; say why the lane cannot land {t}"));
        }
        record(
            root,
            "escaped",
            &format!("{feature} {t} in {here}: {why}"),
            "land-here-ok",
        );
        return Route::Escaped(format!(
            "land: {ESCAPE} - landing outside the lane's tree, recorded: {why}"
        ));
    }
    record(
        root,
        "blocked",
        &format!("{feature} {t} in {here}"),
        "outside-the-lane",
    );
    let lane = lane.map_or_else(
        || "no lane tree is adopted yet (make builder-tree-adopt TREE=<clone>-land)".to_owned(),
        |l| format!("its tree is {}", l.display()),
    );
    Route::Refused(format!(
        "land: refused - nothing ran: a landing runs only in the landing lane's tree, not {here}; {lane} (461 T29).\n  \
         Hand the work in: make builder-done T=<task> F={feature} MSG=\"<subject>\" - make lane-start starts the lane, which lands it.\n  \
         Only where the lane itself cannot land: {ESCAPE}=\"<why the lane cannot>\" make land F={feature} T=\"{t}\" NOTE=\"<what was verified>\" (recorded)"
    ))
}

// One guard-log entry of the route, into the root's environment's `GUARD_LOG_DIR` where it names one, else the log's own; never fails.
// PROCESS: LANDING_ONLY_IN_LANE.firings_recorded
fn record(root: &Rooted, event: &str, detail: &str, rule: &str) {
    let detail: String = detail.chars().take(400).collect();
    let dir = root
        .opt("GUARD_LOG_DIR")
        .filter(|d| !d.is_empty())
        .map_or_else(l7r_base::log::dir, PathBuf::from);
    let _ = l7r_base::log::write_at(
        &dir,
        &Entry {
            guard: GUARD,
            event,
            detail: &detail,
            rule,
            context: None,
            input: &Value::Null,
            session_name: "",
        },
        std::time::SystemTime::now(),
    );
}

#[cfg(test)]
pub mod tests;
