// A free tree a launched builder still works in is not handed out. The registry calls a tree free as soon as its hold ends, while the
// runner's builder may live on there until it is reaped (its task handed in, or withdrawn as already built). Handed out then, the tree's
// next launch is refused for the builder still in it, the tree is released, and the next sweep takes it again. So a free tree the
// runner's launch record (`l7r_lane_facts::launched`, which the launch asks too) names with a builder alive is passed over and
// said, and a take that then finds no other free tree is refused: the builder ends within its reap and the next sweep asks again.
//
// Refusing over making a cold tree is a decision, unmeasured: it is the pool's rule that no new cold tree is made while a warm one waits.
// A light tree is made all the same, under its own count: it holds no cache, so nothing is lost, and with 25 light places and 12 trees
// on 2026-12-25 one builder closing its session kept 13 places empty.

use std::path::Path;

use l7r_lane_facts::launched;

// The words naming the builder the runner launched into `tree` that still lives under `proc`, the pool's git common directory `common`;
// none where none does.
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
