// The gate's program for the lane's verbs, `karo-gate-lane`: `lane`, and `lane-step`, by which the task and land programs ask a step
// of the lane ([`lane_steps`]). They are the `lane` arm of `gate_program` in `scripts/gates/karo-gate.sh` ([`VERBS`]). It is built
// from the lane's crates alone, so that an edit outside them does not rebuild it. A landing runs under the lane's hold, so it runs
// here whole (`land-held`). `karo-gate` answers the same verbs through [`dispatch`], and is the runner's program: a runner's start
// asks for develop's shared build (`KARO_GATE_TOOLS`), which is `karo-gate`.

use std::path::PathBuf;

use karo_gate_core::Reply;

pub mod lane_steps;

pub use lane_steps::InProcess;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "karo-gate-lane";

// The verbs this program answers: `scripts/gates/karo-gate.sh`'s `lane` arm, word for word (`rust/gate/src/lib.rs`'s test holds the
// two equal).
pub const VERBS: &[&str] = &["lane", "lane-step"];

// This binary, which the lane's start runs as its runner where the lane's tree has no launcher (`runner::runner_exe`).
#[must_use]
pub fn exe() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}

// The working directory, where the lane (`make lane`, from any tree of the clone) and a step start.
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
        "lane" => karo_gate_lane::cli(&args[1..], &here(), &exe(), &var),
        "lane-step" => lane_steps::step(&args[1..], &mut std::io::stdin(), &here(), &exe()),
        _ => return None,
    })
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
