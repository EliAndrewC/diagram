// The batch's earlier reverts of the candidate, taken again as the candidate is formed again at a tip ([`reform`], its calls
// decided by [`step::next`]). A hold-out takes the batch's own reverts again by [`revert_alone`] (`out::hold_out`). A change that
// `develop` holds is held out and never reverted (`eject_revert`'s `develop_holds`), so no code writes such a `revert` line for a
// landing batch now. The lines are still read, for a batch whose log already holds them.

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
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.record_stays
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

// The candidate formed again without its fix-up, whose own red dropped it: batch `id`'s ref at `d`, with what the batch already put
// on it. Each `revert` line of the ref whose reverted change `d` holds is taken again, in the lane log's order (its `commits`
// picked, else that change reverted alone, its record put back), so a change ejected earlier in the batch stays out. Every change
// the batch's hold-outs took off is held out again (`out::hold_again`), so none lands past its hold. With nothing to take again or
// hold out, the ref is deleted and the candidate is `d` itself. A pick that stops is undone. A revert that cannot be made at all is
// an error, because the ejected code would return.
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
        // `pick_copy`, as for a hold-out's pick: git's own merge would append a second copy of a task's line that HEAD already
        // holds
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::run::bare::{bare, sha, ID};

    // Only this batch's reverts of its own ref are formed again, each by its `commits` or else its `to`.
    // Asserts RED_CHANGE_TAKEN_OFF_STAGING.built_on_leaves_too.
    #[test]
    fn the_reverts_read_are_the_batch_s_own_on_its_own_ref() {
        let b = bare("lane-candidate-read");
        let ours = ref_of(ID);
        let line = |event: &str, id: &str, branch: &str, by: &str| json!({"event": event, "batch": id, "branch": branch, "reverted": sha("e"), "to": by});
        let mut lines = vec![
            line("revert", ID, &ours, "r1"),
            line("revert", "lane-2", &ours, "r2"),
            line("eject", ID, &ours, "r3"),
            line("revert", ID, "staging", "r4"),
            line("revert", ID, &ours, "r5"),
        ];
        lines[4]["commits"] = json!(["c1", "c2"]);
        let d = read(&b.tree, ID, "d1", &lines);
        let by: Vec<Vec<String>> = d.lines.iter().map(|x| x.commits.clone()).collect();
        assert_eq!(by, [vec!["r1"], vec!["c1", "c2"]]);
        // no repository says the snapshot holds the change, and nothing was held out
        assert!(d.lines.iter().all(|x| !x.held) && !d.held);
    }
}
