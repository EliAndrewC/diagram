// A batch's fix-up handed in: the end of the one builder a red batch is owed (`rust/gate/crates/lane_batch/src/run/fixup.rs`),
// briefed as `fixup` for the lane's entry (`make builder-brief KIND=fixup REPAIR=r<n>`; the kind and the entry are read from its
// brief's line of the pool's log, never named by the builder) in a tree handed out at `refs/l7r/batch/<id>`, the batch as carried.
//
// It is not a hand-in of the queue. Its work is never applied onto `origin/main`, since it is made on the batch as carried and the
// lane's next attempt carries the batch again with this commit on top. No done ref is written, since the tasks' done refs are the
// batch's own changes, and no `handed_in` line, since the lane would batch it. What it does:
//
// 1. The entry must still be open as the queue reads it (`l7r_queue::builder_queue::repairs::open`: unanswered, its batch `awaiting
//    its fix-up`, the ref still at the `fixup` line's base), and the tree's HEAD that base; else refused, nothing done.
// 2. The tree's own refusals are asked (`Found::unfit`), and a green over each crate its code changes (`confirmed.rs`), but not whether the tasks' done commits are carried: those are the batch's
//    and wait on the lane. A message that claims a task closed is refused too ([`claims`]), and so is a hand-in while the batch's
//    gate can still show a red ([`later`]).
// 3. An engine edit is never refused by its path. A coverage gap in an engine crate is closed by a test there and a lint by an edit
//    of its code, so a fix-up refused by path could never be handed in. What such an edit owes - a claim, a declared review occasion
//    (an `Occasion:` line in `MSG`) - is asked by the batch's landing, the promotion.
// 4. The landing's first pass is not asked here: a hand-in tests nothing. The batch's next attempt opens with that pass, before its
//    gate, over the batch with this commit on top: the same history, coverage-exempt, gate and push-table checks, and more. A row
//    there that names a file of this commit is read by the lane as the fix-up's own and drops it, ejecting no change for its fault
//    (`fixup::own`). The one thing asked is which rule of a process decision a changed refusal or setting changes
//    (`process_exits.rs`), since the commit's message, which only this command has, may be its answer. A refusal says each reason and
//    commits nothing, the work left in the tree unstaged.
// 5. Everything is committed as one commit on the base, and the ref moved onto it by compare-and-swap, `git update-ref` given the
//    new and the old value: the lane's `fixup::arrived` takes exactly that, one commit whose first parent is the base. A ref that
//    moved meanwhile, or a commit git refuses, puts the work back uncommitted on the base.
// 6. It is kept: the `done` line naming the entry it answers (`Found::fixed_line`), then the tree released (`Found::fixed_end`).
//    Between them, at `hand-in-base` `staged`, the batch with its fix-up is merged into `staging` ([`merge`]), which alone can hold
//    the tree.
//
// A batch the lane ended as superseded is asked before step 1 ([`ended`]): its entry is closed, and its fix-up's work is committed
// and kept under the tasks' done refs for a carry, never refused and left uncommitted in the tree.
//
// The runner is started by the caller, as after every hand-in that ends handed in (`l7r_gate_lane_runner::runner::on_hand_in`), and
// also where this one exits [`OWED`] with its merge into `staging` left to the builder. `wake::dead` is quiet for a batch awaiting
// its fix-up, so where no runner lives nothing else would take the commit.

use std::time::SystemTime;

use l7r_base::builder_pool::Base;
use l7r_gate_core::Reply;
use l7r_gate_task_brief::builder_done::Found;
use l7r_gate_task_tree::builder_tree::stopped_merge::{self, Owed, OWED};
use l7r_lane::repair_type::Repair;
use l7r_queue::builder_queue::repairs;

use super::super::unfinished::{git, git_dir};
use super::{confirmed, io, lined, must, pass, said, staging, stepped, Asked, FirstPass, Hand};
use crate::Land;

mod claims;
mod later;
mod merge;

// The file of the tree's own git directory the commit's message is written to.
const MESSAGE: &str = "l7r-fixup-message";

// Whether the tree's builder was briefed as a batch's fix-up.
pub(super) fn is(f: &Found) -> bool {
    f.kind().as_deref() == Some(repairs::FIXUP)
}

// The first pass of a commit the lane makes itself, its lint head start (`rust/gate/crates/lane_batch/src/run/fixup/head.rs`): its
// fixes, uncommitted in `tree` over `base`, are asked the landing's first pass over their whole delta (`Land::fixup_refusals`);
// `feature` is the repair's filing feature and `message` the commit's. So a head start in an engine crate that the pass asks
// nothing of is taken whole as the fix-up. It is part of the promotion and no hand-in.
// Its tools are the tree's own ([`Land::own_tools`]), as the lane's landing in that tree runs them.
#[must_use]
pub fn lane_pass(tree: &std::path::Path, base: &str, feature: &str, message: &str) -> Vec<String> {
    let land = Land::own_tools(tree);
    pass(
        &land,
        &Asked {
            tree,
            base,
            feature,
            tasks: &[],
            note: message.lines().next().unwrap_or_default(),
            message,
            kind: repairs::FIXUP,
            staged: false,
        },
    )
}

// The work staged whole, engine code too (what it owes is the batch's landing's to rule, the module's doc, step 3), with its message
// written into the tree's git directory: that message's path.
fn settle(f: &Found) -> Result<std::path::PathBuf, String> {
    f.sweep();
    let message = git_dir(f.tree())?.join(MESSAGE);
    io(std::fs::write(&message, f.message()))?;
    staging::all(f.tree()).map(|()| message)
}

// The fix-up handed in (the module's doc), each step its own Phase line, named as a queue hand-in's are.
pub fn handed(f: &Found, base: Base, first: FirstPass) -> Result<Reply, String> {
    let tree = f.tree();
    let (at, again) = (tree.display(), f.command());
    let id = f.repair().unwrap_or_default();
    // handed in already, its merge into `staging` left to this builder: asked first, whatever became of its batch since
    if let Some(owed) = stopped_merge::of(tree).filter(|o| o.repair == id) {
        return merge::again(f, &owed);
    }
    // a batch the lane ended as superseded closed its entry, and its fix-up's work is kept for a carry, not refused
    if let Some(batch) = ended::superseded(f.common(), &id) {
        return ended::handed(f, &id, &batch);
    }
    let ready = lined(f, "ready", || {
        let open = repairs::open(f.common());
        let Some(r) = open
            .into_iter()
            .find(|r| r.kind == repairs::FIXUP && r.id == id)
        else {
            return Ok(Err(said(format!("hand-in: refused - nothing done: {at} was briefed as a batch's fix-up (repair {id}), and that entry is no longer open: answered already, its batch no longer awaiting its fix-up, or the batch's ref moved off its base (make lane says where the batch stands). The work is left in the tree uncommitted; make builder-tree-release T={} F={} frees it\n", f.tasks().join(","), f.feature()), 2)));
        };
        let head = must(tree, &["rev-parse", "HEAD"])?;
        if head != r.base {
            return Ok(Err(said(format!("hand-in: refused - nothing done: a fix-up is ONE commit on the batch as carried ({} at {}), made by this command, and {at}'s HEAD is {} - a commit made by hand stands there. Put its work back uncommitted on the base (git -C {at} reset -q --soft {}), then run it again: {again}\n", r.at, Hand::short(&r.base), Hand::short(&head), r.base), 2)));
        }
        if let Some(why) = f.unfit() {
            return Ok(Err(said(why, 2)));
        }
        // a fix-up ticks no task, so its message may claim none closed
        if let Some(why) = claims::refusal(&f.message(), &at.to_string(), &again) {
            return Ok(Err(said(why, 2)));
        }
        // its crates' own tests are confirmed, never run here
        if let Some(why) = confirmed::repair_refused(tree, None)? {
            return Ok(Err(said(why, 2)));
        }
        // a fix-up owed while its gate runs takes every red of that gate first
        let briefed = f.briefed();
        Ok(later::held(f.common(), &git_dir(tree)?, &r, briefed.as_deref())?.map_or(Ok(r), |why| {
            Err(said(format!("hand-in: refused - nothing done, the work left in {at} uncommitted: {why}: {again}\n"), 2))
        }))
    })?;
    let r = match ready {
        Ok(r) => r,
        Err(refusal) => return Ok(refusal),
    };
    let onto_staging = base == Base::Staged;
    let (base, short) = (r.base.as_str(), Hand::short(&r.base));
    // timed by `stepped`, not `lined`: the settle refuses nothing, so a refusal's arm would be a line no test reaches
    let began = SystemTime::now();
    let settled = settle(f);
    stepped(f, "settle", began, i32::from(settled.is_err()));
    let message = settled?;
    let subject = f.message();
    let began = SystemTime::now();
    let reasons = first(&Asked {
        tree,
        base,
        feature: f.feature(),
        tasks: f.tasks(),
        note: subject.lines().next().unwrap_or_default(),
        message: &subject,
        kind: repairs::FIXUP,
        staged: false,
    });
    stepped(f, "first-pass", began, i32::from(!reasons.is_empty()));
    if !reasons.is_empty() {
        must(tree, &["reset", "-q"])?;
        return Ok(said(format!("hand-in: refused by the first pass - nothing committed, {} still at the batch's base {short}, the work left in {at} uncommitted; answer each, then run it again ({again}):\n  {}\n", r.at, reasons.join("\n  ")), 2));
    }
    let made = lined(f, "commit", || {
        let (rc, out) = git(tree, &["commit", "-q", "-F", &message.to_string_lossy()])?;
        if rc != 0 {
            must(tree, &["reset", "-q"])?;
            return Ok(Err(said(format!("hand-in: git commit failed in {at} - nothing committed, nothing left staged, the tree still held:\n{}\n", out.trim()), 1)));
        }
        must(tree, &["rev-parse", "HEAD"]).map(Ok)
    })?;
    let sha = match made {
        Ok(sha) => sha,
        Err(refusal) => return Ok(refusal),
    };
    let swapped = lined(f, "swap", || {
        let (rc, out) = git(tree, &["update-ref", &r.at, &sha, base])?;
        if rc == 0 {
            return Ok(Ok(()));
        }
        // the commit is left unreferenced, its work back in the tree uncommitted on the base
        must(tree, &["reset", "-q", "--soft", base])?;
        Ok(Err(said(format!("hand-in: refused - nothing handed in: {} could not be moved from the batch's base {short} onto the fix-up's commit - it moved meanwhile, or git refused it ({}); the work is back in {at} uncommitted on the base. make lane says where the batch stands; then run it again: {again}\n", r.at, out.trim()), 2)))
    })?;
    if let Err(refusal) = swapped {
        return Ok(refusal);
    }
    let mut kept = kept(f, &r, &sha, onto_staging)?;
    if kept.code == OWED {
        return Ok(kept);
    }
    kept.stdout = format!(
        "hand-in: the batch's fix-up (repair {id}, batch {}) committed as ONE commit on the batch as carried, {short}\n{}",
        r.batch, kept.stdout
    );
    Ok(kept)
}

// The fix-up `sha`, the batch's already, kept (the module's doc, 6): its line, its merge into `staging` where `merged`, its tree's end.
fn kept(f: &Found, r: &Repair, sha: &str, merged: bool) -> Result<Reply, String> {
    let owed = Owed {
        repair: r.id.clone(),
        batch: r.batch.clone(),
        commit: sha.to_owned(),
    };
    // the mark first: a run cut short between the two is finished by the same command
    if merged {
        stopped_merge::mark(f.tree(), &owed)?;
    }
    f.fixed_line(sha);
    if merged {
        return merge::first(f, &owed);
    }
    let began = SystemTime::now();
    let kept = f.fixed_end(sha, &r.at);
    stepped(f, "keep", began, kept.code);
    Ok(kept)
}

pub mod ended;
