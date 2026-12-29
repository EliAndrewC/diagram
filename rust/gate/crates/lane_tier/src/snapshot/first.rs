// A `[blocking]` hand-in goes first in the snapshot order. Before the tier freezes `staging`'s whole tip, it takes the first
// blocking hand-in of the chain `develop`..S that stands before the tip, and runs the prefix through it as a snapshot. Where that
// is green, `develop` moves to it and the direct route (`direct.rs`) puts it on main at once; then the step runs the whole tip,
// every prefix of which holds the fix.
//
// Without this the fix may never arrive. The direct route fires only when `develop` moves over the hand-in, and a red that only
// the blocking change cures is red in every prefix before it, so a bisection charges an innocent change with it or ends on one it
// cannot eject.
//
// Not taken first:
//
// - a blocking hand-in at the tip, where the whole snapshot is that prefix;
// - one ejected, or one inside a span (between an ejected commit and its revert, where `develop` may not stand: `red.rs`);
// - one whose prefix already ran red, so that its red is read once and the step goes on to the whole tip;
// - one whose green is kept (`kept.rs`);
// - one whose prefix a wait holds (`waits.rs`): a dependent stands in it whose dependency's repair comes only after it. Such a
//   prefix would be cut short and end the step at every poll, and the whole tip, which holds the repair and waits on nothing,
//   would never run.
//
// The prefix still carries the changes handed in before the blocking one. Where one of those is red on its own, the red is placed
// or bisected as any snapshot's, each shorter prefix run with the fix applied uncommitted (`red.rs`, step 2a), so that no change
// is charged with the red only the fix cures.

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
                && !karo_lane::lane_log::ejected(&c, &lane)
                && red::inside(&spans, at).is_empty()
                && !ran_red(own, &c)
                && kept::standing(own, &c).is_none()
                && waits::first(common, tree, &c, &chain[..=at], &pool, &lane)
                    .is_ok_and(|w| w.is_none());
            taken.then_some((c, tasks))
        })
}
