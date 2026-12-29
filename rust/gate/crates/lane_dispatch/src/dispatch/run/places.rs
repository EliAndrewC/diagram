// THE BUILDERS' PLACES TAKEN, AS THE RUNNER COUNTS THEM. The handout leaves a tree held idle out of the count
// (`karo_queue::handout::idle`), since its builder has ended and may wait hours for an answer. But a stopped builder's task that the
// runner is to brief again ([`super::stopped`]) needs its place: with it left out, a new task would take the place while the stopped one
// waits for its turn, for room in memory or for the pause to lift, and the count would be one past the recorded one once it went on.

use std::path::Path;

use karo_lane::lane_wake::Reading;
use karo_queue::builder_queue::held_at;
use karo_queue::handout::idle::stopped::Stopped;
use karo_text::builder_pool::Tree;

use super::stopped;

// The builders' trees of `trees` that are taken where they reach the builder count `builders`, else 0, as `held_at` reads it. The stopped
// ones the runner is to brief again are added only where the others alone do not reach it.
#[must_use]
pub fn taken(read: &Reading, trees: &[Tree], builders: usize) -> usize {
    let held = trees.iter().filter(|t| !t.free() && !t.light()).count();
    if held < builders {
        return 0;
    }
    if let Some(n) = held_at(read, trees, builders) {
        return n;
    }
    let mut due = stopped::due(read.common());
    due.retain(|s| !apart(s));
    let rest = without(trees, &due);
    held_at(read, &rest, builders.saturating_sub(due.len())).map_or(0, |n| n + due.len())
}

// How many of the builders' places are filled: the trees at work, and the stopped ones the runner is to brief again.
pub(super) fn filled(read: &Reading, trees: &[Tree]) -> usize {
    let mut due = stopped::due(read.common());
    due.retain(|s| !apart(s));
    karo_queue::builder_queue::at_work(read, &without(trees, &due)) + due.len()
}

// Whether the first of the stopped builders `rest` has a place at the recorded count, those of `beside` being started
// now. The ones after it are counted out: they have no builder yet, and each asks for itself once those before it are started.
pub(super) fn has(common: &Path, rest: &[Stopped], beside: &[Stopped]) -> bool {
    if rest.first().is_none_or(apart) {
        return true;
    }
    let trees = without(&karo_text::builder_pool::read(common), rest);
    // one being started may still read as idle: its place is taken off the count instead
    let trees = without(&trees, beside);
    let started = beside.iter().filter(|s| !apart(s)).count();
    let builders = karo_queue::builder_queue::builders(Some(&crate::git::pool_tree(common)));
    held_at(
        &Reading::new(common.to_path_buf()),
        &trees,
        builders.saturating_sub(started),
    )
    .is_none()
}

// Whether `s` stands outside the builders' count: a repair, or a light builder's tree.
fn apart(s: &Stopped) -> bool {
    s.brief["repair"].is_string() || s.tree.light()
}

// `trees` less those of `stopped`.
fn without(trees: &[Tree], stopped: &[Stopped]) -> Vec<Tree> {
    let theirs = |t: &&Tree| !stopped.iter().any(|s| s.tree.tree == t.tree);
    trees.iter().filter(theirs).cloned().collect()
}
