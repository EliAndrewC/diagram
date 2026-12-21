// The lane's own steps behind the task and land crates' doors (499 T37, step 1 of the split 499 T31 measured): `l7r_gate_task`'s
// and `l7r_gate_land`'s `lane_door::LaneSteps`, each step the lane crate's function the binary called in place before. This binary
// links the lane, so its doors are answered in process; a task or land program built without it (499 T38) answers them its own way.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool::Base;
use l7r_gate_core::Reply;
use l7r_gate_land::lane_door::HeldLanding;

// The lane in process: `exe` the binary the lane's runner is started from (feature 461 T12).
pub struct InProcess {
    pub exe: PathBuf,
}

impl l7r_gate_task::lane_door::LaneSteps for InProcess {
    fn before_next(&self, cwd: &Path) {
        l7r_gate_lane_dispatch::moves::before_next(cwd);
    }
    fn task_add(&self, args: &[String], cwd: &Path) -> Reply {
        l7r_gate_lane_dispatch::review::at_once::task_add(args, cwd)
    }
    fn after_verb(&self, verb: &str, done: Reply, cwd: &Path) -> Reply {
        l7r_gate_lane::pool_run::after_verb(verb, done, cwd, &self.exe)
    }
}

impl l7r_gate_land::lane_door::LaneSteps for InProcess {
    fn held(&self, args: &[String], cwd: &Path, land: &HeldLanding<'_>) -> Reply {
        l7r_gate_lane::lane::held(args, cwd, &self.exe, land)
    }
    fn serves_hand_ins(&self, base: &Result<Base, String>) -> bool {
        l7r_lane::lane_wake::serves_hand_ins(base)
    }
    fn on_hand_in(&self, args: &[String], done: Reply, serves: bool, cwd: &Path) -> Reply {
        l7r_gate_lane_runner::runner::on_hand_in(args, done, serves, cwd, &self.exe)
    }
    fn on_hand_in_check_tier(
        &self,
        args: &[String],
        done: Reply,
        staged: bool,
        cwd: &Path,
    ) -> Reply {
        l7r_gate_lane_runner::runner::on_hand_in_check_tier(args, done, staged, cwd, &self.exe)
    }
}

#[cfg(test)]
mod tests {
    use l7r_gate_land::lane_door::LaneSteps as _;
    use l7r_gate_task::lane_door::LaneSteps as _;

    use super::InProcess;

    // Each step reaches the lane crate's function the binary called in place before (499 T37): outside a repository the filing is
    // refused as the lane's own, the landing is the land crate's usage refusal held by the lane, and neither runner starts for a
    // verb that is not a hand-in.
    #[test]
    fn each_lane_step_is_the_lane_crate_s_own() {
        let root = l7r_base::tempdir::TempDir::new("gate-lane-steps");
        let lane = InProcess {
            exe: "/no/such/l7r-gate".into(),
        };
        let filed = lane.task_add(&[], root.path());
        let own = l7r_gate_lane_dispatch::review::at_once::task_add(&[], root.path());
        assert_eq!((filed.code, filed.stderr), (own.code, own.stderr));
        let carry = ["--carry".to_owned()];
        let r = l7r_gate_land::lane_door::land_or_hand_in(&carry, root.path(), &lane);
        let plain = l7r_gate_land::cli(&carry, root.path());
        assert_eq!(
            (r.code, r.stdout, r.stderr),
            (plain.code, plain.stdout, plain.stderr)
        );
        assert!(lane.serves_hand_ins(&Ok(l7r_base::builder_pool::Base::Origin)));
    }
}
