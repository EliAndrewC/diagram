// PROCESS: BUILDER_SCHEDULING_POLICY.first_at_every_wait
// A PRIORITIZED TASK'S BUILD GOES FIRST: a long build of a pool tree held by one of the first names of the priority
// (`l7r_lane::pool_hold::first`) takes its first token ahead of every other long build, as a builder's gate build does (`pool.rs`). It
// takes none kept for promotion and gives way to a critical build and a short one as any long build does, and past its first token it
// grows as any build does.
//
// Each run reads it for itself at its start, from the pool's registry, so it ends with the tree's hold. The pre-warm, which nobody waits
// for, never does. The shell's tool builds ask the same rule through `l7r-rust first` ([`STEP`]; `build-slot.sh`'s
// `build_slot_critical_of`).
//
// Its back-out is the gate build's own: `echo off > ~/.cache/l7r-build-slots/gate-first`, or `L7R_BUILD_GATE_FIRST=off` on one run.

use std::path::Path;

use crate::Reply;

// `l7r-rust first`: exit 0 where the tree is held by a task that goes first, 1 where not.
pub(in crate::rustc) const STEP: &str = "first";
// The back-out's knob, and its file beside the slots; `build-slot.sh` names the same.
pub(in crate::rustc) const KNOB: &str = "L7R_BUILD_GATE_FIRST";
pub(in crate::rustc) const FILE: &str = "gate-first";

pub(in crate::rustc) fn answer(tree: &Path) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: String::new(),
        code: i32::from(!held(tree)),
    }
}

fn held(tree: &Path) -> bool {
    l7r_base::layout::common_dir(tree)
        .is_some_and(|common| l7r_lane::pool_hold::first::held(&common, tree))
}

// Whether a run of `make` in `tree` goes first, its tokens under `dir` and its environment read through `env`.
pub(in crate::rustc) fn goes(
    env: &dyn Fn(&str) -> Option<String>,
    dir: &Path,
    tree: &Path,
    make: &str,
) -> bool {
    let word = env(KNOB)
        .filter(|v| !v.trim().is_empty())
        .or_else(|| std::fs::read_to_string(dir.join(FILE)).ok());
    make != crate::rustc::prewarm::STEP && word.is_none_or(|w| w.trim() != "off") && held(tree)
}
