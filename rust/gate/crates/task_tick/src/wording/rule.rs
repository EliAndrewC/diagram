// The hold on a process change that no plan review reads, asked at the hand-in and at the tick.

use std::path::Path;

// `said`, or, where it refuses nothing, that the process rule of a task that owes no plan review is still to be judged, or its section to be read by Opus. `then` is the step
// the refusal ends on.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review
pub(super) fn or_rule(
    said: String,
    spec_dir: &Path,
    task: &str,
    section: Option<&str>,
    changed: &[String],
    then: &str,
) -> String {
    if !said.is_empty() {
        return said;
    }
    // PROCESS: CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial
    karo_gate_plan::plan::rule_unjudged(spec_dir, task, section, changed)
        .or_else(|| karo_gate_plan::plan::second_read_owed(spec_dir, task, section))
        .map_or(said, |why| format!("{why}, {then}"))
}

#[cfg(test)]
mod tests;
