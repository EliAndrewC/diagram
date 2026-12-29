// The push (`push-checks` and `push-gate`: its checks, and what each push gate judges).
//
// Three more commands are here because the push runs them: `open-features` for its `--check`, `close-check` for its `--push` over
// the reasons in `reviews::closing`, and `make-docs`, which the landing also asks in process.

pub mod close_check;
pub mod make_docs;
pub mod open_features;
pub mod push;

use l7r_gate_core::{codeid, Reply};
use l7r_gate_plan::plan;
use l7r_gate_tree::{checks, stamp};

#[cfg(test)]
use l7r_gate_core::{record, write_executable};

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;

#[cfg(test)]
mod fixture;
