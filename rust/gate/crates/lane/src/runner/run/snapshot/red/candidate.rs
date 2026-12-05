//! THE EJECTED CHANGE TAKEN OUT OF THE CANDIDATE (464 T02, T10; 468 T110), split from `red.rs` at the 1,000-line bar (468 T176): the
//! ejection's commits picked onto the candidate, else the change reverted alone, else the candidate rebuilt from the snapshot
//! ([`onto_candidate`]); the batch's earlier reverts and its fix-up taken again ([`retake`], [`repick`]); and the candidate formed
//! again at a tip ([`reform`]). A hold-out takes the batch's own reverts again by [`revert_alone`] (468 T176, `out::hold_out`).

use std::path::Path;

use l7r_gate_land::land::branches::short;
use l7r_gate_land::land::eject_revert::of_record;
use serde_json::Value;

use super::super::super::{git, HandIn, Lane};
use super::{clean, head, holds, hunks, ref_of, rev_list, Snap};
use crate::log;

/// The commits `made` on `staging` by the ejection (its revert, then each change it carried back) picked onto the candidate's ref,
/// else `h` reverted there alone with its record put back: the candidate's revert commit (the first new one) and every commit it
/// gained (a cut takes them again, [`reform`]), the ref moved forward.
///
/// REBUILT FROM THE SNAPSHOT where neither applies on the candidate (468 T110): the candidate formed again at the snapshot `s.d` -
/// the batch's own earlier reverts taken again ([`retake`]), `h` taken out as above, then the fix-up's commit picked again
/// ([`repick`]; one that cannot be committed even hunk by hunk dropped, the third value true, for the run to record, 464 T21) -
/// and the ref moved there. WHY: lane-124's fix-up r175 (ee42b338c8) rewrote 475 T05's own lines for the review's
/// finding f174, so on the candidate neither T05's revert on `staging` nor `git revert` of T05 applied, and the batch ended with
/// landed [] - 14 green changes and 47 minutes of fix-up dropped. Only the commits taking `h` out are `gained` (the fix-up's pick is
/// no ejection's: a cut picks it again itself). `spent` (review f193): an earlier ejection of the same reading dropped the fix-up, its
/// code-1 line not yet written, so it is not picked again - else the candidate held the fix-up the log records dropped.
pub(super) fn onto_candidate(
    l: &Lane,
    s: &Snap,
    h: &HandIn,
    made: &[String],
    revert: &str,
    spent: bool,
) -> Result<(String, Vec<String>, bool), String> {
    let tree = s.tree;
    let name = ref_of(s.id);
    let cand = git(tree, &["rev-parse", "--verify", "-q", &name])
        .1
        .trim()
        .to_owned();
    if cand.is_empty() {
        return Err(format!("{name} names no commit"));
    }
    let checkout = |at: &str| git(tree, &["checkout", "-q", "--detach", at]).0 == Some(0);
    if !checkout(&cand) {
        return Err(format!("{name} could not be checked out"));
    }
    let (mut base, mut upto, mut dropped) = (cand.clone(), None, false);
    if !take_out(s, h, made, revert)? {
        // THE FIX-UP IS THE BATCH'S BY THE LOG, NOT BY ANCESTRY (lane-127's review f187): a cut or an earlier rebuild re-picks it as a
        // new commit, so the candidate never holds the `fixed` line's sha; `Fix::read` already gives none once a code-1 line dropped it
        let fix = (!spent)
            .then(|| super::super::super::fixup::Fix::read(l, s.id).commit)
            .flatten();
        let lines: Vec<Value> = log::read(l.common)
            .into_iter()
            .filter(|x| x["batch"] == s.id)
            .collect();
        let out = checkout(s.d)
            .then(|| retake(tree, s.id, s.d, &lines).ok())
            .flatten();
        base = head(tree);
        let taken = match out {
            Some(_) if take_out(s, h, made, revert)? => {
                upto = Some(head(tree));
                // one that cannot be committed even hunk by hunk is dropped, the run's to record (464 T21, as [`reform`]'s)
                dropped = fix.as_deref().is_some_and(|c| !repick(tree, c));
                true
            }
            _ => false,
        };
        if !taken {
            clean(tree);
            let _ = checkout(&cand);
            return Err(format!(
                "neither {}'s commits nor a revert of {} apply, on the candidate or formed again at the snapshot {}",
                short(revert),
                short(&h.commit),
                short(s.d)
            ));
        }
    }
    let to = head(tree);
    let span = format!("{base}..{}", upto.as_deref().unwrap_or(&to));
    let gained = rev_list(tree, &["--first-parent", "--reverse", &span]);
    if git(tree, &["update-ref", &name, &to, &cand]).0 != Some(0) {
        return Err(format!("{name} moved while it was reverted"));
    }
    // never empty past the move (its commit is new), so `to` stands in only as the type asks (464 T42: no closure left unreached)
    let first = gained.first().cloned().unwrap_or(to);
    Ok((first, gained, dropped))
}

/// `h` taken out of `s.tree`'s HEAD: the commits `made` picked, else `h` reverted alone with its record put back and committed. False,
/// the tree back at HEAD, where neither applies.
fn take_out(s: &Snap, h: &HandIn, made: &[String], revert: &str) -> Result<bool, String> {
    let tree = s.tree;
    let at = head(tree);
    if made
        .iter()
        .all(|c| git(tree, &["cherry-pick", "--allow-empty", c]).0 == Some(0))
    {
        return Ok(true);
    }
    clean(tree);
    let _ = git(tree, &["checkout", "-q", "--detach", &at]);
    if git(tree, &["revert", "--no-commit", &h.commit]).0 != Some(0) {
        clean(tree);
        let _ = git(tree, &["checkout", "-q", "--detach", &at]);
        return Ok(false);
    }
    let staged = git(tree, &["diff", "--cached", "--name-only"]).1;
    for p in staged.lines().filter(|p| of_record(p)) {
        let _ = git(tree, &["checkout", "HEAD", "--", p]);
    }
    let msg = format!(
        "lane: batch {} - {} {} ejected from the candidate (on staging by {})",
        s.id,
        h.feature,
        h.tasks.join(" "),
        short(revert)
    );
    if git(tree, &["commit", "-q", "--allow-empty", "-m", &msg]).0 != Some(0) {
        clean(tree);
        let _ = git(tree, &["checkout", "-q", "--detach", &at]);
        return Err("the candidate's revert could not be committed".to_owned());
    }
    Ok(true)
}

/// Each `revert` line of batch `id`'s ref among `lines`, in their order, taken again at `tree`'s HEAD where `d` holds its change -
/// its `commits` picked (else its `to`), else the change reverted alone with its record put back: the changes taken out. An error
/// where one cannot be (the ejected code would return).
fn retake(tree: &Path, id: &str, d: &str, lines: &[Value]) -> Result<Vec<String>, String> {
    let name = ref_of(id);
    let mut out = Vec::new();
    for x in lines
        .iter()
        .filter(|x| x["event"] == "revert" && x["branch"] == name.as_str())
    {
        let Some(h) = x["reverted"].as_str().filter(|h| holds(tree, d, h)) else {
            continue;
        };
        let at = head(tree);
        let commits: Vec<&str> = x["commits"].as_array().map_or_else(
            || x["to"].as_str().into_iter().collect(),
            |a| a.iter().filter_map(Value::as_str).collect(),
        );
        let picked = !commits.is_empty()
            && commits
                .iter()
                .all(|c| git(tree, &["cherry-pick", "--allow-empty", c]).0 == Some(0));
        if !picked {
            clean(tree);
            let _ = git(tree, &["checkout", "-q", "--detach", &at]);
            if !revert_alone(tree, id, h, "taken again at the cut") {
                clean(tree);
                return Err(format!(
                    "lane: batch {id}'s ejection of {} cannot be made again at its cut {}",
                    short(h),
                    short(d)
                ));
            }
        }
        out.push(h.to_owned());
    }
    Ok(out)
}

/// THE FIX-UP PICKED AGAIN onto `tree`'s HEAD (468 T110), each hunk that applies (468 T119, [`hunks`]): its edits of code that has
/// left the candidate - lane-124's r175 rewrote 475 T05's lines for the review's finding f174, lane-125's r177 the lines of the
/// changes a hold cut off - taken as HEAD has them, and the rest of its work (r175's lint over 37 crates, r177's in six) still
/// rides. False, the tree back at HEAD, where it cannot be committed or, taken hunk by hunk, does not compile (468 T124, lane-127's
/// r181: the fix-up dropped, code 1, never a red the bisection places on a change or main).
pub(super) fn repick(tree: &Path, fix: &str) -> bool {
    hunks::carry(tree, fix)
}

/// `h`'s code taken out of `tree`'s HEAD by `git revert`, its record put back as HEAD has it, and committed: false where it cannot be.
pub(in crate::runner::run) fn revert_alone(tree: &Path, id: &str, h: &str, why: &str) -> bool {
    if git(tree, &["revert", "--no-commit", h]).0 != Some(0) {
        return false;
    }
    let staged = git(tree, &["diff", "--cached", "--name-only"]).1;
    for p in staged.lines().filter(|p| of_record(p)) {
        let _ = git(tree, &["checkout", "HEAD", "--", p]);
    }
    let msg = format!(
        "lane: batch {id} - {} ejected from the candidate ({why})",
        short(h)
    );
    git(tree, &["commit", "-q", "--allow-empty", "-m", &msg]).0 == Some(0)
}

/// THE CANDIDATE FORMED AGAIN (464 T10; a hold's cut until 468 T176, now a fix-up's own red): batch `id`'s ref formed again at `d`
/// with what the batch already put on it - in the
/// lane log's order, each `revert` line of the ref whose reverted change `d` holds (its `commits` picked, else that change reverted
/// alone, its record put back) and the fix-up's commit `fix` at its `fixup` line - so a change ejected earlier in the batch stays out,
/// and the one pass stays fixed. Nothing to take again: the ref deleted, the cut formed at `d` as before. A pick that stops is
/// undone; a revert that cannot be made at all is an error (the ejected code would return); the fix-up rides with each hunk that
/// applies (468 T119, [`repick`]), and one that cannot be committed even so is dropped, its red the next gate's to read (the batch's one fix-up spent): true where it was (464 T21: the run records the drop, and
/// voids the tier review's `fixed` line of it, 464 T28, so a review red is read again too).
///
/// # Errors
///
/// `d` cannot be checked out, an ejected change's revert cannot be made at `d`, or the ref cannot be moved.
pub(in crate::runner::run) fn reform(
    l: &Lane,
    id: &str,
    tree: &Path,
    d: &str,
    fix: Option<&str>,
) -> Result<bool, String> {
    let name = ref_of(id);
    clean(tree);
    if git(tree, &["checkout", "-q", "--detach", d]).0 != Some(0) {
        return Err(format!(
            "lane: batch {id}'s cut {} could not be checked out",
            short(d)
        ));
    }
    let lines: Vec<Value> = log::read(l.common)
        .into_iter()
        .filter(|x| x["batch"] == id)
        .collect();
    // the batch's reverts first, then its fix-up (468 T110): a fix-up that mended a change ejected after it stops only on that change's
    // files, which [`repick`] takes as the revert left them - picked in the log's order it came first and the revert then stopped
    let out = retake(tree, id, d, &lines)?;
    let (mut took, mut dropped) = (!out.is_empty(), false);
    // the fix-up's one commit, where the batch has a `fixup` line: a re-owed fix-up writes more (468 T40, `fixup::late`)
    if let Some(c) = fix.filter(|_| {
        lines
            .iter()
            .any(|x| x["event"] == super::super::super::fixup::KIND)
    }) {
        if repick(tree, c) {
            took = true;
        } else {
            dropped = true;
        }
    }
    if !took {
        let _ = git(l.common, &["update-ref", "-d", &name]);
        return Ok(dropped);
    }
    let to = head(tree);
    if git(l.common, &["update-ref", &name, &to]).0 != Some(0) {
        return Err(format!(
            "lane: {name} could not be moved to the cut's candidate"
        ));
    }
    Ok(dropped)
}
