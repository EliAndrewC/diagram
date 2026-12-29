// The trees that this project files by a command of its own, the pages trees, by `make file-pages`: the verb `own-tree`, asked in a tree's
// top by the filing (`rust/gate/crates/land_filing/src/file_staged/own_tree.rs`).
// PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.queue_files_at_end
//
// The page-session runner runs the filing in its tree once its queue's last session has ended (the `filed` of
// `rust/gate/crates/pages/src/runner/work.rs`), since no session runs there then, while a hand filing could move the checkout under a
// running one, and because the end needs nobody to remember it. `make file-pages` runs it by hand, from anywhere, once the queue has ended,
// as after a filing that stopped and was merged by hand.
//
// It never runs under a running queue. The runner marks its queue running in the tree's own git directory from its start to its end
// (`karo_maps_shared::page_queue`), and the tree is held while the mark names a live runner. The queue's own filing at its end is let
// through: it carries the runner's pid as `L7R_PAGE_QUEUE_END`.

use std::path::Path;

use karo_maps_shared::page_queue::{running, END_VAR};
use karo_text::builder_pool::pages_role;
use karo_text::layout::{common_git_dir, Layout};
use serde_json::json;

// Whether `top` is one of the pages role's trees of the layout its common directory reads. Several queues run at once, in `pages`,
// `pages2` and `pages3`, and each one's end files its own tree.
fn is_pages_tree(top: &Path) -> bool {
    let Some(role) = pages_role(top) else {
        return false;
    };
    let role = Layout::from_common(&common_git_dir(top)).role_tree(&role);
    let real = |p: &Path| std::fs::canonicalize(p).ok();
    real(&role).is_some_and(|r| real(top) == Some(r))
}

// The answer for the tree whose top is `top`: JSON, or nothing where it is no pages tree.
pub fn said(top: &Path) -> Result<String, String> {
    let end = std::env::var(END_VAR).ok();
    Ok(answer(top, Path::new("/proc"), end.as_deref()))
}

// [`said`] with the processes read from `proc` and the queue's own filing named by `end`, its runner's pid.
fn answer(top: &Path, proc: &Path, end: Option<&str>) -> String {
    if !is_pages_tree(top) {
        return String::new();
    }
    // PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.running_queue_held
    // a running queue's tree is filed only by the queue's own filing at its end, which names its pid
    let queue = running(top, proc).filter(|q| end != Some(q.pid.to_string().as_str()));
    let held = queue.map(|q| format!("the pages tree's page-session queue is running (pid {}, its run log {}) and a filing would move its checkout under it; its end files the tree itself - make file-pages once the queue has ended (ALL DONE in its run log)", q.pid, q.run_log));
    // PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.own_door
    let by_hand = format!("{} is the pages tree: its page-session queue's end files its commits onto staging (477 T88), never a hand filing that would move its checkout under a running session; once its queue has ended (ALL DONE in its run log), make file-pages runs that door again", top.display());
    let own = json!({"name": "the pages tree", "command": "make file-pages", "by_hand": by_hand, "held": held});
    own.to_string()
}

#[cfg(test)]
mod tests;
