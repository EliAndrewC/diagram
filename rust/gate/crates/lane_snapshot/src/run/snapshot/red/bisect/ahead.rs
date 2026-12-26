// A red that stands before the change the record places it on, asked before that change is ejected ([`super::super::step`]). The record
// says which change edited the file or the crate, and an earlier change of the candidate may have brought the red: one that altered a
// check's rule, or code the crate is built on. `origin/main` is green there, so asking it says nothing. The prefix that ends just
// before the change is run for its units, and those red there too are not the change's.
//
// The prefix is brought as the bisection brings one, the fix-up riding it and its spans' reverts applied. It ends at a cut
// ([`cuts`]), so never inside a repair chain, whose repair it would lack. A unit that a run of crates or hook suites answers is asked
// by that run, afresh, and any other by one `make done`. Not asked are a first-pass row and a review's finding, which no such run
// says, a crate the prefix does not hold, and the change no cut stands before: `origin/main` does, and has answered.

use std::path::Path;

use serde_json::{json, Value};

use super::super::{base, Snap};
use super::gate::{alone, Prefix};
use super::step::{cuts, inside, Desc, Span};
use super::{laid, read};
use crate::attribute::{self, Red, Rerun};
use crate::log;
use crate::run::{HandIn, Lane, Redden};

// Those of `units`, placed on the change `todo[i]`, that are red just before it: its `spared` line written where there is one, and
// each run counted in `runs`.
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
    let asked: Vec<String> = units.iter().filter(|u| askable(r, u)).cloned().collect();
    let d = read(l, s, todo, fix);
    let change = &todo[i].commit;
    let before = before(&d, change).filter(|_| !asked.is_empty());
    let Some(k) = before else {
        return Ok(Vec::new());
    };
    // a prefix that cannot be brought shows nothing, and the record's charge stands
    if !laid(l, s, &d.chain[k - 1].sha, fix)? {
        return Ok(Vec::new());
    }
    let (again, gated): (Vec<String>, Vec<String>) =
        asked.into_iter().partition(|u| of_run(r, u, s.tree));
    let again = base::answered(r, &again, s.tree);
    let mut stood = Vec::new();
    for (part, afresh) in [(again, true), (gated, false)] {
        if !part.is_empty() {
            *runs += 1;
            let on = (&d, k, *runs);
            stood.extend(shown(l, s, todo, r, on, (part, afresh), &alone)?);
        }
    }
    if !stood.is_empty() {
        let line = json!({"batch": s.id, "change": change, "units": stood, "k": k});
        l.append("spared", &line)?;
    }
    Ok(stood)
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
    // no line where a span's revert could not be applied, so nothing ran
    let ran = |x: &&Value| x["event"] == "run" && x["batch"] == s.id && x["n"] == n;
    let lane = log::read(l.common);
    let Some(line) = lane.iter().rfind(ran) else {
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
