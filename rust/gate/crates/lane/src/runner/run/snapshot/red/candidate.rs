// THE CANDIDATE'S EARLIER REVERTS TAKEN AGAIN (464 T02, T10; 468 T110), split from `red.rs` at the 1,000-line bar (468 T176): the
// batch's earlier reverts of the candidate ([`retake`]) and the candidate formed again at a tip ([`reform`]). A hold-out takes the
// batch's own reverts again by [`revert_alone`] (468 T176, `out::hold_out`). Since 477 T644 no landing batch reverts its change
// (`eject_revert`'s `develop_holds`: it is held out and fixed on top), so a `revert` line of the candidate's ref is an older batch's.

use std::path::Path;

use l7r_gate_land::land::branches::short;
use l7r_gate_land::land::eject_revert::of_record;
use l7r_gate_land::land::pick_copy;
use serde_json::Value;

use super::super::super::{git, Lane};
use super::{clean, head, holds, ref_of};
use crate::log;

// `c` picked onto `tree`'s HEAD by `land`'s `pick_copy` (477 T186): a box HEAD already holds is not laid again where git's merge
// would append it, as a hold-out's pick (477 T183). False where it stops, its stop left for the caller's `clean`.
fn copied(tree: &Path, c: &str) -> bool {
    matches!(pick_copy(tree, c), Ok(Some(_)))
}

// Each `revert` line of batch `id`'s ref among `lines`, in their order, taken again at `tree`'s HEAD where `d` holds its change -
// its `commits` picked (else its `to`), else the change reverted alone with its record put back: the changes taken out. An error
// where one cannot be (the ejected code would return).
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
        let picked = !commits.is_empty() && commits.iter().all(|c| copied(tree, c));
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

// `h`'s code taken out of `tree`'s HEAD by `git revert`, its record put back as HEAD has it, and committed: false where it cannot be.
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

// THE CANDIDATE FORMED AGAIN (464 T10; a hold's cut until 468 T176, now a fix-up's own red, the fix-up dropped): batch `id`'s ref
// formed again at `d` with what the batch already put on it - in the lane log's order, each `revert` line of the ref whose reverted
// change `d` holds (its `commits` picked, else that change reverted alone, its record put back), so a change ejected earlier in the
// batch stays out - and every change its hold-outs took off held out again (review f245, `out::hold_again`), so none lands past its
// hold. Nothing to take again or hold out: the ref deleted, the candidate formed at `d` as before. A pick that stops is undone; a
// revert that cannot be made at all is an error (the ejected code would return). The fix-up is not picked: its own red dropped it
// (461 T156), and since 468 T176 no other caller forms the candidate again here.
//
// # Errors
//
// `d` cannot be checked out, an ejected change's revert cannot be made at `d` or past the held changes, or the ref cannot be moved.
pub(in crate::runner::run) fn reform(
    l: &Lane,
    id: &str,
    tree: &Path,
    d: &str,
) -> Result<(), String> {
    let name = ref_of(id);
    clean(tree);
    if git(tree, &["checkout", "-q", "--detach", d]).0 != Some(0) {
        return Err(format!(
            "lane: batch {id}'s cut {} could not be checked out",
            short(d)
        ));
    }
    let all = log::read(l.common);
    let lines: Vec<Value> = all.iter().filter(|x| x["batch"] == id).cloned().collect();
    let out = retake(tree, id, d, &lines)?;
    let held = super::super::out::held_all(&all, id);
    if out.is_empty() && held.is_empty() {
        let _ = git(l.common, &["update-ref", "-d", &name]);
        return Ok(());
    }
    let to = head(tree);
    if git(l.common, &["update-ref", &name, &to]).0 != Some(0) {
        return Err(format!(
            "lane: {name} could not be moved to the cut's candidate"
        ));
    }
    super::super::out::hold_again(l, id, tree, None).map(|_| ())
}
