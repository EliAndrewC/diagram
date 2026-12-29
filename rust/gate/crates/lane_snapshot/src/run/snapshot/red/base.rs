// A placed red asked of `origin/main` alone, before the changes it is placed on are ejected ([`super::step`], which orders the
// calls). The record places a red by files: a change that touched the red crate is charged with it, and nothing it reads says that
// the crate is green without the change. A test that reads the host may be red now on any tree, and main may be red itself. So the
// base is run over the red's own crates and hook suites, afresh (`attribute::afresh`), as the bisection's base is ([`super::bisect`]),
// but never with `make done`: a unit that no such run answers (a lint, a coverage gap, a review's finding, a crate the base lacks)
// is its change's.
//
// A unit is the base's where the run on the base is red and shows it ([`attribute::shown`]).

use karo_gate_lane_batch::run::fixup::head::Lint;

use super::bisect::{base_red, gate};
use super::{head, Snap, ASKS};
use crate::ask::ATTEMPTS;
use crate::attribute::afresh::Afresh;
use crate::attribute::{self, Verdict};
use crate::log;
use crate::run::{bring, HandIn, Lane, Redden};
use std::path::Path;

// Those of `units` that a run of crates or suites answers over the crates `tree` holds.
pub(super) fn answered(r: &Redden, units: &[String], tree: &Path) -> Vec<String> {
    let runs = |u: &&String| {
        let red = r.reds.iter().find(|x| x.unit == **u);
        Afresh::of([red], tree).held_by(tree).whole
    };
    units.iter().filter(runs).cloned().collect()
}

// The lane's tree brought to `origin/main`: its tip.
pub(super) fn brought(l: &Lane, s: &Snap) -> Result<String, String> {
    bring(l, s.id)?;
    Ok(head(s.tree))
}

// The red `r` read as red in `units` alone.
pub(super) fn over(r: &Redden, units: &[String]) -> Redden {
    Redden {
        n: r.n,
        attempt: r.attempt.clone(),
        units: units.to_vec(),
        reds: r.reds.clone(),
        one_pass: Vec::new(),
        verdict: Verdict::Unplaced,
        review: Vec::new(),
        own: Vec::new(),
        stray: Verdict::Unplaced,
        lint: Lint::default(),
    }
}

// Those of one change's `units` that the base, at `main` in the lane's tree, is red in too: one run, counted in `runs`, or none
// where no unit can be asked.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.develop_asked_first
pub(super) fn asked(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    r: &Redden,
    (main, units): (&str, &[String]),
    runs: &mut usize,
) -> Result<Vec<String>, String> {
    let run = |red: &Redden, n: usize| gate(l, s.id, s.tree, todo, &[], main, (0, n), (&[], red));
    asked_by(l, s, r, units, runs, &run)
}

// [`asked`], its run made by `run`, the caller's: whether the base is green in the red it is given, as the run of that number,
// whose output is that run's attempt file.
fn asked_by(
    l: &Lane,
    s: &Snap,
    r: &Redden,
    units: &[String],
    runs: &mut usize,
    run: &dyn Fn(&Redden, usize) -> Result<bool, String>,
) -> Result<Vec<String>, String> {
    let mut of = answered(r, units, s.tree);
    if of.is_empty() {
        return Ok(of);
    }
    *runs += 1;
    if run(&over(r, &of), *runs)? {
        return Ok(Vec::new());
    }
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    let kept = l.common.join(log::DIR).join(ATTEMPTS);
    let now = read(&kept.join(format!("{}-{runs}.log", s.id)));
    let whole = read(Path::new(&r.attempt));
    of.retain(|u| attribute::shown(&whole, &now, u));
    Ok(of)
}

// The batch's end line where every placed unit is the base's, at `main`: main's one repair over `units`, no change ejected.
pub(super) fn filed(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    r: &Redden,
    (main, units): (&str, &[String]),
) -> Result<String, String> {
    base_red(l, s, todo, main, &over(r, units), &ASKS)
}

#[cfg(test)]
mod tests;
