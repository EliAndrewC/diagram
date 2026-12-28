// A red that stands before the change the record places it on (`red.rs`'s doc, step 1). The record says which change edited the file or
// the crate, and an earlier change of the chain may have brought the red: one that altered a check's rule, or code the crate is built on.
// So before a change is charged, the prefix that ends just before it is run for its units. One red there too is not the change's.
//
// Asked here is every unit but a hook suite's, whose prefix runs the suite by name (`stands_before`). A crate's red, and a failing test's
// file, is asked of its crate's probe, afresh; any other of the snapshot's red checks, as `placed.rs` asks them of `develop`. The chain's
// first change is not asked: `develop` stands before it, and has answered.
//
// A LATER change may have brought it too, through code the red crate is built on, and `develop` and the prefix before are green then as
// they are for a red of the change's own. So what is left is asked once more at the prefix that ends with the change, a hook suite's by name
// ([`gone`]). A unit not red there is not the change's. Not asked is the chain's last change, whose prefix is the snapshot, red already.
//
// The prefix is run as the bisection runs one, with its spans' reverts, the repairs it wants and the cures it lacks. A cure is judged by as
// `placed.rs` does.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::placed::{named, shown};
use super::{
    attempt_of, before_attempt, cures, fixed, git, lacking, named as suites, spans, stands_before,
    End, Repair, Run, Runs, Snap, Tier, With,
};
use crate::attribute::afresh::probe;
use crate::attribute::Red;
use crate::log;
use crate::snapshot::red::shows;
use crate::snapshot::red::tip::Answered;

// Units red in one way of asking, and the attempt file that shows them.
type Stood = (Vec<String>, PathBuf);

// Which of a change's placed units are not its own: those red just before it, and those not red at it, which a later change brought.
pub(in crate::snapshot::red) struct Around {
    pub before: Vec<Stood>,
    pub gone: Vec<String>,
}

// The placed `units` of the change at chain index `i` asked just before it and then at it. Where a fix on `staging` names the red meanwhile,
// its line said: what of the red it answers.
pub(in crate::snapshot::red) fn around(
    t: &Tier,
    snap: &Snap,
    ctx: (&[Value], &[log::HandIn], &[Repair]),
    reds: &[Red],
    (i, units): (usize, &[String]),
) -> Result<Result<Around, Answered>, String> {
    let mut before = Vec::new();
    let suites = stands_before(t, snap, ctx, i, units)?;
    if !suites.is_empty() {
        before.push((suites, before_attempt(snap, i)));
    }
    match stands(t, snap, ctx, reds, (i, units))? {
        Ok(stood) => before.extend(stood),
        Err(of) => return Ok(Err(of)),
    }
    let mut left = units.to_vec();
    left.retain(|u| !before.iter().any(|(own, _)| own.contains(u)));
    let gone = gone(t, snap, ctx, reds, (i + 1, &left))?;
    Ok(gone.map(|gone| Around { before, gone }))
}

// The `units` that a run of the prefix of length `k` could show and does not. None at the snapshot itself.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked
fn gone(
    t: &Tier,
    snap: &Snap,
    ctx: (&[Value], &[log::HandIn], &[Repair]),
    reds: &[Red],
    (k, units): (usize, &[String]),
) -> Result<Result<Vec<String>, Answered>, String> {
    if units.is_empty() || k >= snap.chain.len() {
        return Ok(Ok(Vec::new()));
    }
    let mut shown = stands_before(t, snap, ctx, k, units)?;
    match stands(t, snap, ctx, reds, (k, units))? {
        Ok(stood) => shown.extend(stood.into_iter().flat_map(|(own, _)| own)),
        Err(of) => return Ok(Err(of)),
    }
    let hooks = t.checks.iter().any(|c| suites::runs_hooks(c));
    // a unit nothing was run for says nothing, and the record's charge stands
    let asked = |r: &Red| {
        if suites::is_suite(&r.unit) {
            return hooks;
        }
        let dirs = dirs(reds, &[r]);
        !of_crate(r) || (!dirs.is_empty() && dirs.iter().all(|d| held(snap, k, d)))
    };
    let mut gone = units.to_vec();
    gone.retain(|u| !shown.contains(u) && reds.iter().any(|r| r.unit == *u && asked(r)));
    Ok(Ok(gone))
}

// Whether the prefix of length `k` lacks a cure of the chain, whose runs then say less of it than the search's do.
pub(in crate::snapshot::red) fn cured(
    t: &Tier,
    snap: &Snap,
    (lane, hand_ins): (&[Value], &[log::HandIn]),
    k: usize,
) -> Result<bool, String> {
    let cures = cures::of(t.common, snap, lane, hand_ins)?;
    Ok(!lacking(&cures, k).is_empty())
}

// The placed `units` of the change at chain index `k` that are red just before it. Where a fix on `staging` names the red meanwhile, its
// line said: what of the red it answers.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked
fn stands(
    t: &Tier,
    snap: &Snap,
    ctx: (&[Value], &[log::HandIn], &[Repair]),
    reds: &[Red],
    (k, units): (usize, &[String]),
) -> Result<Result<Vec<Stood>, Answered>, String> {
    let asked: Vec<&Red> = reds
        .iter()
        .filter(|r| units.contains(&r.unit) && !suites::is_suite(&r.unit))
        .collect();
    if k == 0 || asked.is_empty() {
        return Ok(Ok(Vec::new()));
    }
    match stood(t, snap, ctx, (reds, &asked), k) {
        Ok(stood) => Ok(Ok(stood)),
        Err(End::Fixed(f)) => fixed::said(t, snap, &f).map(|()| Err(f.of)),
        Err(End::Failed(e)) => Err(e),
    }
}

// [`stands`] of the units `asked`, `reds` all the snapshot's.
fn stood(
    t: &Tier,
    snap: &Snap,
    (lane, hand_ins, repairs): (&[Value], &[log::HandIn], &[Repair]),
    (reds, asked): (&[Red], &[&Red]),
    k: usize,
) -> Result<Vec<Stood>, End> {
    let cures = cures::of(t.common, snap, lane, hand_ins)?;
    let with = With {
        lane,
        spans: &spans(snap.chain, lane),
        cures: &cures,
        repairs,
        units: &[],
        checks: &[],
        known: &Runs::default(),
    };
    let (crates, others): (Vec<&Red>, Vec<&Red>) = asked.iter().partition(|r| of_crate(r));
    let by_checks = by_checks(t, snap, &with, &units_of(&others), k)?;
    let by_crates = by_crates(t, snap, &with, (reds, &crates), k)?;
    Ok(by_checks.into_iter().chain(by_crates).collect())
}

// Whether a crate's probe answers `r`.
pub(in crate::snapshot::red) fn of_crate(r: &Red) -> bool {
    !r.probed_crates().is_empty() || r.test_file().is_some()
}

fn units_of(reds: &[&Red]) -> Vec<String> {
    reds.iter().map(|r| r.unit.clone()).collect()
}

// The `units` that the snapshot's red checks show at the prefix of length `k`.
fn by_checks(
    t: &Tier,
    snap: &Snap,
    with: &With,
    units: &[String],
    k: usize,
) -> Result<Option<Stood>, End> {
    if units.is_empty() {
        return Ok(None);
    }
    let with = With {
        units,
        checks: &super::base::red_checks(t, snap),
        ..*with
    };
    let runs = (Run::Ask(0, false), Run::Ask(0, true));
    let read = |tree: &Path, span: (&str, &str), now: &str| named(t, tree, span, now, units);
    let (own, run) = shown(t, snap, &with, (k, runs), &read)?;
    Ok((!own.is_empty()).then(|| (own, attempt_of(snap, k, run))))
}

// The units of `crates` that the probes of their crates show at the prefix of length `k`, each crate run once. A crate the prefix does not
// hold is no red of it.
fn by_crates(
    t: &Tier,
    snap: &Snap,
    with: &With,
    (reds, crates): (&[Red], &[&Red]),
    k: usize,
) -> Result<Option<Stood>, End> {
    let units = units_of(crates);
    // each crate red there, with its probe's output, and the last such output's file
    let mut red: Vec<(String, String)> = Vec::new();
    let mut attempt = None;
    let dirs = dirs(reds, crates).into_iter().filter(|d| held(snap, k, d));
    for (n, dir) in dirs.enumerate() {
        let with = With {
            units: &units,
            checks: &[probe(dir)],
            ..*with
        };
        let runs = (Run::Ask(n + 1, false), Run::Ask(n + 1, true));
        // which unit it shows is read below, over every crate's output
        let (own, run) = shown(t, snap, &with, (k, runs), &|_, _, _| units.clone())?;
        if !own.is_empty() {
            let at = attempt_of(snap, k, run);
            red.push((
                dir.clone(),
                std::fs::read_to_string(&at).unwrap_or_default(),
            ));
            attempt = Some(at);
        }
    }
    let whole = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    let own: Vec<&Red> = crates
        .iter()
        .filter(|r| shows(r, &whole, &red))
        .copied()
        .collect();
    Ok(attempt
        .filter(|_| !own.is_empty())
        .map(|at| (units_of(&own), at)))
}

// Whether the prefix of length `k` holds the crate at `dir`.
fn held(snap: &Snap, k: usize, dir: &str) -> bool {
    let at = format!("{}:{dir}", snap.chain[k - 1]);
    git(snap.tree, &["rev-parse", "-q", "--verify", &at]).is_some()
}

// The crates that answer `crates`, each once: those a unit names, and the one of the snapshot's red crates that holds a failing test's file.
fn dirs<'a>(reds: &'a [Red], crates: &[&'a Red]) -> Vec<&'a String> {
    let mut dirs: Vec<&String> = Vec::new();
    for r in crates {
        let holds = |d: &&String| r.test_file().is_some_and(|f| Path::new(f).starts_with(d));
        let of_file = reds.iter().flat_map(Red::probed_crates).filter(holds);
        for d in r.probed_crates().iter().chain(of_file) {
            if !dirs.contains(&d) {
                dirs.push(d);
            }
        }
    }
    dirs
}
