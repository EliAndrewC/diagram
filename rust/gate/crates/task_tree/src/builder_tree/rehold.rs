// A tree freed by hand is held again by its own tasks as it stands. If one is freed while its builder is still working there
// ([`super::occupied`]), its builder must get it back at once: an ordinary handout could be refused, for the builder count or the
// process slots, though this builder is already running, and would move the tree under them.
//
// So the hold is put back where the last line on the pool's log about who holds the free tree is a hand release (`hand-release`,
// [`super::occupied::HAND_RELEASE`]) that names the taking tasks, and the tree still carries work: changes uncommitted, or a
// process standing in it. None of a handout's refusals is asked, the tree is not moved, or brought to a base, and its
// recorded start and base are restored from that line. A tree clean and empty takes the ordinary handout.

use std::fmt::Write as _;
use std::path::Path;

use l7r_base::builder_pool::{self, Tree};
use l7r_gate_core::Reply;
use serde_json::Value;

use super::occupied::{standing, HAND_RELEASE};
use super::{git, note, reply, save, text, Env, Pool, LOG};

// The events of the pool's log that settle who last held a tree.
const HOLDS: [&str; 4] = ["take", "make", "release", HAND_RELEASE];

// The hand-release line of the free tree `t`, where it is the tree's last hold event and names `holder`.
fn last_hand_release(common: &Path, t: &Tree, holder: &str) -> Option<Value> {
    let log = std::fs::read_to_string(common.join(LOG)).unwrap_or_default();
    let tree = t.tree.display().to_string();
    let last = log
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["tree"] == tree.as_str() && HOLDS.iter().any(|e| v["event"] == *e))
        .next_back()?;
    (last["event"] == HAND_RELEASE && last["detail"] == holder).then_some(last)
}

// Whether `tree` still carries a builder's work: changes uncommitted, or a process standing in it.
fn carries(tree: &Path, env: &Env) -> bool {
    !text(&git(tree, &["status", "--porcelain"]).1).is_empty()
        || !standing(&env.proc, tree).is_empty()
}

// The tree `trees` holds for `tasks` of `feature` again, where one was freed from them by hand and still carries work: its
// registry entry and start put back and said; none where no tree is so.
// PROCESS: BUILDER_TREES_FROM_POOL.freed_work_held_again
pub(super) fn rehold(
    p: &Pool,
    trees: &mut [Tree],
    tasks: &[String],
    feature: &str,
    env: &Env,
) -> Option<Reply> {
    let holder = Tree {
        tree: std::path::PathBuf::new(),
        feature: feature.to_owned(),
        tasks: tasks.to_vec(),
        since: String::new(),
    }
    .holder();
    let (i, line) = trees.iter().enumerate().find_map(|(i, t)| {
        let free = t.free() && !t.reserved() && t.tree.is_dir();
        let line = free.then(|| last_hand_release(&p.common, t, &holder))??;
        carries(&t.tree, env).then_some((i, line))
    })?;
    feature.clone_into(&mut trees[i].feature);
    trees[i].tasks = tasks.to_vec();
    trees[i].since.clone_from(&env.now);
    let tree = trees[i].tree.clone();
    let mut said = save(p, trees);
    note(p, env, "rehold", &tree, &holder);
    let start = line["start"].as_str().unwrap_or_default();
    let base = line["base"].as_str().unwrap_or_default();
    if !start.is_empty() {
        let started = builder_pool::Started {
            start: start.to_owned(),
            base: base.to_owned(),
        };
        let _ = builder_pool::set_started(&p.common, &tree, &started);
        if start != "origin" {
            git(
                &p.clone,
                &["update-ref", &builder_pool::base_ref(feature, tasks), base],
            );
        }
    }
    let _ = writeln!(
        said,
        "builder-tree: {} is held again by {holder}, as its hand release left it (it still carries its builder's work): not moved, no memory or builder-count gate, its start {} restored",
        tree.display(),
        if start.is_empty() { "unrecorded, none" } else { start }
    );
    said.push_str(&crate::go::go(&p.common, tasks, feature));
    Some(reply(format!("{}\n", tree.display()), said, 0))
}
