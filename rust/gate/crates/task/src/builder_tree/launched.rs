// A FREE TREE A LAUNCHED BUILDER STILL WORKS IN IS NOT HANDED OUT (477 T693): the handout read only the registry, so a tree freed
// while the runner's `claude -p` builder still lived there (its task withdrawn as already built, or handed in, its process
// not yet ended) was taken again, its launch refused twice by the lane's `dispatch/alone.rs` (477 T556), the tree released by
// 477 T613's rule, and taken again by the next sweep: b2, 2026-12-17 03:46-03:51Z, four times while 477 T687's builder (pid
// 2920611) lived until the 04:00:50 reap, T689 slipped 03:46 -> 04:08. Now a free tree the runner's launch record
// (`l7r_shared::lane_wake::launched`, the same reader the launch asks) names with a builder alive is passed over and said, and a
// take that passed over only such trees is refused, no cold tree made: the builder ends within its reap and the next sweep asks
// again.
//
// LABELS: refusing over making a cold tree is a DECISION (unmeasured) - the pool's rule that a new cold tree is not made while a
// warm one waits, and a cold tree is the builder count's, not this builder's.

use std::path::Path;

use l7r_shared::lane_wake::launched;

// The words naming the builder the runner launched into `tree` that still lives under `proc`, the pool's git common directory
// `common`; none where none does.
#[must_use]
pub fn working(common: &Path, proc: &Path, tree: &Path) -> Option<String> {
    let l = launched::working(&launched::path(common), proc, tree)?;
    Some(format!(
        "builder-tree: {} is free but the runner's builder pid {} ({}, launched {}) still works there - passed over (477 T693)\n",
        tree.display(),
        l.pid,
        l.marker,
        l.utc
    ))
}

// The refusal's line where every free tree was passed over for its live launched builder.
pub const REFUSED: &str = "builder-tree: refused - no tree handed out: each free tree's launched builder still lives; the next sweep asks again once it ends (a new cold tree is not made while a warm one waits)\n";
