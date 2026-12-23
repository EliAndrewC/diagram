// A LANE BATCH IS REFUSED ONLY ON ITS OWN TASKS' PASSES (feature 461 T122). WHY: the lane's first pass (`land`'s `cheap.rs`
// `ledger_refusal`) refused a whole batch on the coordinating session's own check passes that had no row yet - passes tied to none
// of the batch's tasks - and only the session could write them: batch 461-7 (461 T36, T87) stopped at attempts 2 and 3 on
// 2026-11-28 (`l7r-lane/attempts/461-7-2.log`, `-3.log`, 14:54Z and 14:58Z) and batch 462-10 (462 T560) at attempt 1 (15:01Z), each
// cleared only by the session writing its rows and restarting the lane. Replayed that day (the clone's pass log, the ledger as it
// stood before each hand-written row, `--refuse --landing --tasks` as the first pass asks it): 461-7 was refused on an
// escalation-check (`Judge this draft item for the GM ...`) and a spec-fidelity-verify round (`MODE 3 (VERIFY) - round 1 of
// feature 461-landing-lane ...`), 462-10 on that round's round 2 - each read Unowned (no task named, no pool tree held), beside the
// batch's own two plan reviews, Own, which the landing's own write takes. Fixing the first pass alone would only move the refusal
// past the gate: the push's `ledger-owed --refuse` row (`cohort`'s `push.rs`) asks the same passes with no landing named.
//
// So a `--refuse` that is the LANE'S counts only the passes tied to the batch's own tasks (`Side::Own`: a plan review naming one, a
// pass whose words, builder or pool-tree hold - 451 T305 - name one); another open task's are left as before (451 T147, T157), and
// the rest - the session's own - are left to the session's own push, which refuses them as it always did, and the note line says
// how many. At the push, which names no landing, the batch's feature and tasks are read from `SPECIFY_FEATURE` (the lane's runner
// sets it) and `L7R_LAND_TICKS` (the landing sets it for its push). A hand landing and every push not the lane's are
// unchanged; a hand-in has the same rule over its own pool tree (461 T124, `hand_in.rs`).
//
// WHAT MAKES A RUN THE LANE'S: `L7R_LANE_BATCH` set, the ledger's repository the lane's tree (the one the pool's registry holds
// under `builder_pool::LANE`, matched by its canonical path), and that batch open in `l7r-lane/lane.jsonl` - the reading of the
// red-gate tripwire's stand-down (`tree`'s `state.rs`, `lane_run`), since the variable alone is a plain export anyone can set and
// would make an unrecorded escape of this refusal.

use std::path::Path;

use l7r_base::builder_pool;
use l7r_check_rounds::checks;
use l7r_lane::lane_log;

// What the process says of the lane: the batch it runs (`L7R_LANE_BATCH`), the feature (`SPECIFY_FEATURE`) and the tasks it lands
// (`L7R_LAND_TICKS`), each "" where unset.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only
pub struct Lane {
    pub batch: String,
    pub feature: String,
    pub ticks: String,
}

impl Lane {
    // The process's own.
    #[must_use]
    pub fn of_process() -> Self {
        let var = |k: &str| std::env::var(k).unwrap_or_default();
        Self {
            batch: var("L7R_LANE_BATCH"),
            feature: var("SPECIFY_FEATURE"),
            ticks: var("L7R_LAND_TICKS"),
        }
    }

    // Is a run over the repository `repo` the lane's (the module's doc)?
    #[must_use]
    pub fn runs(&self, repo: &Path) -> bool {
        if self.batch.is_empty() {
            return false;
        }
        let common = checks::common_dir(repo);
        // a registry path that no longer resolves matches nothing, nor does a repository that does not
        let here = std::fs::canonicalize(repo).unwrap_or_default();
        let in_tree = builder_pool::read_all(&common)
            .iter()
            .any(|t| t.lane() && std::fs::canonicalize(&t.tree).is_ok_and(|p| p == here));
        in_tree
            && lane_log::batches(&lane_log::lines_of(&common.join("l7r-lane/lane.jsonl")))
                .iter()
                .any(|b| b.id == self.batch && b.open())
    }
}

// The note line of a lane's refusal: how many passes, tied to none of the batch's tasks, were left to the session's own push; ""
// where none was.
#[must_use]
pub fn note(batch: &str, left: usize) -> String {
    if left == 0 {
        return String::new();
    }
    format!("ledger-owed: lane batch {batch}: {left} pass(es) tied to none of its tasks left to the session's own push, which refuses them (461 T122)\n")
}

#[cfg(test)]
mod tests;
