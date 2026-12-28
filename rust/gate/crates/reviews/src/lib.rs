// The review checks' shared tooling: the tier review, why a feature may not close, the GM-review queue and the commit lock.

pub mod reviews;

use l7r_gate_core::{measure, record, Reply};

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
