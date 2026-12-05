//! A HOLD ITS PUSH LANDED (461 T174): on 2026-11-28 ~23:20Z five pool trees stood held by tasks already on main and every handout
//! refused at the cap until the session released them by hand, and on 2026-11-29 10:37Z 462 T604's tree, its builder stopped short
//! and the work it filed carried by the session (`ba1d703d1c`), was again released by hand in the minute of that push. A hand-in
//! (`make builder-done`) releases its own tree; work that reaches `origin/main` by any other route - carried by the session and sent
//! by `scripts/sync-with-main.sh done` - released nothing.
//!
//! `pushed` (`l7r-gate builder-tree pushed`, run by `sync-with-main.sh done` after its push) NAMES each builder's tree whose work
//! `origin/main` now holds, one line a tree with the release to run once its builder has ended, and releases none; `make
//! builder-trees` ([`landed_line`]) names it the same way. A HELD TREE IS FREED ONLY BY ITS OWN BUILDER'S `make builder-done` OR BY
//! `make builder-tree-release` (468 T168): the pool cannot tell a running builder from one that stopped short, and at 05:08:00Z
//! 2026-12-05 lane-172's push released b2 (463 T150, repair r226) and b3 (463 T156, r227) from under their running builders - each
//! handout had re-applied a change `origin/main` already held, so the trees' work read as landed - b2 went to r228 four seconds
//! later, and both hand-ins were refused ("holds no pool tree"). A ticked task's tree is not freed either (468 T172): each handout
//! names it with the same release and leaves it held (`start.rs`'s `landed_held`), since a repair or `ALREADY_BUILT` builder can
//! still be working on a task the lane, a hand or a moot tick ticked under it. WHAT IS A
//! TREE'S WORK: its uncommitted paths and its commits since its last handout (`prewarm-base`, its own git directory). It is landed
//! when there is some, every such path's content is `origin/main`'s and every such commit is carried there by the carry's one rule
//! (`builder_done::held_by`: the author's time and subject). A tree with no work - just handed out, its builder still reading - is
//! never landed. `origin/main` unreadable: nothing is said or released (the easier route; the record silent).

use std::fmt::Write as _;

use l7r_gate_core::Reply;
use l7r_shared::builder_pool::{self, Tree};

use super::{git, held, text, tree_git_dir, Pool, BASE};
use crate::reply;

/// The revision landed work is judged against.
const MAIN: &str = "refs/remotes/origin/main";

/// `origin/main`'s commit in the clone, None where it cannot be read.
fn main_of(p: &Pool) -> Option<String> {
    let sha = text(&git(&p.clone, &["rev-parse", "-q", "--verify", MAIN]).1);
    (!sha.is_empty()).then_some(sha)
}

/// `tree`'s work is all in `target` and there is some (the module's doc).
fn landed_work(p: &Pool, tree: &Tree, target: &str) -> bool {
    if tree.free() || tree.reserved() || !tree.tree.is_dir() {
        return false;
    }
    let dirty = !text(&git(&tree.tree, &["status", "--porcelain", "-uall"]).1).is_empty();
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
        && crate::builder_done::held_by(&p.clone, target, &commits).len() == commits.len()
}

/// `l7r-gate builder-tree pushed`: each builder's tree whose work `origin/main` holds, named with its release and left held (468
/// T168), a line each; always exit 0 - the push it follows stands.
pub(super) fn pushed(p: &Pool) -> Reply {
    let Some(target) = main_of(p) else {
        return reply(String::new(), String::new(), 0);
    };
    let mut said = String::new();
    for t in builder_pool::read_all(&p.common)
        .iter()
        .filter(|t| landed_work(p, t, &target))
    {
        let _ = writeln!(
            said,
            "builder-tree: {} is held by {}, whose work origin/main now holds: left held - its builder's make builder-done frees it, or make builder-tree-release T={} F={} once that builder has ended",
            t.tree.display(),
            t.holder(),
            t.tasks.join(","),
            t.feature
        );
    }
    reply(String::new(), said, 0)
}

/// `make builder-trees`'s word on `t`: held past its work's landing on `origin/main`, with the release to run; empty otherwise.
pub(super) fn landed_line(p: &Pool, t: &Tree) -> String {
    match main_of(p) {
        Some(target) if landed_work(p, t, &target) => format!(
            "  LANDED - its work is on origin/main: make builder-tree-release T={} F={}",
            t.tasks.join(","),
            t.feature
        ),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests;
