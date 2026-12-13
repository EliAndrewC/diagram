//! A HAND-IN OF PROCEDURE TASKS (485 T04, plan D5): a hand-in whose every task runs a procedure replacing the plan review puts the
//! section's asks off, as a build half's are ([`super::section_of`]) - it has no section, and its close-out (the process-format runs,
//! the quiz) is the session's dispatch after the hand-in, so asking it here would wait on what cannot run yet. The tick, the push and
//! the landing's first pass still hold it until `make procedure-close` records it.
//! PROCESS: `PLAN_REVIEWED_BEFORE_TICK` - A task is ticked, and its tick pushed, only on a current CLEAR review of the plan blocks it answers for

use std::path::Path;

use l7r_gate_task::tick::Section;

/// [`super::section_of`] for a hand-in of `tasks` of `dir`.
pub(super) fn section_for(kind: &str, dir: &Path, tasks: &[String]) -> Section {
    if !tasks.is_empty()
        && tasks
            .iter()
            .all(|t| l7r_gate_plan::plan::replaces_plan_review(dir, t))
    {
        return Section::Closing;
    }
    super::section_of(kind)
}
