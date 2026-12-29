// Brings a tip onto `origin/main` in the lane's tree. The tree is checked out at the tip, and that is all where the tip holds
// main. Otherwise these are tried in order, and the first that ends clean brings the tip on:
//
// 1. where main holds copies of the tip's own changes, the steps that take each copy (git's one merge of main can conflict on
//    them);
// 2. git's one merge of main;
// 3. where that merge stopped on a feature's archive alone, the archive's own rule finishes it;
// 4. the rules by which main is taken into `staging`, for a file that git cannot merge.
//
// Where none does, the merge is aborted and the tree is left at the tip. The rules are those of `rust/gate/crates/land_carry`
// (`take_main`, `pull_archive`); the actor runs each and reads only whether it ended clean.

use std::path::Path;

use karo_gate_land_base::branches::short;
use karo_gate_land_carry::take_main::base::{merge_onto, Based};
use karo_gate_land_carry::take_main::copies;

use super::{clean, head, holds};
use crate::run::git;
use crate::run::seam::{drive, Action};

// What the actor does, one call each; its outcome is whether it ended clean.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Do {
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

// The next call after `outs`, or whether the tip was brought on.
#[must_use]
pub fn next(outs: &[bool]) -> Action<Do, bool> {
    let mut at = outs.iter().copied();
    let mut ask = |d: Do| at.next().ok_or(d);
    match brought(&mut ask) {
        Ok(end) => Action::End(end),
        Err(d) => Action::Do(d),
    }
}

// The order of the file's opening comment, as calls. `ask` answers each call already made and stops at the first not made yet.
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

// Brings `tree` onto `origin/main` at `tip`. Main is read once, from where the tree stands, so the tree must stand on it. False
// where the tip cannot be checked out or none of the ways ends clean.
#[must_use]
pub fn onto_main(tree: &Path, tip: &str) -> bool {
    let main = head(tree);
    drive(&(), |(), outs| next(outs), |d| Ok(act(tree, tip, &main, d))).unwrap_or(false)
}

// The actor: one call, and whether it ended clean.
fn act(tree: &Path, tip: &str, main: &str, d: Do) -> bool {
    match d {
        Do::Checkout => git(tree, &["checkout", "-q", "--detach", tip]).0 == Some(0),
        Do::Holds => holds(tree, "HEAD", main),
        // PROCESS: MAIN_COPIES_TAKEN_BY_STEPS.every_taking_asks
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
        Do::Archive => karo_gate_land_carry::pull_archive::finish(tree).is_ok(),
        Do::Clean => {
            clean(tree);
            true
        }
    }
}

#[cfg(test)]
mod tests;
