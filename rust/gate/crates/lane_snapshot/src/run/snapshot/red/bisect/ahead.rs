// A red that stands before the change the record places it on, asked before that change is ejected ([`super::super::step`]). The record
// says which change edited the file or the crate, and an earlier change of the candidate may have brought the red: one that altered a
// check's rule, or code the crate is built on. `origin/main` is green there, so asking it says nothing. The prefix that ends just
// before the change is run for its units, and those red there too are not the change's.
//
// A later change may have brought it too, and the prefix before is green then as it is for a red of the change's own. So what is left is
// asked once more of the prefix that ends with the change ([`after`]), and what is not red there is not the change's either. The candidate's
// last change is not asked so, for the prefix that ends with it is the candidate, red already.
//
// The prefix is brought as the bisection brings one, the fix-up riding it and its spans' reverts applied. It ends at a cut
// ([`cuts`]), so never inside a repair chain, whose repair it would lack. A unit that a run of crates or hook suites answers is asked
// by that run, afresh, and any other by one `make done`. Not asked are a first-pass row and a review's finding, which no such run
// says, a crate the prefix does not hold, and, of the prefix before, the change no cut stands before: `origin/main` does, and has answered.

use std::path::Path;

use serde_json::{json, Value};

use super::super::{base, Snap};
use super::gate::{alone, Prefix};
use super::step::{cuts, inside, Desc, Span};
use super::{laid, read};
use crate::attribute::{self, Red, Rerun};
use crate::log;
use crate::run::{HandIn, Lane, Redden};

// Those of `units`, placed on the change `todo[i]`, that another change brought: red just before it, or not red with it. A `spared` line is
// written for each kind there is, and each run counted in `runs`.
//
// # Errors
//
// A call's own.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked
pub(in crate::run::snapshot::red) fn stands(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    r: &Redden,
    (i, units): (usize, &[String]),
    fix: Option<&str>,
    runs: &mut usize,
) -> Result<Vec<String>, String> {
    let mut asked: Vec<String> = units.iter().filter(|u| askable(r, u)).cloned().collect();
    let d = read(l, s, todo, fix);
    let change = &todo[i].commit;
    let mut others = Vec::new();
    for (cut, later) in [(before(&d, change), false), (after(&d, change), true)] {
        let Some(k) = cut.filter(|_| !asked.is_empty()) else {
            continue;
        };
        let (ran, red) = at_cut(l, s, todo, r, (&d, k), (&asked, fix), runs)?;
        // before the change its red is an earlier one's; missing at the change, a later one's
        let mut theirs = if later { ran } else { red.clone() };
        theirs.retain(|u| !later || !red.contains(u));
        if !theirs.is_empty() {
            let line =
                json!({"batch": s.id, "change": change, "units": theirs, "k": k, "later": later});
            l.append("spared", &line)?;
            asked.retain(|u| !theirs.contains(u));
            others.extend(theirs);
        }
    }
    Ok(others)
}

// Those of `units` that a run of the prefix of length `k` was made for, and those it shows. A prefix that cannot be brought is asked
// nothing, and the record's charge stands.
fn at_cut(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    r: &Redden,
    (d, k): (&Desc, usize),
    (units, fix): (&[String], Option<&str>),
    runs: &mut usize,
) -> Result<(Vec<String>, Vec<String>), String> {
    let (mut ran, mut red) = (Vec::new(), Vec::new());
    if !laid(l, s, &d.chain[k - 1].sha, fix)? {
        return Ok((ran, red));
    }
    let (again, gated): (Vec<String>, Vec<String>) =
        units.iter().cloned().partition(|u| of_run(r, u, s.tree));
    let again = base::answered(r, &again, s.tree);
    for (part, afresh) in [(again, true), (gated, false)] {
        if !part.is_empty() {
            *runs += 1;
            let on = (d, k, *runs);
            red.extend(shown(l, s, todo, r, on, (part.clone(), afresh), &alone)?);
            if run_line(&log::read(l.common), s, *runs).is_some() {
                ran.extend(part);
            }
        }
    }
    Ok((ran, red))
}

// Whether a run can say `unit`: a red the gate read, and no first-pass row.
fn askable(r: &Redden, unit: &str) -> bool {
    r.reds.iter().any(|x| x.unit == unit && !x.is_row())
}

// Whether `unit` is one that a run of crates or hook suites answers, though the prefix in `tree` may lack its crate.
fn of_run(r: &Redden, unit: &str, tree: &Path) -> bool {
    let of = |x: &Red| {
        let suite = matches!(x.rerun(tree), Some(Rerun::Suite(_)));
        suite || !x.probed_crates().is_empty() || x.test_file().is_some()
    };
    r.reds.iter().any(|x| x.unit == unit && of(x))
}

// The length of the longest prefix that ends at a cut before `change`; none where there is no such prefix.
pub(super) fn before(d: &Desc, change: &str) -> Option<usize> {
    let at = d
        .chain
        .iter()
        .position(|p| p.change.as_deref() == Some(change))?;
    cuts(d.chain.len(), &d.chains)
        .into_iter()
        .rfind(|&k| k <= at)
}

// The length of the shortest prefix that ends at a cut and holds `change`; none where that is the whole candidate, red already.
pub(super) fn after(d: &Desc, change: &str) -> Option<usize> {
    let mut chain = d.chain.iter();
    let at = chain.position(|p| p.change.as_deref() == Some(change))?;
    let mut cuts = cuts(d.chain.len(), &d.chains).into_iter();
    cuts.find(|&k| k > at).filter(|&k| k < d.chain.len())
}

// The line of the batch's run `n`; none where a span's revert could not be applied, so nothing ran.
fn run_line<'a>(lane: &'a [Value], s: &Snap, n: usize) -> Option<&'a Value> {
    lane.iter()
        .rfind(|x| x["event"] == "run" && x["batch"] == s.id && x["n"] == n)
}

// Those of `units` that the prefix of length `k`, as it lies in the tree, shows in its run `n`: `afresh`, by the failing case each
// names (`attribute::shown`), else by the units the gate's `run` line says. `gated` runs it ([`alone`]), and is the caller's.
fn shown(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    r: &Redden,
    (d, k, n): (&Desc, usize, usize),
    (mut units, afresh): (Vec<String>, bool),
    gated: &dyn Fn(&Lane, &Prefix, &[Span]) -> Result<bool, String>,
) -> Result<Vec<String>, String> {
    let p = Prefix {
        id: s.id,
        tree: s.tree,
        todo,
        prefix: &d.chain[k - 1].sha,
        k,
        n,
        fixed: &d.fixed,
        red: &base::over(r, &units),
        afresh,
    };
    if gated(l, &p, &inside(&d.spans, k))? {
        return Ok(Vec::new());
    }
    let lane = log::read(l.common);
    let Some(line) = run_line(&lane, s, n) else {
        return Ok(Vec::new());
    };
    let read = |p: &str| std::fs::read_to_string(p).unwrap_or_default();
    let now = read(line["attempt"].as_str().unwrap_or_default());
    let whole = read(&r.attempt);
    let red = |u: &String| {
        line["red"]
            .as_array()
            .is_some_and(|a| a.iter().any(|x| x == u))
    };
    units.retain(|u| {
        if afresh {
            attribute::shown(&whole, &now, u)
        } else {
            red(u)
        }
    });
    Ok(units)
}

#[cfg(test)]
mod tests;
