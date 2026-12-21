// A TIP BROUGHT ONTO `origin/main` (red's doc; split into decider and actor by 491 T18, plan D1): the lane's tree checked out at the
// tip, which stands where the tip holds main; else main's copies of the tip's own changes taken by their steps (489 T84), git's one
// merge of main, a merge stopped on a feature's archive alone finished by the archive's rule (464 T133), and a file git cannot merge
// settled by the rules main is taken into `staging` by (495 T29) - each tried in that order, the first that ends clean bringing it
// on; none, the tree put back. What each rule does is its own crate's (`take_main`, `pull_archive`), run by the actor and read as
// its outcome.

use std::path::Path;

use l7r_gate_land_base::branches::short;
use l7r_gate_land_carry::take_main::base::{merge_onto, Based};
use l7r_gate_land_carry::take_main::copies;

use super::{clean, head, holds};
use crate::run::git;
use crate::run::seam::{drive, Action};

// What the actor does, one call each; its outcome is whether it ended clean.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::run) enum Do {
    // the tree checked out, detached, at the tip
    Checkout,
    // whether the tip holds main
    Holds,
    // whether main holds copies of the tip's own changes
    Copies,
    // main brought on by the taking's rules (`merge_onto`), each copy by its steps
    Rules,
    // git's one merge of main
    Merge,
    // a merge stopped on the archive alone, finished by its rule
    Archive,
    // the tree put back
    Clean,
}

// THE DECIDER: the next call after `outs`, or whether the tip was brought on.
pub(in crate::run) fn next(outs: &[bool]) -> Action<Do, bool> {
    let mut at = outs.iter().copied();
    let mut ask = |d: Do| at.next().ok_or(d);
    match brought(&mut ask) {
        Ok(end) => Action::End(end),
        Err(d) => Action::Do(d),
    }
}

// The module's doc as calls asked in order: `ask` answers each call already made, and stops at the first not made yet.
fn brought(ask: &mut impl FnMut(Do) -> Result<bool, Do>) -> Result<bool, Do> {
    if !ask(Do::Checkout)? {
        return Ok(false);
    }
    if ask(Do::Holds)? || (ask(Do::Copies)? && ask(Do::Rules)?) {
        return Ok(true);
    }
    if ask(Do::Merge)? || ask(Do::Archive)? {
        return Ok(true);
    }
    ask(Do::Clean)?;
    if ask(Do::Rules)? {
        return Ok(true);
    }
    ask(Do::Clean)?;
    Ok(false)
}

// `tree` brought onto `origin/main` at `tip` (the module's doc): main read once, as the tree stands on it, each call by [`act`].
// False where none of the ways ends clean (the tree put back).
pub(in crate::run) fn onto_main(tree: &Path, tip: &str) -> bool {
    let main = head(tree);
    drive(&(), |(), outs| next(outs), |d| Ok(act(tree, tip, &main, d))).unwrap_or(false)
}

// THE ACTOR: one call, whether it ended clean; no `if` over the repository's state.
fn act(tree: &Path, tip: &str, main: &str, d: Do) -> bool {
    match d {
        Do::Checkout => git(tree, &["checkout", "-q", "--detach", tip]).0 == Some(0),
        Do::Holds => holds(tree, "HEAD", main),
        Do::Copies => copies::any(tree, main, "HEAD"),
        Do::Rules => matches!(merge_onto(tree, main, tip), Ok(Based::Merged { .. })),
        Do::Merge => {
            let msg = format!(
                "lane: origin/main {} merged into {}",
                short(main),
                short(tip)
            );
            let args = ["merge", "-q", "--no-ff", "--no-edit", "-m", &msg, main];
            git(tree, &args).0 == Some(0)
        }
        Do::Archive => l7r_gate_land_carry::pull_archive::finish(tree).is_ok(),
        Do::Clean => {
            clean(tree);
            true
        }
    }
}

#[cfg(test)]
mod tests;
