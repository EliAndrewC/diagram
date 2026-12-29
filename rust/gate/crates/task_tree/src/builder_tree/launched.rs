// A free tree a launched builder still works in is not handed out. The registry calls a tree free as soon as its hold ends, while the
// runner's builder may live on there until it is reaped (its task handed in, or withdrawn as already built). Handed out then, the tree's
// next launch is refused for the builder still in it, the tree is released, and the next sweep takes it again. So a free tree the
// runner's launch record (`karo_lane_facts::launched`, which the launch asks too) names with a builder alive is passed over and
// said, and a take that then finds no other free tree makes one more, up to the pool's cap (the builder count and its spare trees). At
// the cap it is refused: the builder ends within its reap and the next sweep asks again.
//
// Making one over waiting is a decision (S1815): each hand-in kept a place empty for the 45 s of its builder's report, and at most
// `tree-spare` trees more are ever made for it, each kept warm from then on. A light tree is made under its own count, whatever the
// cap: it holds no cache, so nothing is lost, and with 25 light places and 12 trees on 2026-12-25 one builder closing its session kept
// 13 places empty.

use std::path::Path;

use karo_lane_facts::launched;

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

// The refusal's line where every free tree was passed over for its live launched builder and the pool stands at its cap of `cap`.
#[must_use]
pub fn refused(cap: usize) -> String {
    format!("builder-tree: refused - no tree handed out: each free tree's launched builder still lives and the pool is at its cap of {cap} trees; the next sweep asks again once one ends\n")
}
