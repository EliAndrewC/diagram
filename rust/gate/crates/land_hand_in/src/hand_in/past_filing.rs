// A FILING SENDS NO HAND-IN BACK (501 T91). Of the 922 moves of `staging` in two days 531 changed `specs/` alone, most of them tasks filed
// for some other feature (`docs/records/measurements/2026-12-22/501-t91-hand-in-turns/results.md`), and each one that met a hand-in at
// its swap cost it a whole carry: the work applied again, its records, its tick and its commit made again. Where the move changes
// nothing the hand-in reads ([`unread`]), its commit is made again on the new tip with the same change and message, by git's merge of
// the two trees alone, and the swap tried at once. It is one carry of `HAND_IN_TRIES`, whichever way it was made.
//
// Anything else - code, a document, the hand-in's own feature, a git step that fails - goes the whole way round (`staged::carried`).

use std::collections::BTreeSet;
use std::time::SystemTime;

use l7r_gate_core::spec_dir;

use super::super::unfinished::{git, lines};
use super::staged::HAND_IN_TRIES;
use super::{must, stepped, Hand};

// Whether a hand-in whose commit changes `work` reads none of the paths `moved` that `staging`'s move changed: each stands under
// `specs/`, in a feature the work does not touch - its tick, its plan and its lint read their own features' files - or is a file of no
// feature the work does not change.
fn unread(moved: &[String], work: &[String]) -> bool {
    let features: BTreeSet<&str> = work
        .iter()
        .filter_map(|p| Some(spec_dir::feature_of(p)?.0))
        .collect();
    moved.iter().all(|p| {
        spec_dir::under(p)
            && match spec_dir::feature_of(p) {
                Some((feature, _)) => !features.contains(feature),
                None => !work.contains(p),
            }
    })
}

// The commit `sha`, whose swap was lost to `tip`, made again on `tip`, the tree standing on it; none where the whole carry is owed.
pub(super) fn carried(hand: &mut Hand, sha: &str, tip: &str) -> Option<String> {
    if hand.tries == HAND_IN_TRIES {
        return None;
    }
    let began = SystemTime::now();
    let again = made(hand, sha, tip).ok().flatten()?;
    stepped(hand.f, "carry", began, 0);
    hand.tries += 1;
    tip.clone_into(&mut hand.base);
    Some(again)
}

fn made(hand: &Hand, sha: &str, tip: &str) -> Result<Option<String>, String> {
    let tree = &hand.tree;
    let changed = |to: &str| {
        must(
            tree,
            &["diff", "--no-renames", "--name-only", &hand.base, to],
        )
        .map(|o| lines(&o))
    };
    if !unread(&changed(tip)?, &changed(sha)?) {
        return Ok(None);
    }
    let base = format!("--merge-base={}", hand.base);
    let (rc, files) = git(tree, &["merge-tree", "--write-tree", &base, tip, sha])?;
    if rc != 0 {
        return Ok(None);
    }
    let message = must(tree, &["log", "-1", "--format=%B", sha])?;
    let again = must(
        tree,
        &["commit-tree", files.trim(), "-p", tip, "-m", &message],
    )?;
    must(tree, &["checkout", "-q", "--detach", &again])?;
    Ok(Some(again))
}

#[cfg(test)]
mod tests;
