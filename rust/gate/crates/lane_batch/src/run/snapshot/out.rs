// A HOLD THAT HOLDS ITS CHANGES OUT (feature 468 T164, T176; the GM 2026-12-05: a lane batch lands every change its stop does not
// touch): a first-pass hold (`attribute::Refusal::Held`: a task's, a filing's or an ordering wait, alike since T176) does not cut the
// batch at its first held change - which held back every change after it in develop's chain - but forms it again WITHOUT the held
// changes and those built on them, and the rest run in the same batch.
//
// The candidate is made again from the chain's own commit before the first held change (497 T62), brought onto `origin/main` as a
// candidate is (`red::onto_main`): what comes before a held change cannot be built on it, so it stays as it is, main's takings and
// all. Each first-parent commit of the batch's ref after it is picked in chain order
// (`land`'s `pick_copy`, which keeps the author's time and subject the carried rule reads, so `builder_done::held_by` reads each
// landed change as main holding it, and the landing's own carry finds it held), but the held changes. Where the chain before it does
// not merge clean with main, every commit past main is picked onto main instead. A change whose pick stops
// without them is BUILT ON THEM: its pick aborted, it is held out with them - the algorithmically easier reading of "built on" (a
// later change resting on a held one's lines), measured by git rather than guessed; so is one whose change touches a path a held change
// added or a path under a directory it made, where git's pick goes through (`rests`, repair r674). The batch's own commits are never built on
// (468 T176, as the cut's `red::reform` took them): its fix-up is taken hunk by hunk where its pick stops (`red::hunks::carry`;
// one that cannot be is dropped, its review voided) - and at once, never picked whole, where its change touches what a held change
// made, those paths left out (499 T59, `rests::under`) -, and a revert of an earlier ejection is made again by `git revert`. A merge of
// the chain is picked as what it changes against its first parent (497 T62): nothing for a taking of main, and for the clone's filing
// merged onto `staging` the filing, which no other commit of the chain holds; one that brings a held change leaves with it. WHY: lane-621
// (2026-12-20) held out 496 T12, the chain's 52nd commit of 59, and picked every other one onto main: main held the first filings as
// copies of its own, so their picks stopped, and 22 commits were read as built on T12, 18 of them before it, 9 changes in all; the
// clone's filings were left in their merges. 497's plan.md had T47 twice, 498 cited a requirement its spec.md lacked, and the first pass
// refused the batch for it. The same chain replayed this way stops once, on a commit written over T12's lines. Nothing is
// reverted, on the candidate or on `staging`: the held changes stay on `staging` and `develop` with their done refs, and the taking
// of main after the push merges the landed copies onto them, so the next snapshot's batch forms with the held changes alone.
//
// The `held-out` line of the batch names the held changes, those built on them and the candidate's new tip; the batch's end says the
// changes it landed past, in place of the cut's line ([`said`]).
//
// THE PICKED COPIES ARE READ AS THEIR CHANGES (468 T170): the `held-out` line pairs each commit picked with its copy (`picked`), and
// [`origin_of`] follows a copy back through every hold-out of the batch to the commit it was picked from, so a red after a hold-out is
// bisected over the copies as over the changes they carry - each prefix landed by its hand-ins, the failing copy ejected as its change
// - where the copies' shas, which no hand-in names, ended the batch on a commit the tier read as one it cannot eject.
//
// AN EJECTION WHOSE REVERT ON STAGING CANNOT BE MADE (468 T175, `red::eject_twice`; lane-170's r224 ended the batch with nothing
// landed): its integrate repair filed, the change is held out the same way - a placed red's or a land refusal's alike - and the rest
// runs again; so is one reverted on `staging` whose revert on the candidate cannot be made (468 T176), with the changes reverted
// with it. A copy an earlier hold-out picked is held, and named built on, as the change it was picked from ([`origin_of`]).

use std::path::Path;

use serde_json::{json, Value};

use l7r_gate_land_base::branches::short;

use super::super::{git, named, HandIn, Lane};
use super::red::ref_of;
use crate::run::seam::drive;

mod rests;
mod step;

use step::{Desc, Do, Link, Outcome, Stopped};

// The lane log's event of a hold-out.
pub const HELD_OUT: &str = "held-out";

// What a hold-out came to: the commits built on the held ones (each whose pick stopped), in chain order, and whether the batch's
// fix-up could not be taken again even hunk by hunk (dropped: the run records it and voids its review, as a cut's was, 464 T21).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct HeldOut {
    pub built_on: Vec<String>,
    pub dropped: bool,
}

// The candidate of batch `id` in `tree` made again on `origin/main` without the `held` commits and those built on them, its ref moved
// there and the `held-out` line written ([`HeldOut`]). The batch's own commits are never read as built on (468 T176): its fix-up `fix`
// (or a copy of it) whose pick stops is taken hunk by hunk (`red::hunks::carry`), and a revert of an earlier ejection whose pick stops
// is made again by `git revert` of its change ([`reverted_by`]).
//
// # Errors
//
// A revert of the batch's that cannot be made again (the ejected code would return), or a line that could not be written.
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
    // a copy an earlier hold-out of the batch picked is read as its change (468 T175): held by its change's sha, built on as it
    let lines = crate::log::read(l.common);
    // a change on a held change's new paths is built on it though its pick would go through (repair r674, `rests`); the batch's own
    // fix-up and reverts are never built on
    let made = rests::made_by(tree, held);
    let is_fix = |c: &str| fix.is_some_and(|f| same(tree, c, f));
    let own = |c: &str| is_fix(c) || reverted_by(&lines, id, tree, c).is_some();
    // the fix-up's own paths on what the held changes made, left out of its carry (499 T59, `rests`)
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
    git(l.common, &["update-ref", &name, &candidate]);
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

// Whether `rev-list`'s answer (its exit and the commits it listed) names one of `held` (491 T18: git's reading the reader's).
fn brought_held((code, listed): (Option<i32>, &str), held: &[String]) -> bool {
    code == Some(0) && listed.lines().any(|b| held.iter().any(|h| h == b))
}

// The index in `links` of the first commit to be picked, `tree` (at `origin/main`) brought to where its pick goes: the first held
// link's, on the commit before it as it stands over main; else the chain's first, on main - where no commit comes before it, none is
// held, or what comes before does not merge clean with main.
fn start(tree: &Path, links: &[Link]) -> usize {
    let first = first_pick(links, &|sha| super::red::onto_main(tree, sha));
    if first == 0 {
        let _ = git(tree, &["checkout", "-q", "--detach", "origin/main"]);
    }
    first
}

// [`start`]'s index, `onto` bringing the tree onto main at a commit and saying whether it could (491 T18: the bringing the caller's).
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

// What the actor acts on: the batch, its tree, the lane's log's lines, its fix-up and the paths left out of the fix-up's carry.
struct On<'a> {
    id: &'a str,
    tree: &'a Path,
    lines: &'a [Value],
    fix: Option<&'a str>,
    left: &'a [String],
}

// THE ACTOR: one call, its outcome; no `if` over the repository's state but whether its own call was made.
fn act(on: &On, a: Do) -> Outcome {
    let tree = on.tree;
    match a {
        // a box main already holds is not laid again where git's merge would append it (477 T183, `land`'s `pick_copy`)
        Do::Pick(c) => {
            if let Ok(Some(_)) = l7r_gate_land_carry::pick_copy(tree, &c) {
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

// Whose commit `c` is, its pick stopped: the batch's fix-up (or a copy of it), its revert of an ejection, or a change.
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

// [`same`] on each commit's author, author time and subject as `of` reads them (491 T16: git's reading the reader's), read only
// where the shas differ.
fn same_by(a: &str, b: &str, of: &dyn Fn(&str) -> String) -> bool {
    a == b || of(a) == of(b)
}

// The change batch `id`'s commit `c` (or a pick of it) reverted on the candidate: the `reverted` of the batch's `revert` line among
// `lines` whose `commits` (else `to`) name it.
fn reverted_by(lines: &[Value], id: &str, tree: &Path, c: &str) -> Option<String> {
    reverted_by_as(lines, id, c, &|a, b| same(tree, a, b))
}

// [`reverted_by`], whether two commits are one as `same` reads them (491 T18: git's reading the caller's).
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

// The commit batch `id`'s copy `sha` was picked from by its hold-outs (`lines`, the lane's log), followed back through each, newest
// first; `sha` itself where no hold-out picked it.
pub(in crate::run) fn origin_of(lines: &[Value], id: &str, sha: &str) -> String {
    lines
        .iter()
        .rev()
        .filter(|x| x["event"] == HELD_OUT && x["batch"] == id)
        .flat_map(|x| x["picked"].as_array().into_iter().flatten())
        .fold(sha.to_owned(), |at, p| {
            match (p[0].as_str(), p[1].as_str()) {
                (Some(old), Some(new)) if new == at => old.to_owned(),
                _ => at,
            }
        })
}

// Every change batch `id`'s hold-outs took off its candidate (each `held-out` line's `held` and `built_on` among `lines`, read
// through [`origin_of`]), in the log's order.
pub(crate) fn held_all(lines: &[Value], id: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for x in lines
        .iter()
        .filter(|x| x["event"] == HELD_OUT && x["batch"] == id)
    {
        let shas = ["held", "built_on"]
            .iter()
            .flat_map(|k| x[*k].as_array().into_iter().flatten())
            .filter_map(Value::as_str);
        for sha in shas {
            let from = origin_of(lines, id, sha);
            if !all.contains(&from) {
                all.push(from);
            }
        }
    }
    all
}

// THE HOLD KEPT ON A CANDIDATE FORMED AGAIN AT THE SNAPSHOT (review f245): a rebuild from `d` - an ejection's
// (`red::candidate::onto_candidate`) or a fix-up's own red's (`red::reform`) - brings back every change the batch held out, so each
// is held out again ([`hold_out`] over [`held_all`]); else they and those built on them landed past their hold. Whether the fix-up
// `fix` could not be taken again; nothing done where the batch held nothing out.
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

// The batch's line where a hold-out let it run past `held` (its rows and commands, and the attempt file that refused them), `landed`
// whether anything of it did.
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
