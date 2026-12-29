// The bisection by prefix of a red placed on no change ([`super`]): the reading of the candidate's chain, the calls that
// [`step::next`] decides, and a prefix gated alone.

use std::path::Path;

use karo_gate_land_base::branches::short;
use serde_json::Value;

use super::{
    clean, eject_twice, holds, hunks, main_red, main_repair, onto_main, red_in, ref_of, Asks, Out,
    Snap, ASKS,
};
use crate::attribute::{self, Verdict};
use crate::log;
use crate::run::attempt::Stop;
use crate::run::seam::drive;
use crate::run::snapshot::{out, recheck, rev_list};
use crate::run::{bring, git, land, Attempt, HandIn, Lane, Redden};

pub(super) mod ahead;
pub(in crate::run) mod chains;
mod gate;
pub(in crate::run) mod rows;
pub(in crate::run) mod step;

pub(super) use gate::gate;

use super::step::Prefix;
use step::{Desc, Do, Judged, Outcome, Point, Span};

// A red placed on no change, or on several: the candidate's chain bisected by prefix. [`step::next`] decides each call and [`act`]
// makes it; `runs` counts each prefix's run.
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
        afresh: r.afresh(s.tree).whole,
        ..read(l, s, todo, fix)
    };
    let on = On {
        s,
        todo,
        r,
        fix,
        clean,
        asks: &ASKS,
    };
    let mut at = Moving {
        runs,
        main: String::new(),
    };
    drive(&desc, step::next, |a| act(l, &on, &desc, &mut at, a))?
}

// What the decisions rest on: the batch's chain, its spans, its merges and its chains of repairs ([`chains`]). The fix-up is no
// point of the chain, since it rides every prefix ([`ride`]).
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

// [`read`], the `chain` and its `merges` listed. A copy that a hold-out picked is read as the change it was picked from
// (`out::origin_of`), because no hand-in names the copy's own sha.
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
        afresh: false,
    }
}

// The changes of `todo` that a red's units name, where the record places the red on several ([`Desc::named`]).
fn named(todo: &[&HandIn], verdict: &Verdict) -> Vec<String> {
    match verdict {
        Verdict::Candidates(on) => on.iter().map(|&i| todo[i].commit.clone()).collect(),
        _ => Vec::new(),
    }
}

// What [`act`] acts on: the batch, its changes, its red and the fix-up its prefixes carry.
struct On<'a> {
    s: &'a Snap<'a>,
    todo: &'a [&'a HandIn],
    r: &'a Redden,
    fix: Option<&'a str>,
    // The tree put back before a re-check ([`clean`]): the caller's, so the actor runs on a bare directory.
    clean: fn(&Path),
    // What main's repair asks once filed ([`Asks`]): the caller's too.
    asks: &'a Asks,
}

// What the calls change: the batch's count of runs, and `origin/main`'s tip as it was read when the base was brought.
struct Moving<'a> {
    runs: &'a mut usize,
    main: String,
}

// One call and its outcome. It decides nothing of its own: which call comes next is [`step::next`]'s.
fn act(l: &Lane, on: &On, d: &Desc, at: &mut Moving, call: Do) -> Result<Outcome, String> {
    let (s, todo, red) = (on.s, on.todo, on.r);
    Ok(match call {
        Do::Bring(0) => {
            git(s.tree, &["rev-parse", "origin/main"])
                .1
                .trim()
                .clone_into(&mut at.main);
            // the fix-up is the batch's, so it does not ride the base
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
            // nothing is ejected or filed for a red that `staging` no longer has; the green prefixes have landed
            (on.clean)(s.tree);
            Outcome::Recheck(recheck::dropped(l, s.id, s.d, s.tree, todo, red)?)
        }
        Do::Merge(sha) => Outcome::Said(main_red(l, s, todo, &sha, red, on.asks)?),
        Do::Base => Outcome::Said(base_red(l, s, todo, &at.main, red, on.asks)?),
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

// Whether a part is red in another test than the batch's, which is not the red the search is after: whether the run whose output is
// `now`, its red units `units`, fails none of the tests that the batch's red `r` fails. Asked only where that red is in Rust tests
// alone. A gate stops at its first red step, so a red of any other kind may stand hidden behind the part's failing test.
fn another(r: &Redden, now: &str, units: &[String]) -> bool {
    let whole = std::fs::read_to_string(&r.attempt).unwrap_or_default();
    attribute::tests_alone(&whole)
        && attribute::another((&whole, &r.units), now, &|| units.to_vec())
}

// The reading `came` of a landing. A red that is [`another`] than `r` is read as a green part that did not land, so its changes
// stay in the next part's set.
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

// The end line of a bisection whose first red commit `bad` cannot be ejected.
fn cannot(s: &Snap, r: &Redden, bad: &str) -> String {
    format!("lane: batch {} (develop's snapshot {}) red in {}; its bisection ends on {}, which it cannot eject (an earlier ejection or its revert: a flaky red?) - the batch ends with what landed: {}", s.id, short(s.d), red_in(&r.units, &r.attempt), short(bad), r.attempt)
}

// A red the base brings. A bisection whose first change's prefix is red takes for granted that its empty prefix, `origin/main`, is
// green, which no run has shown: a red may have reached main by another route, or be the machine's own. So the base is asked alone
// ([`gate`], never pushed, without the batch's fix-up; its `run` line has `k` 0), over the batch's red crates and suites run afresh.
// It is asked past a green prefix too where those runs answer the whole red: a prefix that leaves the red crate as main has it
// stands on its kept green. Where it is green, the change found is the red. Where it is red,
// this files one `integrate` repair, `why` `main`, keyed `main-<that tip>`, and the batch's end line says so, no change ejected or
// blamed. That is a red merge's key, so that a later batch's repair for the same tip is withdrawn as its duplicate, and a green run
// that holds the tip answers it.
pub(super) fn base_red(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    main: &str,
    r: &Redden,
    asks: &Asks,
) -> Result<String, String> {
    let what = format!(
        "red in {}, and origin/main {} alone is red in it: the red is the base's, no change of the batch blamed or ejected",
        red_in(&r.units, &r.attempt),
        short(main)
    );
    main_repair(l, s, todo, main, (r, &what), asks)
}

// The spans of `chain`: each `revert` line, of `staging` or a candidate, whose reverted commit and revert both lie on it. Each
// commit of `chain` is also read as the one a hold-out picked it from (`origin`).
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

// The lane's tree brought and put at `tip` with `origin/main` merged in, the fix-up `fix` riding it, and the run counted; false
// where that merge fails. A prefix brought a second time, after a first-pass hold or refusal, comes through here too.
fn brought(
    l: &Lane,
    s: &Snap,
    tip: &str,
    fix: Option<&str>,
    runs: &mut usize,
) -> Result<bool, String> {
    let made = laid(l, s, tip, fix)?;
    *runs += usize::from(made);
    Ok(made)
}

// [`brought`], no run counted.
fn laid(l: &Lane, s: &Snap, tip: &str, fix: Option<&str>) -> Result<bool, String> {
    bring(l, s.id)?;
    let made = onto_main(s.tree, tip);
    if made {
        ride(s.tree, fix);
    }
    Ok(made)
}

// The batch's fix-up `fix` picked onto the prefix just brought, where the prefix does not hold it already. Without it each prefix
// would be red again in what the fix-up has mended. Where its pick stops, as when the prefix lacks a file the fix-up edits, it is
// taken hunk by hunk ([`hunks`]). Its paths on what the prefix lacks, a file or a directory that a held or a later change made, are
// left out (`out::rests::lacked`): laid, they could be a crate directory with no `Cargo.toml`, and the prefix red for no change of
// its own.
pub(super) fn ride(tree: &Path, fix: Option<&str>) {
    // where it cannot be taken, the prefix is gated as it stands
    if let Some(fix) = riding(fix, &|c| holds(tree, "HEAD", c)) {
        let _ = hunks::carry_leaving(tree, fix, &out::rests::lacked(tree, fix));
    }
}

// The fix-up `fix` where it is to ride the prefix: none where the prefix already `has` it.
fn riding<'a>(fix: Option<&'a str>, has: &dyn Fn(&str) -> bool) -> Option<&'a str> {
    fix.filter(|c| !has(c))
}

// The gate's `judged` read: whether it was green. None where it was refused before it judged anything and may run again: by the lock of
// the tree's gate or by the floor of free disk space, each answered by the caller's `wait`, whose error stops the runner.
fn judged_as(
    judged: &Judged,
    wait: impl FnOnce(&Stop) -> Result<(), String>,
) -> Result<Option<bool>, String> {
    let stop = match judged {
        Judged::Green(green) => return Ok(Some(*green)),
        Judged::Lock(line) => Stop::Lock(line),
        Judged::Floor(line) => Stop::Floor(line),
        Judged::Drive(line) => Stop::Drive(line),
    };
    wait(&stop)?;
    Ok(None)
}

#[cfg(test)]
mod tests;
