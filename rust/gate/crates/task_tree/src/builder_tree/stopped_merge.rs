// A fix-up's merge into `staging` that its builder still owes. The hand-in (`land_hand_in/src/hand_in/fixup/merge.rs`) moves the
// batch's ref onto the fix-up first, then merges it into `staging`; a conflict no rule resolves stays in the tree for the builder
// who wrote the fix. While the merge is owed, a mark of one line stands in the tree's own git directory: the repair, its batch
// and the fix-up's commit. It is read:
//
// - by `make builder-done` (`builder_done/found.rs`), so that the same command finishes the merge: the fix-up's `done` line is
//   written already, and the tree would else be refused as handed in;
// - by every release ([`put_back`]), which undoes a merge left standing and removes the mark, so that no later holder meets
//   either. Where the builder has ended there, the merge is left to the taking of main that follows the batch's landing;
// - by the watchdog's test of a clean tree (`lane_watch/src/watchdog/heal.rs`): a merge git can make again is no builder's work;
// - by the handout of the batch's next fix-up ([`super::rehand`]), which is never given a tree that stands in that merge, nor
//   made to wait on it: where the merge's builder is at work, the tree stays with them under a hold of its own name ([`apart`]).

use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_text::builder_pool::{self, Tree};
use serde_json::json;

use super::{base, git, lock, log_line, refused, save, tree_git_dir, Env, Pool};

// The mark's file in the tree's git directory.
const MARK: &str = "karo-fixup-merge";

// The exit of a fix-up's hand-in whose merge is owed: the fix-up is the batch's, so the lane's runner is started on it too.
// PROCESS: NONE
pub const OWED: i32 = 4;

// Whether a hand-in that ended with `code` put work in the lane. A fix-up whose merge into `staging` its builder still owes has: it
// belongs to its batch already.
#[must_use]
pub fn in_lane(code: i32) -> bool {
    code == 0 || code == OWED
}

// The merge owed: the repair, the batch it answers and the fix-up's commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owed {
    pub repair: String,
    pub batch: String,
    pub commit: String,
}

fn file(tree: &Path, name: &str) -> Option<PathBuf> {
    tree_git_dir(tree).ok().map(|dir| dir.join(name))
}

// The mark of `tree`, none where no merge is owed there.
#[must_use]
pub fn of(tree: &Path) -> Option<Owed> {
    let text = std::fs::read_to_string(file(tree, MARK)?).ok()?;
    let mut words = text.split_whitespace().map(str::to_owned);
    Some(Owed {
        repair: words.next()?,
        batch: words.next()?,
        commit: words.next()?,
    })
}

// `owed` marked in `tree`.
//
// # Errors
//
// The file that could not be written.
pub fn mark(tree: &Path, owed: &Owed) -> Result<(), String> {
    let line = format!("{} {} {}\n", owed.repair, owed.batch, owed.commit);
    crate::write_file(&tree_git_dir(tree)?.join(MARK), line.as_bytes())
}

// Whether `tree` stands in a marked merge, git's `MERGE_HEAD` there.
#[must_use]
pub fn stands(tree: &Path) -> bool {
    of(tree).is_some() && file(tree, "MERGE_HEAD").is_some_and(|f| f.exists())
}

// `tree`'s release: a marked merge that stands undone, the mark removed.
pub(super) fn put_back(tree: &Path) {
    if stands(tree) {
        git(tree, &["reset", "-q", "--hard"]);
    }
    if let Some(mark) = file(tree, MARK) {
        let _ = std::fs::remove_file(mark);
    }
}

// The holder's task word of a tree left to fix-up `repair`'s builder for its merge.
fn hold(repair: &str) -> String {
    format!("{repair}-merge")
}

// `t`, held by a fix-up's tasks, left to that fix-up's builder for the merge `owed` under [`hold`]'s name, so that the batch's next
// fix-up takes another tree; what could not be saved, "" where nothing. The log's `brief` line names its repair, by which the
// watchdog frees it once that builder is gone (`heal.rs`'s `repair_of`).
pub(super) fn apart(p: &Pool, t: &Tree, owed: &Owed, env: &Env) -> String {
    let _turn = lock(&p.common, env.lock_tries);
    let mut trees = builder_pool::read_all(&p.common);
    for held in trees.iter_mut().filter(|h| h.tree == t.tree) {
        base::unbase(p, &held.feature, &held.tasks);
        held.tasks = vec![hold(&owed.repair)];
        held.since.clone_from(&env.now);
        log_line(
            p,
            &json!({"utc": env.now, "event": "brief", "tree": held.tree, "detail": held.holder(), "kind": "fixup", "repair": owed.repair}),
        );
    }
    save(p, &trees)
}

// Why `make builder-done` for `tasks` of `feature`, run in `top`, hands nothing in: `top` was left to its builder ([`apart`]), and
// those tasks hold the batch's next fix-up's tree, another builder's work; none elsewhere.
#[must_use]
pub fn moved_on(top: &Path, trees: &[Tree], (tasks, feature): (&[String], &str)) -> Option<Reply> {
    let t = trees.iter().find(|t| t.tree == top)?;
    let owed = of(top).filter(|o| t.tasks == [hold(&o.repair)])?;
    (!super::holds(t, tasks, feature)).then(|| refused(format!("builder-done: refused - nothing done, and NOTHING IS OWED: fix-up {} is batch {}'s, and that batch's next fix-up is under way in another tree, so the merge into staging is left to the taking of main. Write your report and end (497 T48)\n", owed.repair, owed.batch)))
}

// The release at the end of a fix-up's hand-in from `tree`: its own hold's, whose name may have changed under it ([`apart`]) -
// never the tree the batch's next fix-up then holds by the same `tasks`.
#[must_use]
pub fn release(p: &Pool, tree: &Path, (tasks, feature): (&[String], &str), env: &Env) -> Reply {
    let own = of(tree).map(|o| vec![hold(&o.repair)]).filter(|own| {
        let trees = builder_pool::read_all(&p.common);
        trees.iter().any(|t| t.tree == tree && t.tasks == *own)
    });
    super::release(p, own.as_deref().unwrap_or(tasks), feature, env)
}
