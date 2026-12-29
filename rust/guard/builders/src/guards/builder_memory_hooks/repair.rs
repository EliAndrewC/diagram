// The lane's word that a repair was filed for the task of a builder at work, written by `lane_dispatch`'s `builder/tier/told.rs`.

use std::path::Path;

use super::taken;
use karo_base::state::field;
use karo_lane_facts::{agent, repair_note};
use karo_text::env;

// PROCESS: REPAIR_TREE_AT_ITS_REF.told_at_next_call
// The word that the lane filed a repair for `holder`'s task, said to the builder it was written for alone.
pub(super) fn noted(common: &Path, holder: &str) -> Option<String> {
    let said = taken(&repair_note::file(common, holder))?;
    let mine = env::var(agent::ENV);
    (!mine.is_empty() && field(&said, "marker") == mine).then(|| {
        format!(
            "builder-repair: the lane filed repair {} for your task while you worked, and changes wait on it. Take it up now, before more work: \
             `{}`. It keeps your tree and your uncommitted work, and your next hand-in is the repair's. If that brief is refused, leave the \
             work in the tree and end with your report, naming the refusal.",
            field(&said, "repair"),
            field(&said, "brief"),
        )
    })
}

#[cfg(test)]
mod tests;
