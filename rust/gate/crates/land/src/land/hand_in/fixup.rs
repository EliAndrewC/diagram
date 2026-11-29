//! A BATCH'S FIX-UP HANDED IN (feature 461 T155; US4, FR-004 as amended 2026-11-28, the GM: "6 tasks landed, so let's fix all the
//! coverage issues all at once"): the end of the ONE builder a red batch is owed (the lane's `runner/run/fixup.rs`), briefed as
//! `fixup` for the lane's entry (`make builder-brief KIND=fixup REPAIR=r<n>`; the kind and the entry read from its brief's line of
//! the pool's log, never named by the builder) in a tree handed out AT `refs/l7r/batch/<id>`, the batch as carried.
//!
//! It is NOT a hand-in of the queue: its work is never applied onto `origin/main` (it is made on the batch as carried, and the
//! lane's next attempt carries the batch again and this commit on top), no done ref is written (the tasks' done refs are the
//! batch's own changes), and no `handed_in` line (the lane would batch it). What it does:
//!
//! 1. the entry must still be OPEN as the queue reads it (`l7r_shared::builder_queue::repairs::open`: unanswered, its batch
//!    `awaiting its fix-up`, the ref still at the `fixup` line's base), and the tree's HEAD that base - else refused, nothing done;
//! 2. the tree's own refusals (`Found::unfit`: an unfinished operation, an unmerged path, a conflict's markers, nothing to commit,
//!    a guard file with no `GUARD=`) - not the tasks' done commits not yet carried, which are the batch's and wait on the lane;
//! 3. AN ENGINE EDIT IS REFUSED ([`engine`]; 461 T168's simplest sound answer, 2026-11-28): a fix-up fixes coverage, lint and
//!    format in the batch's own tests and tooling. A change to engine code - the landing's own list of engine paths
//!    (`cohort::is_landing_engine`, `delta::is_engine`'s paths), less the `rust/` crates the claims walk never reads
//!    (`claims::walked`: the gate, the guard, the browser program, the embedder) - owes a claim or a review-gate declaration no
//!    fix-up builder answers, and the claims row it would leave names a file a change of the batch holds, ejecting that change
//!    for the fix-up's fault. It goes back as a repair. Its cost, accepted for now (T168 stays open for the fuller answer): a
//!    batch whose reds sit in an engine crate has a fix-up nobody can hand in, and nothing yet routes it back to a repair;
//! 4. THE FIRST PASS IS ASKED, as of every hand-in (FR-002; the plan review of 2026-11-28 blocked a fix-up that asked none):
//!    over the fix-up's own delta, the work staged against the `fixup` line's base, in the pass's delta-wide form
//!    (`Land::fixup_refusals`: the gates and the push's table; no task's rows - the tasks are the batch's, in a mixed batch
//!    `<feature>:<task>` tokens). A refusal says each reason and commits nothing, the work left in the tree unstaged;
//! 5. everything committed as ONE commit on the base, and the ref moved onto it by compare-and-swap, `git update-ref` given the new and
//!    the old value: exactly what the lane's `fixup::arrived` reads, one commit whose first parent is the base. A ref that moved
//!    meanwhile, or a commit git refuses, puts the work back uncommitted on the base;
//! 6. kept (`Found::fixed`): the `done` line naming the entry it answers, the tree released.
//!
//! THE RUNNER IS STARTED by the caller, as after every hand-in that exits 0 (`l7r_gate_lane::runner::on_hand_in`, the binary's
//! `land_or_hand_in`): `wake::dead` is quiet for a batch awaiting its fix-up, so nothing else would take the commit where no
//! runner lives, and a start's resume runs a batch whose commit arrived (`fixup::waits`).

use std::time::SystemTime;

use l7r_gate_core::Reply;
use l7r_gate_task::builder_done::Found;
use l7r_shared::builder_queue::repairs;

use super::super::unfinished::{git, git_dir};
use super::{io, lined, must, said, stepped, Asked, FirstPass, Hand};

/// The file of the tree's own git directory the commit's message is written to.
const MESSAGE: &str = "l7r-fixup-message";

/// Whether the tree's builder was briefed as a batch's fix-up.
pub(super) fn is(f: &Found) -> bool {
    f.kind().as_deref() == Some(repairs::FIXUP)
}

/// Whether `path` is engine code a fix-up may not edit (the module's doc, step 3).
fn engine(path: &str) -> bool {
    l7r_gate_cohort::cohort::is_landing_engine(path)
        && path
            .strip_prefix("rust/")
            .is_none_or(l7r_gate_claims::claims::walked)
}

/// The fix-up handed in (the module's doc), each step its own Phase line (462 T610: `ready`, `settle`, `first-pass`, `commit`, `swap`,
/// `keep`, as a queue hand-in's are named).
pub(super) fn handed(f: &Found, first: FirstPass) -> Result<Reply, String> {
    let tree = f.tree();
    let (at, again) = (tree.display(), f.command());
    let id = f.repair().unwrap_or_default();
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
        Ok(f.unfit().map_or(Ok(r), |why| Err(said(why, 2))))
    })?;
    let r = match ready {
        Ok(r) => r,
        Err(refusal) => return Ok(refusal),
    };
    let (base, short) = (r.base.as_str(), Hand::short(&r.base));
    let settled = lined(f, "settle", || {
        f.sweep();
        let message = git_dir(tree)?.join(MESSAGE);
        io(std::fs::write(&message, f.message()))?;
        must(tree, &["add", "-A"])?;
        let staged = must(tree, &["diff", "--cached", "--name-only", base, "--"])?;
        let edits: Vec<&str> = staged.lines().filter(|p| engine(p)).collect();
        if edits.is_empty() {
            return Ok(Ok(message));
        }
        must(tree, &["reset", "-q"])?;
        Ok(Err(said(format!("hand-in: refused - nothing committed: a fix-up fixes coverage, lint and format in the batch's own tests and tooling; an engine edit ({}) goes back as a repair - put each back as the batch has it (git -C {at} restore --source {base} -- <path>; a file of your own: remove it) and report the red as one a fix-up cannot fix, or, with other fixes left, run it again: {again}\n", edits.join(", ")), 2)))
    })?;
    let message = match settled {
        Ok(message) => message,
        Err(refusal) => return Ok(refusal),
    };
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
    let began = SystemTime::now();
    let mut kept = f.fixed(&sha, &r.at);
    stepped(f, "keep", began, kept.code);
    kept.stdout = format!(
        "hand-in: the batch's fix-up (repair {id}, batch {}) committed as ONE commit on the batch as carried, {short}\n{}",
        r.batch, kept.stdout
    );
    Ok(kept)
}
