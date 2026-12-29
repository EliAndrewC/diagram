// The trees a search already holds an answer for (`bisect.rs`). `staging`'s first-parent line holds merges that bring nothing
// (`develop` taken back after a filing) and spec-only filings, so a prefix may end where nothing was added to one already run: its
// checks could only say the same again, at the minutes of a whole run. Three answers are taken without a run, on the tree as it would
// be run, its reverts, repairs and cures applied:
//
// - The same tree as one run in this search: that run's answer. The snapshot is one of them, red with nothing applied, and so is
//   `develop`, green, on which the search rests (`red.rs`, step 4). A merge that brought a change has another tree, and is run.
// - A tree that differs from a green one in spec-only paths alone (`fast_track::spec_only`, what a filing takes to `develop`
//   unrun): green. Not where the snapshot itself differs from that green tree in no more: the red is then a filing's, and only a
//   run tells which.
// - A tree that differs from a red one in nothing that the red one's failing crates rest on (`rustc_base`'s `built.rs`): red, for the
//   same tests fail again. Asked only where failing Rust tests are all that run was red in, and of every crate that failed, so that the
//   output taken names no red the prefix lacks. Of 18 prefixes run from 2026-12-20 to 2026-12-27 it answers 6, all red when run, 19 of
//   72 minutes (`docs/process/RED_BATCH_SEARCH/measurements/2026-12-27/standalone-s2081-red-stands/results.md`).
//
// A red's inputs are the greens' of `rustc/kept.rs`, so a test that reads what its crate does not declare misleads both. That is
// no more than the search takes for granted already, a red prefix making every longer one red.

use std::cell::RefCell;
use std::path::Path;

use karo_gate_land_filing::fast_track::spec_only;
use karo_gate_lane_base::attribute::{cases, Case};
use karo_gate_rustc_base::built::rests_on;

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
        let moved =
            |from: &str, to: &str| git(dir, &["diff", "--no-renames", "--name-only", from, to]);
        let filed = |from: &str, to: &str| {
            moved(from, to).is_some_and(|names| names.lines().all(spec_only))
        };
        runs.iter()
            .find(|k| k.tree == tree)
            .or_else(|| {
                runs.iter().rev().find(|k| {
                    k.came == Ran::Green && filed(&k.tree, tree) && !filed(&k.tree, &self.whole)
                })
            })
            .or_else(|| {
                runs.iter().find(|k| {
                    let red = failed(k);
                    !red.is_empty()
                        && moved(&k.tree, tree).is_some_and(|names| {
                            let names: Vec<&str> = names.lines().collect();
                            !red.iter().any(|c| rests_on(dir, c, &names))
                        })
                })
            })
            .cloned()
    }
}

// The line of `rust` for each crate that failed its tests or did not build them.
const FAILED: &str = "rust-checks: test FAILED on ";

// PROCESS: RED_BATCH_SEARCH.red_stands_where_crates_unmoved
// The crates a red run failed in, where failing Rust tests are all it was red in; else none.
fn failed(k: &Known) -> Vec<&str> {
    let named = cases(&k.output);
    if k.came != Ran::Red || !k.checked.one() || !named.iter().all(Case::is_test) {
        return Vec::new();
    }
    let red: Vec<&str> = k
        .output
        .lines()
        .filter_map(|l| l.strip_prefix(FAILED))
        .map(str::trim)
        .collect();
    // each crate by a test of its own: one that did not build names none
    let told = |c: &&str| named.iter().any(|t| t.is_of(&format!("{c} test")));
    if red.iter().all(told) {
        red
    } else {
        Vec::new()
    }
}
