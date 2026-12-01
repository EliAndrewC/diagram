//! A HOLD ITS PUSH LANDED (461 T174): on 2026-11-28 ~23:20Z five pool trees stood held by tasks already on main and every handout
//! refused at the cap until the session released them by hand, and on 2026-11-29 10:37Z 462 T604's tree, its builder stopped short
//! and the work it filed carried by the session (`ba1d703d1c`), was again released by hand in the minute of that push. A hand-in
//! (`make builder-done`) releases its own tree; work that reaches `origin/main` by any other route - carried by the session and sent
//! by `scripts/sync-with-main.sh done` - released nothing.
//!
//! `pushed` (`l7r-gate builder-tree pushed`, run by `sync-with-main.sh done` after its push) releases each builder's tree whose work
//! `origin/main` now holds, one line a tree; `make builder-trees` ([`landed_line`]) names a held tree whose work it holds. WHAT IS A
//! TREE'S WORK: its uncommitted paths and its commits since its last handout (`prewarm-base`, its own git directory). It is landed
//! when there is some, every such path's content is `origin/main`'s and every such commit is carried there by the carry's one rule
//! (`builder_done::held_by`: the author's time and subject). A tree with no work - just handed out, its builder still reading - is
//! never landed. `origin/main` unreadable: nothing is said or released (the easier route; the record silent).

use std::fmt::Write as _;

use l7r_gate_core::Reply;
use l7r_shared::builder_pool::{self, Tree};

use super::{git, held, release, text, tree_git_dir, Env, Pool, BASE};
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

/// `l7r-gate builder-tree pushed`: each builder's tree whose work `origin/main` holds, released, a line each; always exit 0 - the
/// push it follows stands.
pub(super) fn pushed(p: &Pool, env: &Env) -> Reply {
    let Some(target) = main_of(p) else {
        return reply(String::new(), String::new(), 0);
    };
    let landed: Vec<Tree> = builder_pool::read_all(&p.common)
        .into_iter()
        .filter(|t| landed_work(p, t, &target))
        .collect();
    let mut said = String::new();
    for t in landed {
        let _ = writeln!(
            said,
            "builder-tree: {} was held by {}, whose work this push landed on origin/main: released",
            t.tree.display(),
            t.holder()
        );
        let r = release(p, &t.tasks, &t.feature, env);
        said.push_str(&r.stdout);
        said.push_str(&r.stderr);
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
