// A hold that holds its changes out. A hold in the first pass (`attribute::Refusal::Held`, of whatever kind) does not cut the batch
// at its first held change, which would hold back every change after it in develop's chain. The batch is formed again without the
// held changes and those built on them, and the rest run in it.
//
// The candidate is made again from the chain's own commit before the first held change, brought onto `origin/main` as any candidate
// is (`red::onto_main`). What comes before a held change cannot be built on it, so it stays as it is, takings of main and all. Were
// it picked onto main instead, a filing that main already holds as a copy of its own would stop its pick and be read as built on
// the held change. Only where that part of the chain does not merge clean with main is every commit past main picked onto main.
//
// From there each first-parent commit of the batch's ref but the held ones is picked in chain order (`pick_copy`, which keeps the
// author's time and subject, by which `builder_done::held_by` and the landing's own carry read a landed change as one main holds).
//
// - A commit whose pick stops without the held changes is built on them: the pick is aborted and the commit is held out too. This
//   reads "built on" by git, as a change resting on a held one's lines. A commit that touches a path a held change added, or a path
//   under a directory it made, is built on it too, though git's pick goes through ([`rests`]).
// - A merge is picked as what it changes against its first parent. That is nothing for a taking of main; for a filing merged onto
//   `staging` it is the filing, which no other commit of the chain holds. A merge that brings a held change leaves with it.
// - The batch's own commits are never read as built on. Its fix-up is taken hunk by hunk where its pick stops
//   (`red::hunks::carry_leaving`), and at once, never picked whole, where it touches what a held change made; those paths are left
//   out. One that cannot be taken is dropped and its review voided. A revert of an earlier ejection, which only a batch of an older
//   log has, is picked like any commit; where its pick stops, it is passed by if its change left with the held ones, else made
//   again by `git revert`.
//
// Nothing is reverted for a hold, on the candidate or on `staging`. The held changes stay on `staging` and `develop` with their
// done refs, and the taking of main after the push merges the landed copies onto them, so that the next snapshot's batch forms with
// the held changes alone.
//
// The batch's `held-out` line names the held changes, those built on them and the candidate's new tip, and pairs each commit picked
// with its copy (`picked`). The batch's end says which changes it landed without ([`said`]). [`origin_of`] follows a copy back
// through every hold-out of the batch to the commit it was picked from. A copy's sha is named by no hand-in, so without it a red
// after a hold-out could not be bisected over the changes, nor its failing copy ejected.
//
// An ejected change is held out the same way (`red::eject_twice`): `develop` holds it, so nothing of it is reverted, and its repair
// fixes it on top of `staging`.

use std::path::Path;

use serde_json::{json, Value};

use karo_gate_land_base::branches::short;

use super::super::{git, named, HandIn, Lane};
use super::red::ref_of;
use crate::run::seam::drive;

pub(in crate::run) mod rests;
mod step;
// the hold-out's line and what it took off are `karo_gate_lane_batch`'s, whose run reads them too
pub(in crate::run) use crate::run::snapshot_base::{held_all, origin_of, HELD_OUT};

use step::{Desc, Do, Link, Outcome, Stopped};

// What a hold-out came to: the changes built on the held ones, in chain order, and whether the batch's fix-up could not be taken
// again even hunk by hunk (`dropped`: the run records it and voids its review).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct HeldOut {
    pub built_on: Vec<String>,
    pub dropped: bool,
}

// The candidate of batch `id` in `tree` made again on `origin/main` without the `held` commits and those built on them, its ref
// moved there and the `held-out` line written. The batch's own commits, its fix-up `fix` and its reverts of earlier ejections
// ([`reverted_by`]), are never read as built on.
//
// # Errors
//
// A revert of the batch's that cannot be made again (the ejected code would return), a ref git will not move, or a line that could not be written.
pub fn hold_out(
    l: &Lane,
    id: &str,
    tree: &Path,
    held: &[String],
    fix: Option<&str>,
) -> Result<HeldOut, String> {
    let name = ref_of(id);
    let tip = git(l.common, &["rev-parse", "--verify", "-q", &name]).1;
    let tip = tip.trim();
    let chain = git(
        tree,
        &[
            "rev-list",
            "--first-parent",
            "--reverse",
            &format!("origin/main..{tip}"),
        ],
    )
    .1;
    let _ = git(tree, &["reset", "-q", "--hard"]);
    let _ = git(tree, &["checkout", "-q", "--detach", "origin/main"]);
    // a copy that an earlier hold-out of the batch picked is held, and named built on, as the change it was picked from
    let lines = crate::log::read(l.common);
    // a change on paths a held change made is built on it though its pick would go through; the batch's own fix-up and reverts are
    // not
    let made = rests::made_by(tree, held);
    let is_fix = |c: &str| fix.is_some_and(|f| same(tree, c, f));
    let own = |c: &str| is_fix(c) || reverted_by(&lines, id, tree, c).is_some();
    // the fix-up's paths on what the held changes made, left out when it is taken
    let left = fix
        .map(|f| rests::under(tree, f, &made))
        .unwrap_or_default();
    let link = |c: &str| {
        let from = origin_of(&lines, id, c);
        Link {
            sha: c.to_owned(),
            held: held.contains(&from)
                || brings(tree, c, held)
                || (!own(c) && rests::rests_on(tree, c, &made)),
            bare: !left.is_empty() && is_fix(c),
            from,
        }
    };
    let mut links: Vec<Link> = chain.lines().map(link).collect();
    let desc = Desc {
        chain: links.split_off(start(tree, &links)),
        held: held.to_vec(),
    };
    let on = On {
        id,
        tree,
        lines: &lines,
        fix,
        left: &left,
    };
    let made = drive(&desc, step::next, |a| Ok(act(&on, a)))?.map_err(|change| {
        super::red::clean(tree);
        format!(
            "lane: batch {id}'s ejection of {} cannot be made again past its held changes",
            short(&change)
        )
    })?;
    let candidate = head(tree);
    super::ref_moved(l, id, &candidate)?;
    l.append(
        HELD_OUT,
        &json!({"batch": id, "held": held, "built_on": made.out.built_on, "picked": made.picked, "candidate": candidate, "at": (l.now)()}),
    )?;
    Ok(made.out)
}

// Whether commit `c` of the chain is a merge that brings one of `held` by its second parent.
fn brings(tree: &Path, c: &str, held: &[String]) -> bool {
    // a commit with one parent has no `^2`, so nothing is listed
    let brought = git(tree, &["rev-list", &format!("{c}^1..{c}^2")]);
    brought_held((brought.0, &brought.1), held)
}

// Whether `rev-list`'s answer, its exit and the commits it listed, names one of `held`.
fn brought_held((code, listed): (Option<i32>, &str), held: &[String]) -> bool {
    code == Some(0) && listed.lines().any(|b| held.iter().any(|h| h == b))
}

// The index in `links` of the first commit to be picked, `tree` (at `origin/main`) brought to where its pick goes. It is the first
// held link's, on the commit before it brought onto main. It is the chain's first, on main, where no commit comes before the held
// one, none is held, or what comes before does not merge clean with main.
fn start(tree: &Path, links: &[Link]) -> usize {
    let first = first_pick(links, &|sha| super::red::onto_main(tree, sha));
    if first == 0 {
        let _ = git(tree, &["checkout", "-q", "--detach", "origin/main"]);
    }
    first
}

// [`start`]'s index. `onto` brings the tree at a commit onto main and says whether it could.
fn first_pick(links: &[Link], onto: &dyn Fn(&str) -> bool) -> usize {
    let first = links.iter().position(|c| c.held).unwrap_or_default();
    if first > 0 && onto(&links[first - 1].sha) {
        return first;
    }
    0
}

fn head(tree: &Path) -> String {
    git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned()
}

// What [`act`] acts on: the batch, its tree, the lines of the lane's log, its fix-up and the paths left out when the fix-up is
// taken.
struct On<'a> {
    id: &'a str,
    tree: &'a Path,
    lines: &'a [Value],
    fix: Option<&'a str>,
    left: &'a [String],
}

// One call and its outcome. It decides nothing of its own: which call comes next is [`step::next`]'s.
fn act(on: &On, a: Do) -> Outcome {
    let tree = on.tree;
    match a {
        // `pick_copy` and not git's own pick, which would append again a task's box that main already holds
        Do::Pick(c) => {
            if let Ok(Some(_)) = karo_gate_land_carry::pick_copy(tree, &c) {
                Outcome::Picked(head(tree))
            } else {
                let _ = git(tree, &["cherry-pick", "--abort"]);
                let _ = git(tree, &["reset", "-q", "--hard"]);
                Outcome::Stopped(whose(on, &c))
            }
        }
        Do::Hunks(c) => {
            let carried = super::red::hunks::carry_leaving(tree, &c, on.left);
            Outcome::Hunks(carried.then(|| head(tree)))
        }
        Do::Revert(change) => Outcome::Reverted(super::red::revert_alone(
            tree,
            on.id,
            &change,
            "taken again at a hold-out",
        )),
    }
}

// Whose commit `c` is, its pick having stopped: the batch's fix-up (or a copy of it), its revert of an ejection, or a change.
fn whose(on: &On, c: &str) -> Stopped {
    if on.fix.is_some_and(|f| same(on.tree, c, f)) {
        return Stopped::Fix;
    }
    reverted_by(on.lines, on.id, on.tree, c).map_or(Stopped::Change, Stopped::Revert)
}

// Whether commits `a` and `b` are one commit or a pick of it: the same author, author time and subject (`git cherry-pick` and the
// hunk carry's `commit -C` keep them).
fn same(tree: &Path, a: &str, b: &str) -> bool {
    same_by(a, b, &|c| {
        git(tree, &["show", "-s", "--format=%an%x00%ae%x00%at%x00%s", c]).1
    })
}

// [`same`] on each commit's author, author time and subject as `of` reads them, read only where the shas differ.
fn same_by(a: &str, b: &str, of: &dyn Fn(&str) -> String) -> bool {
    a == b || of(a) == of(b)
}

// The change batch `id`'s commit `c` (or a pick of it) reverted on the candidate: the `reverted` of the batch's `revert` line among
// `lines` whose `commits` (else `to`) name it.
fn reverted_by(lines: &[Value], id: &str, tree: &Path, c: &str) -> Option<String> {
    reverted_by_as(lines, id, c, &|a, b| same(tree, a, b))
}

// [`reverted_by`], `same` saying whether two commits are one.
fn reverted_by_as(
    lines: &[Value],
    id: &str,
    c: &str,
    same: &dyn Fn(&str, &str) -> bool,
) -> Option<String> {
    let name = ref_of(id);
    lines
        .iter()
        .filter(|x| x["event"] == "revert" && x["batch"] == id && x["branch"] == name.as_str())
        .find(|x| {
            x["commits"].as_array().map_or_else(
                || x["to"].as_str().is_some_and(|t| same(c, t)),
                |a| a.iter().filter_map(Value::as_str).any(|t| same(c, t)),
            )
        })
        .and_then(|x| x["reverted"].as_str())
        .map(str::to_owned)
}

// The hold kept on a candidate formed again at the snapshot. A rebuild from `d`, after a red of a fix-up's own (`red::reform`),
// brings back every change the batch held out, and they would land past their hold. So each is held out again ([`hold_out`] over
// [`held_all`]). True where the fix-up `fix` could not be taken again; nothing is done where the batch held nothing out.
//
// # Errors
//
// As [`hold_out`].
pub(in crate::run) fn hold_again(
    l: &Lane,
    id: &str,
    tree: &Path,
    fix: Option<&str>,
) -> Result<bool, String> {
    let held = held_all(&crate::log::read(l.common), id);
    if held.is_empty() {
        return Ok(false);
    }
    hold_out(l, id, tree, &held, fix).map(|made| made.dropped)
}

// The batch's line where a hold-out let it run past `held`: `rows` and `land` the hold's rows and commands, `attempt` the attempt
// file that refused them, `landed` whether anything of the batch did.
pub(in crate::run) fn said(
    (id, landed): (&str, bool),
    held: &[HandIn],
    rows: &[String],
    land: &str,
    attempt: &str,
) -> String {
    let set: Vec<&HandIn> = held.iter().collect();
    let ran = if landed {
        "landed"
    } else {
        "ended, nothing landed,"
    };
    format!(
        "lane: batch {id} {ran} with {} held out ({}) - left on develop for the next snapshot's batch, which forms as the hold clears{land}: {attempt}",
        named(&set),
        rows.join("; ")
    )
}

#[cfg(test)]
mod tests;
