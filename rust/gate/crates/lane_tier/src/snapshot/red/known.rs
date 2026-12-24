// The trees a search already holds an answer for (`bisect.rs`). `staging`'s first-parent line holds merges that bring nothing
// (`develop` taken back after a filing) and spec-only filings, so a prefix may end where nothing was added to one already run: its
// checks could only say the same again, at the minutes of a whole run. Two answers are taken without a run, on the tree as it would
// be run, its reverts, repairs and cures applied:
//
// - The same tree as one run in this search: that run's answer. The snapshot is one of them, red with nothing applied, and so is
//   `develop`, green, on which the search rests (`red.rs`, step 4). A merge that brought a change has another tree, and is run.
// - A tree that differs from a green one in spec-only paths alone (`fast_track::spec_only`, what a filing takes to `develop`
//   unrun): green. Not where the snapshot itself differs from that green tree in no more: the red is then a filing's, and only a
//   run tells which.

use std::cell::RefCell;
use std::path::Path;

use l7r_gate_land_filing::fast_track::spec_only;

use super::bisect::{Checked, Ran};
use super::{git, Snap};

// A tree's answer: the commit it was run at, what it came to, its checks' exits and its output.
#[derive(Clone)]
pub(super) struct Known {
    pub tree: String,
    pub sha: String,
    pub came: Ran,
    pub checked: Checked,
    pub output: String,
}

// The answers of one search, and the snapshot's tree (empty for a run outside a search).
#[derive(Default)]
pub(super) struct Runs {
    whole: String,
    runs: RefCell<Vec<Known>>,
}

impl Runs {
    // A search's, before its first prefix: `develop` green and the snapshot red.
    pub(super) fn of(snap: &Snap) -> Self {
        let known = |sha: &str, came, code, red: &[String], output| {
            let tree = git(snap.tree, &["rev-parse", &format!("{sha}^{{tree}}")])?
                .trim()
                .to_owned();
            let checked = Checked::said(code, red);
            Some(Known {
                tree,
                sha: sha.to_owned(),
                came,
                checked,
                output,
            })
        };
        let output = std::fs::read_to_string(snap.attempt).unwrap_or_default();
        let whole = known(snap.s, Ran::Red, 1, snap.red, output);
        Self {
            whole: whole.as_ref().map_or_else(String::new, |w| w.tree.clone()),
            // the snapshot first: it ran red, where `develop` is only taken as green
            runs: RefCell::new(
                whole
                    .into_iter()
                    .chain(known(snap.d, Ran::Green, 0, &[], String::new()))
                    .collect(),
            ),
        }
    }

    pub(super) fn add(&self, known: Known) {
        self.runs.borrow_mut().push(known);
    }

    // The answer `tree` takes without a run, asked in the checkout `dir`; none where it is to be run.
    pub(super) fn answer(&self, dir: &Path, tree: &str) -> Option<Known> {
        let runs = self.runs.borrow();
        let filed = |from: &str, to: &str| {
            git(dir, &["diff", "--no-renames", "--name-only", from, to])
                .is_some_and(|names| names.lines().all(spec_only))
        };
        runs.iter()
            .find(|k| k.tree == tree)
            .or_else(|| {
                runs.iter().rev().find(|k| {
                    k.came == Ran::Green && filed(&k.tree, tree) && !filed(&k.tree, &self.whole)
                })
            })
            .cloned()
    }
}
