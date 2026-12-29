// THE TASK A MAKE LEFT OUT: `builder-tree left-out <T> <F> <SPECIFY_FEATURE>`, asked by the root Makefile where a target that is about the tree's own
// task is run with no T= or no F=. It answers from the pool's registry what the tree it runs in is held for: `<feature> <task,...>`
// on standard output, which make takes as F and T, and on standard error the line that says which task was taken. Asked `feature` in
// the task's place, for a target that takes F= alone, it answers the feature.
//
// A task given with no feature is read in the tree's own, whether or not it is one of the hold: a builder reads the sections of other tasks of
// its feature. But not where the caller's exported feature is another, nor in a standalone task's tree, whose feature has no `T<n>`.
//
// It answers nothing, with exit 0, where the registry settles nothing: a free tree, a tool's tree (the coordinator's among them), a
// directory of no pool tree, and an F= given that is not the tree's. The target's own refusal then stands.

use std::path::Path;

use karo_text::builder_pool;
use karo_text::names::STANDALONE;

use super::{feature_key, places, reply, task_list, Reply};

// The word for a target that takes no T=.
pub const FEATURE_ALONE: &str = "feature";

// PROCESS: BUILDER_TREES_FROM_POOL.task_left_out
#[must_use]
pub fn left_out(cwd: &Path, tasks: &str, feature: &str, exported: &str) -> Reply {
    let nothing = || reply(String::new(), String::new(), 0);
    let Ok((common, top)) = places(cwd) else {
        return nothing();
    };
    let held = builder_pool::read(&common)
        .into_iter()
        .find(|t| t.tree == top && !t.free());
    let Some(held) = held else {
        return nothing();
    };
    let alone = tasks == FEATURE_ALONE;
    let named = task_list(if alone { "" } else { tasks });
    let of_tree = |f: &str| f.is_empty() || feature_key(f) == feature_key(&held.feature);
    let own = of_tree(feature)
        && (named.iter().all(|t| held.tasks.contains(t))
            || (of_tree(exported) && held.feature != STANDALONE));
    if !own {
        return nothing();
    }
    let ids = if alone {
        String::new()
    } else if named.is_empty() {
        held.tasks.join(",")
    } else {
        named.join(",")
    };
    // only what was taken is said: never a task the caller named
    let took = if alone || !named.is_empty() {
        format!("F={}", held.feature)
    } else {
        format!("T={ids} F={}", held.feature)
    };
    reply(
        format!("{} {ids}\n", held.feature),
        format!("make: took {took}, what this tree is held for\n"),
        0,
    )
}
