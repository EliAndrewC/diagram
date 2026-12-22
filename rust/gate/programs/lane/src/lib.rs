// THE GATE'S PROGRAM FOR THE LANE'S VERBS (499 T38, step 2 of the split 499 T31 measured): `l7r-gate-lane` - `lane`, and `lane-step`,
// each step the task and land programs ask of the lane (499 T37's `LaneSteps`, [`lane_steps`]), `scripts/gates/l7r-gate.sh`'s `lane`
// arm of `gate_program` ([`VERBS`]). It is built from the lane's crates alone, so an edit outside them rebuilds it not; a landing, which
// runs under the lane's hold, runs here whole (`land-held`). `l7r-gate` answers the same verbs through [`dispatch`], and is the
// runner's program: a runner's start asks develop's shared build (`L7R_GATE_TOOLS`), which is `l7r-gate`.

use std::path::PathBuf;

use l7r_gate_core::Reply;

pub mod lane_steps;

pub use lane_steps::InProcess;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "l7r-gate-lane";

// The verbs this program answers: `scripts/gates/l7r-gate.sh`'s `lane` arm, word for word (`rust/gate/src/lib.rs`'s test holds the
// two equal).
pub const VERBS: &[&str] = &["lane", "lane-step"];

// This binary, which the lane's start runs again as its runner (feature 461 T12).
#[must_use]
pub fn exe() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}

// The working directory, where the lane (feature 461 T11: `make lane`, from any tree of the clone) and a step start.
fn here() -> PathBuf {
    std::env::current_dir().unwrap_or_default()
}

// The environment's `k`, as the lane reads it.
fn var(k: &str) -> Option<String> {
    std::env::var(k).ok()
}

// The command line `args` where its verb is the lane's.
#[must_use]
pub fn dispatch(args: &[String]) -> Option<Reply> {
    Some(match args.first()?.as_str() {
        "lane" => l7r_gate_lane::cli(&args[1..], &here(), &exe(), &var),
        "lane-step" => lane_steps::step(&args[1..], &mut std::io::stdin(), &here(), &exe()),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
