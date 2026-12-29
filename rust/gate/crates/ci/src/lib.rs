// The route and a gated push's conditions, and the push's credential: `karo-gate ci`, `github-token`.

pub mod ci;

use karo_gate_arbiter::arbiter;
use karo_gate_core::{codeid, Reply};
use karo_gate_tree::{delta, stamp, state};

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
