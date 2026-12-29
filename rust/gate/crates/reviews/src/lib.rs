// The review checks' shared tooling: the tier review, why a feature may not close, the GM-review queue and the commit lock.

pub mod reviews;

use karo_gate_core::{measure, record, Reply};

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
