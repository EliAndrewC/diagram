// A BATCH'S FIX-UP HANDED IN (feature 461 T155; US4, FR-004 as amended 2026-11-28, the GM: "6 tasks landed, so let's fix all the
// coverage issues all at once"): the end of the ONE builder a red batch is owed (the lane's `lane_batch/src/run/fixup.rs`), briefed as
// `fixup` for the lane's entry (`make builder-brief KIND=fixup REPAIR=r<n>`; the kind and the entry read from its brief's line of
// the pool's log, never named by the builder) in a tree handed out AT `refs/l7r/batch/<id>`, the batch as carried.
//
// It is NOT a hand-in of the queue: its work is never applied onto `origin/main` (it is made on the batch as carried, and the
// lane's next attempt carries the batch again and this commit on top), no done ref is written (the tasks' done refs are the
// batch's own changes), and no `handed_in` line (the lane would batch it). What it does:
//
// 1. the entry must still be OPEN as the queue reads it (`l7r_queue::builder_queue::repairs::open`: unanswered, its batch
//    `awaiting its fix-up`, the ref still at the `fixup` line's base), and the tree's HEAD that base - else refused, nothing done;
// 2. the tree's own refusals (`Found::unfit`: an unfinished operation, an unmerged path, a conflict's markers, nothing to commit,
//    a guard file with no `GUARD=`) - not the tasks' done commits not yet carried, which are the batch's and wait on the lane;
// 3. AN ENGINE EDIT IS RULED ON BY THE FIRST PASS, never refused by its path (461 T168): a coverage gap in an engine crate is
//    closed by a test there, a lint by an edit of its code, and what such an edit owes - a claim (`claims-gate.sh`: a new unit, a
//    claimed item's code changed), a review-gate declaration (drawing or placement code moved; answered by an `Occasion:` line
//    in `MSG`, which the gates are told as the commit's pending message, 461 T194) - is what the first pass's gates already ask
//    over the fix-up's own delta (step 4). A refusal there is the builder's to report verbatim (an owed claim's round is
//    the session's); a row that still reaches the batch's landing (a round in flight at the hand-in) is read by the lane as the
//    fix-up's own and drops it (the lane's `lane_batch/src/run/fixup.rs`), never ejecting a change for its fault. WHY not refused by path,
//    as T155 first did: every engine coverage gap then had a fix-up nobody could hand in;
// 4. THE FIRST PASS IS ASKED, as of every hand-in (FR-002; the plan review of 2026-11-28 blocked a fix-up that asked none):
//    over the fix-up's own delta, the work staged against the `fixup` line's base, in the pass's delta-wide form
//    (`Land::fixup_refusals`: the gates and the push's table; no task's rows - the tasks are the batch's, in a mixed batch
//    `<feature>:<task>` tokens). A refusal says each reason and commits nothing, the work left in the tree unstaged;
// 5. everything committed as ONE commit on the base, and the ref moved onto it by compare-and-swap, `git update-ref` given the new and
//    the old value: exactly what the lane's `fixup::arrived` reads, one commit whose first parent is the base. A ref that moved
//    meanwhile, or a commit git refuses, puts the work back uncommitted on the base;
// 6. kept (`Found::fixed_line`, `Found::fixed_end`): the `done` line naming the entry it answers, the tree released - between them,
//    at `hand-in-base` `staged`, the batch with its fix-up merged into `staging` ([`merge`], 497 T48), which alone can hold the tree.
//
// A BATCH THE LANE ENDED AS SUPERSEDED (468 T39, [`ended`]) is asked before step 1: its entry is closed, and its fix-up's work is
// committed and kept under the tasks' done refs for a carry, the tree released - never refused and left uncommitted in the tree.
//
// THE RUNNER IS STARTED by the caller, as after every hand-in that exits 0 (`l7r_gate_lane_runner::runner::on_hand_in`, the binary's
// `land_or_hand_in`): `wake::dead` is quiet for a batch awaiting its fix-up, so nothing else would take the commit where no
// runner lives, and a start's resume runs a batch whose commit arrived (`fixup::waits`).

use std::time::SystemTime;

use l7r_base::builder_pool::Base;
use l7r_gate_core::Reply;
use l7r_gate_task_brief::builder_done::Found;
use l7r_gate_task_tree::builder_tree::stopped_merge::{self, Owed, OWED};
use l7r_lane::repair_type::Repair;
use l7r_queue::builder_queue::repairs;

use super::super::unfinished::{git, git_dir};
use super::{io, lined, must, pass, said, stepped, Asked, FirstPass, Hand};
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

// THE FIRST PASS OF A COMMIT THE LANE MAKES ITSELF (468 T209): the lane's lint head start (the lane's `lane_batch/src/run/fixup/head.rs`),
// its fixes uncommitted in `tree` over `base`, asked what step 4 asks of a fix-up's hand-in - the delta-wide part, `feature` the
// repair's filing feature, `message` the commit's - so that an engine crate's head start the pass asks nothing of is taken whole as
// the fix-up, as a builder's hand-in of the same fixes would be. Its tools are the tree's own (`scripts/` and its own build, no
// tool pin inherited: [`Land::own_tools`], 477 T85), as the lane's landing in that tree runs them. Each reason, as [`super::pass`]
// says it; none where it is clear.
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

// The work staged whole, engine code too (what it owes is the first pass's to rule, the module's doc, step 3), with its message
// written into the tree's git directory: that message's path.
fn settle(f: &Found) -> Result<std::path::PathBuf, String> {
    f.sweep();
    let message = git_dir(f.tree())?.join(MESSAGE);
    io(std::fs::write(&message, f.message()))?;
    must(f.tree(), &["add", "-A"]).map(|_| message)
}

// The fix-up handed in (the module's doc), each step its own Phase line (462 T610: `ready`, `settle`, `first-pass`, `commit`, `swap`,
// `keep`, as a queue hand-in's are named).
pub fn handed(f: &Found, base: Base, first: FirstPass) -> Result<Reply, String> {
    let tree = f.tree();
    let (at, again) = (tree.display(), f.command());
    let id = f.repair().unwrap_or_default();
    // 497 T48: handed in already, its merge into `staging` left to this builder - asked first, whatever became of its batch since
    if let Some(owed) = stopped_merge::of(tree).filter(|o| o.repair == id) {
        return merge::again(f, &owed);
    }
    // 468 T39: a batch the lane ended as superseded closed its entry, and its fix-up's work is kept for a carry, not refused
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
        // a fix-up ticks no task, so its message claims none closed (468 T154, [`claims`])
        if let Some(why) = claims::refusal(&f.message(), &at.to_string(), &again) {
            return Ok(Err(said(why, 2)));
        }
        // a fix-up owed while its gate runs takes every red of that gate first (468 T28, [`later`])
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
    // timed by `stepped`, not `lined`: since 461 T168 the settle refuses nothing, so a refusal's arm would be a line no test reaches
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
    // the records a clear first pass wrote into the tree go into the commit with the work
    let made = lined(f, "commit", || {
        must(tree, &["add", "-A"])?;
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
