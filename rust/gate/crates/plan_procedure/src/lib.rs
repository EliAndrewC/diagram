// The verbs of a procedure task's close-out: `make procedure-close`, `make procedure-take`, `make procedure-sort` and `make procedure-apply`,
// above the plan gate they record into.

pub mod procedure;

use l7r_gate_core::Reply;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
