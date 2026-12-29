// A held tree whose work has reached `develop`, or main where there is no `develop` (`karo_os::work_base`). A hand-in (`make builder-done`) releases its own tree, but work that lands by
// any other route - carried by the session, say, and sent by `scripts/sync-with-main.sh done` - releases nothing, and trees held
// so can fill the pool until every handout is refused.
//
// `pushed` (`karo-gate builder-tree pushed`, run by `sync-with-main.sh done` after its push) names each such builder's tree, one
// line a tree, with the release to run once its builder has ended. `make builder-trees` ([`landed_line`]) names it the same way.
// Neither releases it: a held tree is freed only by its own builder's `make builder-done` or by `make builder-tree-release`,
// because the pool cannot tell a running builder from one that stopped short. A repair's handout, for one, applies again a change
// `develop` may already hold, so its tree reads as landed while its builder works. A ticked task's tree is left held for the
// same reason (`start.rs`'s `landed_held`).
//
// A tree's work is its uncommitted paths and its commits since its last handout (`prewarm-base`, in its own git directory). It
// has landed when there is some, every such path's content is `develop`'s, and `develop` carries every such commit by the
// carry's one rule (`held_by`: the author's time and subject). So a tree with no work yet, just handed out and its builder still
// reading, does not read as landed. Where that branch cannot be read, nothing is said.

use std::fmt::Write as _;

use karo_gate_core::Reply;
use karo_os::work_base;
use karo_text::builder_pool::{self, Tree};

use super::{git, held, text, tree_git_dir, Pool, BASE};
use crate::reply;

// The branch landed work is judged against, as it is named, and its commit in the clone; None where it cannot be read.
fn landed_on(p: &Pool) -> Option<(&'static str, String)> {
    let branch = work_base::of(&p.clone);
    let sha = text(&git(&p.clone, &["rev-parse", "-q", "--verify", branch]).1);
    (!sha.is_empty()).then(|| (work_base::word(branch), sha))
}

// `tree`'s work is all in `target` and there is some (the module's doc).
fn landed_work(p: &Pool, tree: &Tree, target: &str) -> bool {
    if tree.free() || tree.reserved() || !tree.tree.is_dir() {
        return false;
    }
    let dirty = !text(&git(&tree.tree, &["status", "--porcelain"]).1).is_empty();
    // no git directory named: no base to read, so its work cannot be told landed
    let Ok(dir) = tree_git_dir(&tree.tree) else {
        return false;
    };
    let base = std::fs::read_to_string(dir.join(BASE)).unwrap_or_default();
    // no base kept: `..HEAD`, HEAD's own range, which holds no commit
    let range = format!("{}..HEAD", base.trim());
    let commits: Vec<String> = text(&git(&tree.tree, &["rev-list", &range]).1)
        .lines()
        .map(str::to_owned)
        .collect();
    (dirty || !commits.is_empty())
        && held(&tree.tree, target).is_empty()
        && karo_gate_task_base::held::held_by(&p.clone, target, &commits).len() == commits.len()
}

// `karo-gate builder-tree pushed`: each builder's tree whose work that branch holds, a line each, named with its release and
// left held. The exit is always 0, since the push it follows stands.
pub(super) fn pushed(p: &Pool) -> Reply {
    let Some((branch, target)) = landed_on(p) else {
        return reply(String::new(), String::new(), 0);
    };
    let mut said = String::new();
    for t in builder_pool::read_all(&p.common)
        .iter()
        .filter(|t| landed_work(p, t, &target))
    {
        let _ = writeln!(
            said,
            "builder-tree: {} is held by {}, whose work {branch} now holds: left held - its builder's make builder-done frees it, or make builder-tree-release T={} F={} once that builder has ended",
            t.tree.display(),
            t.holder(),
            t.tasks.join(","),
            t.feature
        );
    }
    reply(String::new(), said, 0)
}

// `make builder-trees`'s word on `t`: held past its work's landing, with the release to run; empty otherwise.
pub(super) fn landed_line(p: &Pool, t: &Tree) -> String {
    match landed_on(p) {
        Some((branch, target)) if landed_work(p, t, &target) => format!(
            "  LANDED - its work is on {branch}: make builder-tree-release T={} F={}",
            t.tasks.join(","),
            t.feature
        ),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests;
