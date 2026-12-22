// THE BISECTION (feature 464 T02, T12, 477 T30; `red`'s doc, "A RED PLACED ON NO CHANGE"), split from `red.rs` by 491 T11: the reader of
// the candidate's chain, the actor of [`step::next`]'s calls, and a prefix gated alone.

use std::path::Path;

use l7r_base::layout::log_path_in;
use l7r_event_log::guards::event_log_hooks::now_stamp;
use l7r_gate_land_base::branches::short;
use serde_json::{json, Value};

use super::{
    clean, eject_twice, holds, hunks, main_red, main_repair, onto_main, red_in, ref_of, Out, Snap,
};
use crate::attribute::{self, Verdict};
use crate::log;
use crate::place::Place;
use crate::run::attempt::{stopped_by, Stop};
use crate::run::seam::drive;
use crate::run::snapshot::{out, recheck, rev_list};
use crate::run::{attempt_file, bring, git, in_tree, land, spec_of, Attempt, HandIn, Lane, Redden};

pub(in crate::run) mod chains;
mod gate;
pub(in crate::run) mod step;

pub(super) use gate::gate;

use super::step::Prefix;
use step::{Desc, Do, Judged, Outcome, Point, Span};

// A red placed on no change, or on several: the candidate's chain bisected by prefix (the module's doc), decided by [`step::next`] (491
// T11), each call made by [`act`]; `runs` counts each prefix's.
//
// # Errors
//
// A chain of no commit, or a call's own.
pub(in crate::run) fn bisect(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    r: &Redden,
    fix: Option<&str>,
    runs: &mut usize,
) -> Result<Out, String> {
    let desc = Desc {
        named: named(todo, &r.verdict),
        ..read(l, s, todo, fix)
    };
    let on = On { s, todo, r, fix };
    let mut at = Moving {
        runs,
        main: String::new(),
    };
    drive(&desc, step::next, |a| act(l, &on, &desc, &mut at, a))?
}

// THE READER: the batch's chain, the fix-up no point of it (it rides every prefix, [`ride`], 464 T82), its spans, its merges and its
// repair chains (499 T35, [`chains`]).
fn read(l: &Lane, s: &Snap, todo: &[&HandIn], fix: Option<&str>) -> Desc {
    let name = ref_of(s.id);
    let of = |more: &[&str]| {
        let args = ["--first-parent", "--reverse", &name, "^origin/main"];
        rev_list(s.tree, &[&args[..], more].concat())
    };
    let chain: Vec<String> = of(&[])
        .into_iter()
        .filter(|c| fix != Some(c.as_str()))
        .collect();
    let (lane, entries) = (log::read(l.common), crate::repairs::read(l.common));
    let mends = chains::menders_in(s.tree);
    let links = chains::Links {
        lane: &lane,
        entries: &entries,
        todo,
        mends: &mends,
    };
    desc(
        (&chain, &of(&["--merges"])),
        s.id,
        crate::run::fixup::fixed::units(l, s.id),
        &links,
    )
}

// [`read`], the `chain` and its `merges` listed. A COPY A HOLD-OUT PICKED IS READ AS ITS CHANGE (468 T170, `out::origin_of`): no hand-in
// names the copy's own sha.
fn desc(
    (chain, merges): (&[String], &[String]),
    id: &str,
    fixed: Vec<String>,
    links: &chains::Links,
) -> Desc {
    let (lane, todo) = (links.lane, links.todo);
    let origin: Vec<String> = chain.iter().map(|c| out::origin_of(lane, id, c)).collect();
    let change = |from: &str| todo.iter().find(|h| log::names(&h.commit, from));
    let point = |(sha, from): (&String, &String)| Point {
        sha: sha.clone(),
        change: change(from).map(|h| h.commit.clone()),
        merge: merges.contains(sha),
    };
    let points: Vec<Point> = chain.iter().zip(&origin).map(point).collect();
    let chains = chains::of(&points, &origin, links);
    Desc {
        chain: points,
        spans: spans(chain, &origin, lane),
        fixed,
        chains,
        named: Vec::new(),
    }
}

// The changes of `todo` a red's units name where the record places them on several (499 T43, [`Desc::named`]).
fn named(todo: &[&HandIn], verdict: &Verdict) -> Vec<String> {
    match verdict {
        Verdict::Candidates(on) => on.iter().map(|&i| todo[i].commit.clone()).collect(),
        _ => Vec::new(),
    }
}

// What the actor acts on: the batch, its changes, its red and the fix-up its prefixes carry.
struct On<'a> {
    s: &'a Snap<'a>,
    todo: &'a [&'a HandIn],
    r: &'a Redden,
    fix: Option<&'a str>,
}

// What the calls move: the batch's count of runs, and `origin/main`'s tip as the base's bringing read it.
struct Moving<'a> {
    runs: &'a mut usize,
    main: String,
}

// THE ACTOR: one call, its outcome; no `if` over the repository's state.
fn act(l: &Lane, on: &On, d: &Desc, at: &mut Moving, call: Do) -> Result<Outcome, String> {
    let (s, todo, red) = (on.s, on.todo, on.r);
    Ok(match call {
        Do::Bring(0) => {
            git(s.tree, &["rev-parse", "origin/main"])
                .1
                .trim()
                .clone_into(&mut at.main);
            // the fix-up is the batch's: it rides no base
            Outcome::Brought(brought(l, s, &at.main, None, at.runs)?)
        }
        Do::Bring(k) => Outcome::Brought(brought(l, s, &d.chain[k - 1].sha, on.fix, at.runs)?),
        Do::Land(set) => {
            let held = |h: &&HandIn| set.contains(&h.commit);
            let set: Vec<&HandIn> = todo.iter().copied().filter(held).collect();
            let landing = land(l, s.id, s.tree, &set, (*at.runs, true), None)?;
            Outcome::Landed(sought(red, super::step::prefix(&landing), &landing))
        }
        Do::Gate { k, spans, again } => {
            *at.runs += usize::from(again);
            let prefix = k.checked_sub(1).map_or(&at.main, |i| &d.chain[i].sha);
            let gated = gate(
                l,
                s.id,
                s.tree,
                todo,
                &spans,
                prefix,
                (k, *at.runs),
                (&d.fixed, red),
            )?;
            Outcome::Gated(gated)
        }
        Do::Recheck => {
            // nothing ejected or filed for a red `staging` no longer has, the green prefixes landed (489 T77)
            clean(s.tree);
            Outcome::Recheck(recheck::dropped(l, s.id, s.d, s.tree, todo, red)?)
        }
        Do::Merge(sha) => Outcome::Said(main_red(l, s, todo, &sha, red)?),
        Do::Base => Outcome::Said(base_red(l, s, todo, &at.main, red)?),
        Do::Eject(change) => {
            let h = todo.iter().find(|h| h.commit == change);
            let none = || format!("lane: batch {}: no change {change} to eject", s.id);
            let h = h.ok_or_else(none)?;
            let one = eject_twice(l, s, h, "red", &red.units, &red.attempt, Vec::new(), false)?;
            Outcome::Ejected(one)
        }
        Do::Cannot(sha) => Outcome::Said(cannot(s, red, &sha)),
    })
}

// A PART RED IN ANOTHER TEST THAN THE BATCH'S IS NO RED OF THE SEARCH (501 T59; `lane_base`'s `attribute/another.rs`, as the correctness
// tier's bisection reads its prefixes): whether the run whose output is `now`, its red units `units`, fails none of the tests the batch's
// red `r` fails. Read only where that red is in Rust tests alone: a gate stops at its first red step, so any other red may stand
// hidden behind the part's failing test.
fn another(r: &Redden, now: &str, units: &[String]) -> bool {
    let whole = std::fs::read_to_string(&r.attempt).unwrap_or_default();
    attribute::tests_alone(&whole)
        && attribute::another((&whole, &r.units), now, &|| units.to_vec())
}

// The landing's reading `came`, a red that is [`another`] than `r` read as a green part that did not land: its changes stay in the
// next part's set.
fn sought(r: &Redden, came: Prefix, landing: &Attempt) -> Prefix {
    match landing {
        Attempt::Red(x)
            if another(
                r,
                &std::fs::read_to_string(&x.attempt).unwrap_or_default(),
                &x.units,
            ) =>
        {
            Prefix::Green
        }
        _ => came,
    }
}

// The end line of a bisection whose first red commit `bad` no ejection takes out.
fn cannot(s: &Snap, r: &Redden, bad: &str) -> String {
    format!("lane: batch {} (develop's snapshot {}) red in {}; its bisection ends on {}, which it cannot eject (an earlier ejection or its revert: a flaky red?) - the batch ends with what landed: {}", s.id, short(s.d), red_in(&r.units, &r.attempt), short(bad), r.attempt)
}

// A RED THE BASE BRINGS (477 T30): a bisection whose first change's prefix is red rests on its empty prefix, `origin/main`, being
// green, which no run showed. That base gated alone (`make done`, never pushed, the fix-up not riding it: it is the batch's), its
// `run` line `k` 0; red there, the red is the base's - ONE `integrate` entry `why` `main` keyed `main-<that tip>` (the red merge's
// form, so a later batch's is mooted as its duplicate and a green run holding the tip answers it) and the batch's end line saying
// so, nothing ejected or blamed; where the base is green the first change is the red as before. WHY: lane-253
// (2026-12-07 00:05:26Z) ended on d543530b01, 477 T20, "which it cannot eject (... a flaky red?)", landing nothing in 24.4 minutes,
// while the red was 477 T22's (dd2ebaec16), on main by the direct route and in no change of the batch; an ejectable first change
// would have been reverted for it.
fn base_red(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    main: &str,
    r: &Redden,
) -> Result<String, String> {
    let what = format!(
        "red in {}, and origin/main {} alone is red in it: the red is the base's, no change of the batch blamed or ejected",
        red_in(&r.units, &r.attempt),
        short(main)
    );
    main_repair(l, s, todo, main, r, &what)
}

// The spans of `chain`: each `revert` line (of `staging` or a candidate) whose reverted commit and revert both lie on it - each of
// `chain` read as the commit it was picked from by a hold-out of batch `id` too (`origin`, 468 T170).
fn spans(chain: &[String], origin: &[String], lane: &[Value]) -> Vec<Span> {
    let at = |sha: &str| {
        (0..chain.len()).find(|&k| log::names(&chain[k], sha) || log::names(&origin[k], sha))
    };
    lane.iter()
        .filter(|x| x["event"] == "revert")
        .filter_map(|x| {
            let (e, r) = (x["reverted"].as_str()?, x["to"].as_str()?);
            let (i, j) = (at(e)?, at(r)?);
            (i < j).then(|| (i, chain[i].clone(), j, chain[j].clone()))
        })
        .collect()
}

// The lane's tree brought and put at `tip` with `origin/main` merged in, the fix-up `fix` riding it, the run counted; false where that
// merge fails (a prefix's first bringing and, after a first-pass hold or refusal, its second, one path for both).
fn brought(
    l: &Lane,
    s: &Snap,
    tip: &str,
    fix: Option<&str>,
    runs: &mut usize,
) -> Result<bool, String> {
    bring(l, s.id)?;
    let made = onto_main(s.tree, tip);
    if made {
        ride(s.tree, fix);
        *runs += 1;
    }
    Ok(made)
}

// THE FIX-UP RIDES THE PREFIX (464 T82; `fixup`'s doc, "the commit RIDES every later set of the batch"): the batch's fix-up `fix`
// picked onto the prefix just brought, where the prefix does not hold it already (a revert made after it on the candidate); a pick
// that stops (the prefix lacks a file the fix-up edits) takes each hunk that applies (468 T119, [`hunks`]). WHY: batch lane-26
// (2026-11-30) bisected with the fix-up left off every prefix, each red again in the lint it had fixed. Its paths on what the prefix
// lacks - a file or a directory a held or later change made - are left out though the pick goes through (501 T29,
// `out::rests::lacked`): laid, they are a crate directory with no `Cargo.toml`, the prefix red for no change of its own.
pub(super) fn ride(tree: &Path, fix: Option<&str>) {
    // each hunk that applies (468 T119, [`hunks`]); none applying, the prefix gated as it stands
    if let Some(fix) = riding(fix, &|c| holds(tree, "HEAD", c)) {
        let _ = hunks::carry_leaving(tree, fix, &out::rests::lacked(tree, fix));
    }
}

// The fix-up `fix` that rides the prefix: none where the prefix already `has` it (491 T18: the prefix's reading the caller's).
fn riding<'a>(fix: Option<&'a str>, has: &dyn Fn(&str) -> bool) -> Option<&'a str> {
    fix.filter(|c| !has(c))
}

// The gate of attempt `n` (its file `at`) read: whether it was green; none where it was refused before it judged anything and may run
// again - a gate the tree's lock refused, its holder waited out (464 T88; none left, the runner stops), or the disk floor's (477 T755,
// as 477 T664 r604 reads it at the landing), where free trees past the builder count gave space (494 T61; else the runner stops).
fn judged_as(
    l: &Lane,
    id: &str,
    tree: &Path,
    n: usize,
    at: &str,
    judged: &Judged,
) -> Result<Option<bool>, String> {
    let stop = match judged {
        Judged::Green(green) => return Ok(Some(*green)),
        Judged::Lock(line) => Stop::Lock(line),
        Judged::Floor(line) => Stop::Floor(line),
    };
    stopped_by(l, (id, tree), n, &stop, at)?;
    Ok(None)
}

#[cfg(test)]
mod tests;
