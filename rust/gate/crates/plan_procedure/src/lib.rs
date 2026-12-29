// The verbs of a procedure task's close-out: `make procedure-close`, `make procedure-take`, `make procedure-sort` and `make procedure-apply`,
// above the plan gate they record into.

pub mod procedure;

use karo_gate_core::Reply;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
