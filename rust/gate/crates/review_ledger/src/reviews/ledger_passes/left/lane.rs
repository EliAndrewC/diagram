// A lane batch is refused only on its own tasks' passes. The coordinating session's own check passes, tied to none of the batch's
// tasks, are in the same log, and only the session can write their rows; a batch refused on them would stop the lane until it did.
// So they are left to the session, and the note line says how many.
//
// The rule holds at the landing's first pass and at its push alike, or the refusal would only move past the gate. The push names no
// landing, so there the batch's feature and tasks are read from `SPECIFY_FEATURE` and `KARO_LAND_TICKS`.
//
// A run is the lane's where `KARO_LANE_BATCH` is set, the ledger's repository is the lane's tree (the one the pool's registry holds
// under `builder_pool::LANE`), and that batch is open in `karo-lane/lane.jsonl`. The variable alone is not enough, because an export
// anyone can set would be an escape that leaves no record.

use std::path::Path;

use karo_check_rounds::checks;
use karo_lane::lane_log;
use karo_text::builder_pool;

// What the process says of the lane: the batch it runs (`KARO_LANE_BATCH`), the feature (`SPECIFY_FEATURE`) and the tasks it lands
// (`KARO_LAND_TICKS`), each "" where unset.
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
            batch: var("KARO_LANE_BATCH"),
            feature: var("SPECIFY_FEATURE"),
            ticks: var("KARO_LAND_TICKS"),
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
            && lane_log::batches(&lane_log::lines_of(&common.join("karo-lane/lane.jsonl")))
                .iter()
                .any(|b| b.id == self.batch && b.open())
    }
}

// The note line of a lane's refusal: how many passes, tied to none of the batch's tasks, were left to the session's own filing; ""
// where none was.
#[must_use]
pub fn note(batch: &str, left: usize) -> String {
    if left == 0 {
        return String::new();
    }
    format!("ledger-owed: lane batch {batch}: {left} pass(es) tied to none of its tasks left to the session's own filing (make file-staged), which refuses them once a day old (461 T122)\n")
}

#[cfg(test)]
mod tests;
