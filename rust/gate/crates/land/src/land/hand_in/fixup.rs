//! A BATCH'S FIX-UP HANDED IN (feature 461 T155; US4, FR-004 as amended 2026-11-28, the GM: "6 tasks landed, so let's fix all the
//! coverage issues all at once"): the end of the ONE builder a red batch is owed (the lane's `runner/run/fixup.rs`), briefed as
//! `fixup` for the lane's entry (`make builder-brief KIND=fixup REPAIR=r<n>`; the kind and the entry read from its brief's line of
//! the pool's log, never named by the builder) in a tree handed out AT `refs/l7r/batch/<id>`, the batch as carried.
//!
//! It is NOT a hand-in of the queue, and none of a hand-in's steps is its own: its work is never applied onto `origin/main` (it is
//! made on the batch as carried, and the lane's next attempt carries the batch again and this commit on top), no first pass is
//! asked (it writes no plan section and ticks nothing; the batch's own `make land` gates it with the batch), no done ref is
//! written (the tasks' done refs are the batch's own changes), and no `handed_in` line (the lane would batch it). What it does:
//!
//! 1. the entry must still be OPEN as the queue reads it (`l7r_shared::builder_queue::repairs::open`: unanswered, its batch
//!    `awaiting its fix-up`, the ref still at the `fixup` line's base), and the tree's HEAD that base - else refused, nothing done;
//! 2. the tree's own refusals (`Found::unfit`: an unfinished operation, an unmerged path, a conflict's markers, nothing to commit,
//!    a guard file with no `GUARD=`) - not the tasks' done commits not yet carried, which are the batch's and wait on the lane;
//! 3. everything committed as ONE commit on the base, and the ref moved onto it by compare-and-swap, `git update-ref` given the new and
//!    the old value: exactly what the lane's `fixup::arrived` reads, one commit whose first parent is the base. A ref that moved
//!    meanwhile, or a commit git refuses, puts the work back uncommitted on the base;
//! 4. kept (`Found::fixed`): the `done` line naming the entry it answers, the tree released.
//!
//! THE RUNNER IS STARTED by the caller, as after every hand-in that exits 0 (`l7r_gate_lane::runner::on_hand_in`, the binary's
//! `land_or_hand_in`): `wake::dead` is quiet for a batch awaiting its fix-up, so nothing else would take the commit where no
//! runner lives, and a start's resume runs a batch whose commit arrived (`fixup::waits`).

use l7r_gate_core::Reply;
use l7r_gate_task::builder_done::Found;
use l7r_shared::builder_queue::repairs;

use super::super::unfinished::{git, git_dir};
use super::{io, must, said, Hand};

/// The file of the tree's own git directory the commit's message is written to.
const MESSAGE: &str = "l7r-fixup-message";

/// Whether the tree's builder was briefed as a batch's fix-up.
pub(super) fn is(f: &Found) -> bool {
    f.kind().as_deref() == Some(repairs::FIXUP)
}

/// The fix-up handed in (the module's doc).
pub(super) fn handed(f: &Found) -> Result<Reply, String> {
    let tree = f.tree();
    let (at, again) = (tree.display(), f.command());
    let id = f.repair().unwrap_or_default();
    let open = repairs::open(f.common());
    let Some(r) = open.iter().find(|r| r.kind == repairs::FIXUP && r.id == id) else {
        return Ok(said(format!("hand-in: refused - nothing done: {at} was briefed as a batch's fix-up (repair {id}), and that entry is no longer open: answered already, its batch no longer awaiting its fix-up, or the batch's ref moved off its base (make lane says where the batch stands). The work is left in the tree uncommitted; make builder-tree-release T={} F={} frees it\n", f.tasks().join(","), f.feature()), 2));
    };
    let (base, short) = (r.base.as_str(), Hand::short(&r.base));
    let head = must(tree, &["rev-parse", "HEAD"])?;
    if head != base {
        return Ok(said(format!("hand-in: refused - nothing done: a fix-up is ONE commit on the batch as carried ({} at {short}), made by this command, and {at}'s HEAD is {} - a commit made by hand stands there. Put its work back uncommitted on the base (git -C {at} reset -q --soft {base}), then run it again: {again}\n", r.at, Hand::short(&head)), 2));
    }
    if let Some(why) = f.unfit() {
        return Ok(said(why, 2));
    }
    f.sweep();
    let message = git_dir(tree)?.join(MESSAGE);
    io(std::fs::write(&message, f.message()))?;
    must(tree, &["add", "-A"])?;
    let (rc, out) = git(tree, &["commit", "-q", "-F", &message.to_string_lossy()])?;
    if rc != 0 {
        must(tree, &["reset", "-q"])?;
        return Ok(said(format!("hand-in: git commit failed in {at} - nothing committed, nothing left staged, the tree still held:\n{}\n", out.trim()), 1));
    }
    let sha = must(tree, &["rev-parse", "HEAD"])?;
    let (rc, out) = git(tree, &["update-ref", &r.at, &sha, base])?;
    if rc != 0 {
        // the commit is left unreferenced, its work back in the tree uncommitted on the base
        must(tree, &["reset", "-q", "--soft", base])?;
        return Ok(said(format!("hand-in: refused - nothing handed in: {} could not be moved from the batch's base {short} onto the fix-up's commit - it moved meanwhile, or git refused it ({}); the work is back in {at} uncommitted on the base. make lane says where the batch stands; then run it again: {again}\n", r.at, out.trim()), 2));
    }
    let mut kept = f.fixed(&sha, &r.at);
    kept.stdout = format!(
        "hand-in: the batch's fix-up (repair {id}, batch {}) committed as ONE commit on the batch as carried, {short}\n{}",
        r.batch, kept.stdout
    );
    Ok(kept)
}
