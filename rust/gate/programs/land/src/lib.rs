// The gate's program for the landing's verbs, `l7r-gate-land`: those of [`VERBS`]. Being a program of its own, it is built
// without the lane's crates. A verb that is not a landing (a hand-in, a carry, a tick, a filing) runs here, and the lane's steps
// after it are asked through the launcher ([`Remote`]), only where the lane would do something. A landing, or its stop, is handed
// over whole, because it runs under the lane's hold, which lives in the lane's crates. `l7r-gate` answers the same verbs through
// [`dispatch_with`], with the lane in process.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool::Base;
use l7r_gate_core::Reply;
use l7r_gate_land::lane_door::{HeldLanding, LaneSteps};
use l7r_gate_land_run::HandHold;
use l7r_gate_program::lane_ask;
use serde_json::{json, Value};

// The program's name, its `[[bin]]`.
pub const NAME: &str = "l7r-gate-land";

// The verbs this program answers: `scripts/gates/l7r-gate.sh`'s `land` arm, word for word (a test in `rust/gate/src/tests.rs`
// holds the two equal).
pub const VERBS: &[&str] = &["land", "tick", "backup-push", "meets-staging"];

// The reply to the command line `args` where its verb is this program's, the lane asked through the launcher.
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
    let land = |words: &[String]| l7r_gate_land::lane_door::land_or_hand_in(words, cwd, lane);
    Some(match args.first()?.as_str() {
        // every form of the tick goes through the land crate's door, which at `staged` files one made in the coordinator's tree
        // onto `staging`
        "tick" => land(&[vec!["--tick".to_owned()], args[1..].to_vec()].concat()),
        "land" => land(&args[1..]),
        // the detached backup push, started after a move of staging or develop where that branch has stood ahead of `origin/main`
        // too long
        "backup-push" => l7r_gate_land_base::backup::cli(&args[1..], cwd),
        // a builder's work asked, before it compiles, for the conflict its hand-in would stop on
        "meets-staging" => l7r_gate_land::meets_staging(&args[1..], cwd),
        _ => return None,
    })
}

// The lane reached through the launcher's `lane-step` verb (`lane_ask`).
pub struct Remote {
    // The launcher each step runs through (`lane_ask::launcher`).
    pub launcher: PathBuf,
}

impl Remote {
    // The step `step` asked with `input` from `cwd`; where it goes unanswered, `done` with the line saying so.
    fn after(&self, step: &str, input: &Value, mut done: Reply, cwd: &Path) -> Reply {
        match lane_ask::ask(&self.launcher, step, input, cwd) {
            Ok(after) => after,
            Err(why) => {
                done.stderr.push_str(&why);
                done
            }
        }
    }
}

impl LaneSteps for Remote {
    fn held(&self, args: &[String], cwd: &Path, land: &HeldLanding<'_>) -> Reply {
        if l7r_gate_land::verbs::is_verb(args) {
            return land(args, cwd, &Hold { lane: self, cwd });
        }
        // a landing, or its stop, runs whole on the other side, under the lane's hold
        lane_ask::ask(&self.launcher, "land-held", &json!({"args": args}), cwd)
            .unwrap_or_else(lane_ask::refused)
    }
    fn serves_hand_ins(&self, base: &Result<Base, String>) -> bool {
        l7r_lane::lane_wake::serves_hand_ins(base)
    }
    fn on_hand_in(&self, args: &[String], done: Reply, serves: bool, cwd: &Path) -> Reply {
        // only a hand-in, and only where the lane serves hand-ins, starts the lane's runner
        // (`l7r_gate_lane_runner::runner::on_hand_in`)
        if args.first().map(String::as_str) != Some("--hand-in") || !serves {
            return done;
        }
        let input = json!({"args": args, "done": lane_ask::reply_json(&done), "serves": serves});
        self.after("on-hand-in", &input, done, cwd)
    }
    fn on_hand_in_check_tier(
        &self,
        args: &[String],
        done: Reply,
        staged: bool,
        cwd: &Path,
    ) -> Reply {
        // only a hand-in, a filing or a tick that passed at `staged` starts the correctness tier's runner
        // (`l7r_gate_lane_runner::runner::on_hand_in_check_tier`)
        let verb = args.first().map(String::as_str);
        let filed = matches!(
            verb,
            Some("--hand-in" | "--file-staged" | "--file-pages" | "--tick")
        );
        if !filed || !staged || done.code != 0 {
            return done;
        }
        let input = json!({"args": args, "done": lane_ask::reply_json(&done), "staged": staged});
        self.after("check-tier", &input, done, cwd)
    }
}

// The hold handed to a verb that runs here. A hand-in may ask the lane to moot a repair through it. The hold of a landing by hand
// is never placed by a verb, since a landing does not run here ([`Remote`]'s `held`).
struct Hold<'a> {
    lane: &'a Remote,
    cwd: &'a Path,
}

impl HandHold for Hold<'_> {
    fn place(&self, _reason: &str) {
        eprint!("{NOT_A_LANDING}");
    }
    fn lift(&self) {
        eprint!("{NOT_A_LANDING}");
    }
    // a repair's builder that found it already built answers it as moot from its own tree (`make builder-done ALREADY_BUILT=`)
    fn moot(&self, repair: &str, reason: &str) -> Reply {
        let input = json!({"repair": repair, "reason": reason});
        lane_ask::ask(&self.lane.launcher, "moot", &input, self.cwd)
            .unwrap_or_else(lane_ask::refused)
    }
}

// Said where a verb asks the hold a landing places: nothing is placed or lifted.
const NOT_A_LANDING: &str =
    "l7r-gate-land: a hand landing's hold is placed by l7r-gate, which runs the landing (499 T38); this verb neither places nor lifts it\n";

#[cfg(test)]
mod tests;
