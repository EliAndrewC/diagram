// `l7r-gate-task`, the gate's program for the task verbs: the task crate's verbs through its lane door (`l7r_gate_task::lane_door`). Its
// verbs ([`VERBS`]) are the `task` arms of `gate_program` in `scripts/gates/l7r-gate.sh`, which hands each here. This program holds no lane
// crate: the lane's steps are asked of `l7r-gate` ([`Remote`], `l7r_gate_program::lane_ask`), and `l7r-gate` answers the same verbs
// through [`dispatch_with`] with the lane in process.

use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_gate_program::lane_ask;
use l7r_gate_task::lane_door::LaneSteps;
use serde_json::json;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "l7r-gate-task";

// The verbs this program answers: those of the `task` arms of `gate_program` in `scripts/gates/l7r-gate.sh` (`rust/gate/src/tests.rs`
// holds the two equal).
pub const VERBS: &[&str] = &[
    "task-start",
    "task-unstart",
    "task-withdraw",
    "task-move",
    "task-add",
    "task-tag",
    "set-down",
    "phase-read",
    "builder-tree",
    "builder-brief",
    "builder-done",
    "queue",
    "builder-next",
    "own-split",
    "pool-hold",
    "open-tasks",
    "feature-rank",
    "pool-pause",
    "pool-resume",
    "pool-run",
    "designate",
    "prioritize",
    "paperwork-tree",
    "project-add",
];

// The command line `args` where its verb is this program's, the lane asked through `l7r-gate`.
#[must_use]
pub fn dispatch(args: &[String]) -> Option<Reply> {
    let lane = Remote {
        launcher: lane_ask::launcher(),
    };
    dispatch_with(args, &lane, &std::env::current_dir().unwrap_or_default())
}

// [`dispatch`] from `cwd`, the lane's steps asked of `lane`.
#[must_use]
pub fn dispatch_with(args: &[String], lane: &dyn LaneSteps, cwd: &Path) -> Option<Reply> {
    let verb = args.first().filter(|v| VERBS.contains(&v.as_str()))?;
    Some(l7r_gate_task::lane_door::verb(verb, &args[1..], cwd, lane))
}

// The lane reached through `l7r-gate`'s `lane-step` (`lane_ask`); a step the lane would answer by passing the reply on unchanged is
// not asked.
pub struct Remote {
    // The launcher each step runs through (`lane_ask::launcher`).
    pub launcher: PathBuf,
}

impl LaneSteps for Remote {
    fn before_next(&self, cwd: &Path) -> bool {
        // the close adds nothing to the verb's reply; a step that went unanswered is said
        if let Err(why) = lane_ask::ask(&self.launcher, "before-next", &json!({}), cwd) {
            eprint!("{why}");
        }
        true // the lane's process read the logs, and this one has made no reading of them to keep
    }
    fn task_add(&self, args: &[String], cwd: &Path) -> Reply {
        lane_ask::ask(&self.launcher, "task-add", &json!({"args": args}), cwd)
            .unwrap_or_else(lane_ask::refused)
    }
    fn after_verb(&self, verb: &str, mut done: Reply, cwd: &Path) -> Reply {
        // the lane's after-step starts a runner only after a `pool-run` or a `designate` that passed (`l7r_gate_lane::pool_run::after_verb`)
        if !["pool-run", "designate"].contains(&verb) || done.code != 0 {
            return done;
        }
        let input = json!({"verb": verb, "done": lane_ask::reply_json(&done)});
        match lane_ask::ask(&self.launcher, "after-verb", &input, cwd) {
            Ok(after) => after,
            Err(why) => {
                done.stderr.push_str(&why);
                done
            }
        }
    }
}

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;

#[cfg(test)]
mod tests;
