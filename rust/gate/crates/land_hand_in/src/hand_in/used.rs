// Writes a finished task's line of the usage log (`measure_usage`'s `usage_log.rs`): the time, the weekly percentage and its account, what
// the task took left to the sampler, since the builder waits here - once its hand-in ended 0 - a commit handed in, a fix-up, a repair, a task found already built. Work only
// brought onto `staging` (`ONTO_STAGING=1`) finishes nothing. The line is written after the reply is made, so it can refuse no hand-in.
// Its time, past the hand-in's `end`, is the step `usage` (S2403): while it had no line, 9 s a hand-in went unseen here.
// PROCESS: GATE_TIME_ATTRIBUTED.parts_with_total

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_measure_usage::measure::usage_log::{finished, Homes};
use l7r_gate_task_tree::builder_tree::{feature_key, task_list};

use super::{after_end, common_of, onto_staging};

// The line of the hand-in `args` (its tasks and feature) that ended `done`, its variables read from `var`.
// PROCESS: TASK_USAGE_LOGGED.logged_as_task_finishes
pub fn logged(args: &[String], cwd: &Path, var: &dyn Fn(&str) -> String, done: &Reply) {
    let ([tasks, feature, ..], 0, false) = (args, done.code, onto_staging::given(var)) else {
        return;
    };
    if let Ok(common) = common_of(cwd) {
        let began = l7r_os::cpu::began();
        let now = std::time::SystemTime::UNIX_EPOCH
            .elapsed()
            .map_or(0, |d| d.as_secs());
        let task = (&*feature_key(feature), &*task_list(tasks));
        finished(&common, task, &Homes::of(var), now);
        after_end((tasks, feature), cwd, "usage", began);
    }
}
