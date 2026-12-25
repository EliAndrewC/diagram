// Which change brought the red of a prefix that is red with a cure whose base it lacks and without it (`red.rs`'s doc, step 2a).
//
// The search ends on such a prefix where the prefix that holds the cures' base is red too. The red is then brought by its last change
// or by one after it up to that base, since the prefix before it was passed. So the longer prefix is run once more with one change
// reverted, each of them in turn, until a run says that its change brought the red: a run that is not red, or one that names fewer of
// the same failing cases ([`fewer`]).
//
// No run says so where two changes bring one red, where the cure or a later change needs the red change's code, or where a revert does
// not apply. Then no change is charged, and the red is filed as the hand-ins' (`hand_ins.rs`'s `untold`).

use l7r_gate_land_carry::eject_revert;

use super::{
    apply_revert, attempt_of, cases, ejectable, git, prefix, rooted, within, End, Ran, Run, Snap,
    Span, Tier, With,
};
use crate::attribute::{self, Case};
use crate::place::Place;

// The chain index of the change that brought the red, where the search ended on the prefix whose last change is at `found`, one that lacks
// a cure's base; none where no run tells.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.absence_not_charged
pub(super) fn by(t: &Tier, snap: &Snap, with: &With, found: usize) -> Result<Option<usize>, End> {
    let base = rooted(with.cures, found + 1);
    let said = |run| std::fs::read_to_string(attempt_of(snap, base, run)).unwrap_or_default();
    let whole = cases(&said(Run::Search));
    for i in (found..base).filter(|i| ejectable(snap.tree, &snap.chain[*i], with.lane)) {
        let Some(without) = without(t, snap, with.spans, (i, base))? else {
            continue;
        };
        let spans = [with.spans, &[without]].concat();
        let less = With {
            spans: &spans,
            ..*with
        };
        let run = Run::Without(i);
        if prefix(t, snap, &less, base, run)?.0 != Ran::Red {
            return Ok(Some(i));
        }
        let now = said(run);
        let reds = attribute::reds(&[], ("", ""), &Place::read(snap.tree, &[]), &now);
        let units: Vec<String> = reds.into_iter().map(|r| r.unit).collect();
        if fewer(&whole, &cases(&now), &units) {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

// The change at chain index `i` taken out of the prefix of length `base`, as a span whose revert is a commit on no branch, made on that
// prefix with its own spans' reverts. None where it does not come out.
fn without(
    t: &Tier,
    snap: &Snap,
    spans: &[Span],
    (i, base): (usize, usize),
) -> Result<Option<Span>, String> {
    let c = &snap.chain[i];
    let tree = (t.tree)(&snap.chain[base - 1])?;
    for (_, e, _, r) in within(spans, base) {
        apply_revert(&tree, e, r)?;
    }
    let saved = |on: &str| {
        let id = git(&tree, &["write-tree"])?;
        let said = "the prefix without one change";
        let made = git(&tree, &["commit-tree", id.trim(), "-p", on, "-m", said])?;
        Some(made.trim().to_owned())
    };
    let revert = saved("HEAD").and_then(|held| {
        let _ = git(&tree, &["reset", "-q", "--hard", &held]);
        let out = eject_revert::one(&tree, &held, c, &[]);
        matches!(out, Ok(Ok(()))).then(|| saved(&held)).flatten()
    });
    let _ = git(&tree, &["revert", "--quit"]);
    let _ = git(&tree, &["reset", "-q", "--hard"]);
    Ok(revert.map(|r| (i, c.clone(), base, r)))
}

// Whether a run red in `units` and in the cases `now` shows less red than the one with the cases `whole`: `now` is some of them and not
// all, so the change left out of it brought the rest. A unit red with no case may hide one, as where a crate no longer builds.
fn fewer(whole: &[Case], now: &[Case], units: &[String]) -> bool {
    !now.is_empty()
        && units.iter().all(|u| now.iter().any(|c| c.is_of(u)))
        && now.iter().all(|c| whole.contains(c))
        && now.len() < whole.len()
}

#[cfg(test)]
mod tests;
