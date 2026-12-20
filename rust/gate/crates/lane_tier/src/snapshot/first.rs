// A `[blocking]` HAND-IN FIRST IN THE SNAPSHOT ORDER (feature 468 T44; the GM's forty-seventh entry of
// `specs/449-rust-codebase/port-talk-gm-goal.md`, 2026-12-02: "Why did you not fix it directly through the bypass overide the frist
// time you realized what was happening?"): before the tier freezes `staging`'s whole tip, it takes the first blocking hand-in of the
// chain `develop`..S that stands behind other changes, and runs the PREFIX THROUGH IT as its snapshot - a prefix of one where it is
// the chain's first change. Green, `develop` moves to it and the direct route (`direct.rs`) puts it on main at once; then the step
// runs the whole tip as before, every prefix of it holding the fix.
//
// WHY: the direct route fires only on a move of `develop` over the hand-in, and the tier bisects a red snapshot by prefix in hand-in
// order, so a red that only the blocking change cures is red in every prefix before it - the bisection charges an innocent change
// with it, or ends on one it cannot eject, and the fix never moves `develop` (2026-12-01: 469 T11, f555de4ccb, the hooks suite's ssh
// hang; check-558 and check-559 bisected for about 3 hours through prefixes lacking it, main still from 21:42Z).
//
// Not taken first: a blocking hand-in at the tip (the whole snapshot is that prefix), one ejected, one inside a span (between an
// ejected commit and its revert, where `develop` may not stand: `red.rs`), one whose prefix already ran red (so a red prefix is
// run once, its red read and ejected as any snapshot's, and the step goes on to the whole tip), and one whose prefix a wait holds
// (`waits.rs`: a dependent in it whose dependency's repair stands only after it), and one whose green is kept (`kept.rs`). WHY the wait (477 T103): the step cut that prefix
// to `develop` itself and ended, at every poll, so the whole tip - which holds the repair, and waits on nothing - never ran;
// 2026-12-07 from 13:51Z, 454 T07 (96687bc803) stood between 477 T92 (c42d877f95) and 479 T33's repair r327 (724468ebce).
//
// The prefix through it still carries the changes handed in before it: where one of those is red on its own, that prefix is red,
// its red placed or bisected as any snapshot's - each shorter prefix run with the fix applied uncommitted (468 T47, `red.rs` step
// 2a), so the change before the red one is not charged with the red only the fix cures. Testing it ALONE on `develop`
// (a commit no branch holds) and a tooling-only blocking hand-in landed by land-tooling's route are the task line's other parts,
// filed apart.

use std::path::Path;

use serde_json::Value;

use super::{chain, direct, kept, ran_red, red, waits};
use crate::log;

// The commit of the first blocking hand-in of `develop` `d`..`s` to take first (the module's doc), and its `<feature> <tasks>`.
pub(super) fn blocking(
    common: &Path,
    tree: &Path,
    own: &[Value],
    d: &str,
    s: &str,
) -> Option<(String, String)> {
    let chain = chain(tree, d, s);
    let pool = crate::log::pool(common);
    let hand_ins = log::hand_ins(&pool);
    let lane = log::read(common);
    let spans = red::spans(&chain, &lane);
    direct::blocking(tree, s, &chain, &hand_ins)
        .into_iter()
        .find_map(|(tasks, c)| {
            let at = chain.iter().position(|x| *x == c)?;
            let taken = at + 1 < chain.len()
                && !l7r_lane::lane_log::ejected(&c, &lane)
                && red::inside(&spans, at).is_empty()
                && !ran_red(own, &c)
                && kept::standing(own, &c).is_none()
                && waits::first(common, tree, &c, &chain[..=at], &pool, &lane).is_none();
            taken.then_some((c, tasks))
        })
}
