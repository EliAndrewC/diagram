// THE CANDIDATE'S EARLIER REVERTS TAKEN AGAIN (464 T02, T10; 468 T110), split from `red.rs` at the 1,000-line bar (468 T176): the
// batch's earlier reverts of the candidate taken again as it is formed again at a tip ([`reform`], its calls decided by
// [`step::next`] since 491 T18, plan D1). A hold-out takes the batch's own reverts again by [`revert_alone`] (468 T176,
// `out::hold_out`). Since 477 T644 no landing batch reverts its change (`eject_revert`'s `develop_holds`: it is held out and fixed on
// top), so a `revert` line of the candidate's ref is an older batch's.

use std::path::Path;

use l7r_gate_land_base::branches::short;
use l7r_gate_land_carry::eject_revert::of_record;
use l7r_gate_land_carry::pick_copy;
use serde_json::Value;

use super::super::super::{git, Lane};
use super::{clean, head, holds, ref_of};
use crate::log;
use crate::run::seam::drive;

mod step;

use step::{Desc, Do, Outcome, Retake};

// `h`'s code taken out of `tree`'s HEAD by `git revert`, its record put back as HEAD has it, and committed: false where it cannot be.
pub(in crate::run) fn revert_alone(tree: &Path, id: &str, h: &str, why: &str) -> bool {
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
pub(in crate::run) fn reform(l: &Lane, id: &str, tree: &Path, d: &str) -> Result<(), String> {
    let all = log::read(l.common);
    let desc = read(tree, id, d, &all);
    drive(&desc, step::next, |a| act(l, (id, tree, d), a)).and_then(|made| made)
}

// THE READER: batch `id`'s `revert` lines of its ref among the lane's `all`, each with whether `d` holds its change, and whether its
// hold-outs took anything off the candidate.
fn read(tree: &Path, id: &str, d: &str, all: &[Value]) -> Desc {
    let name = ref_of(id);
    let line = |x: &Value| {
        let h = x["reverted"].as_str()?;
        let commits = x["commits"].as_array().map_or_else(
            || x["to"].as_str().into_iter().map(str::to_owned).collect(),
            |a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            },
        );
        Some(Retake {
            change: h.to_owned(),
            commits,
            held: holds(tree, d, h),
        })
    };
    let ours =
        |x: &&Value| x["batch"] == id && x["event"] == "revert" && x["branch"] == name.as_str();
    Desc {
        id: id.to_owned(),
        d: d.to_owned(),
        lines: all.iter().filter(ours).filter_map(line).collect(),
        held: !super::super::out::held_all(all, id).is_empty(),
    }
}

// THE ACTOR: one call, its outcome, over batch `id`'s candidate in `tree` formed at `d`; no `if` over the repository's state.
fn act(l: &Lane, (id, tree, d): (&str, &Path, &str), a: Do) -> Result<Outcome, String> {
    let name = ref_of(id);
    let ok = |dir: &Path, args: &[&str]| Outcome::Done(git(dir, args).0 == Some(0));
    Ok(match a {
        Do::Cut => {
            clean(tree);
            ok(tree, &["checkout", "-q", "--detach", d])
        }
        Do::Head => Outcome::Head(head(tree)),
        // a box HEAD already holds is not laid again where git's merge would append it (477 T186), as a hold-out's pick (477 T183)
        Do::Copy(c) => Outcome::Done(matches!(pick_copy(tree, &c), Ok(Some(_)))),
        Do::Back(at) => {
            clean(tree);
            ok(tree, &["checkout", "-q", "--detach", &at])
        }
        Do::Revert(h) => Outcome::Done(revert_alone(tree, id, &h, "taken again at the cut")),
        Do::Clean => {
            clean(tree);
            Outcome::Done(true)
        }
        Do::Delete => ok(l.common, &["update-ref", "-d", &name]),
        Do::Move => ok(l.common, &["update-ref", &name, &head(tree)]),
        Do::HoldAgain => Outcome::Done(super::super::out::hold_again(l, id, tree, None)?),
    })
}
