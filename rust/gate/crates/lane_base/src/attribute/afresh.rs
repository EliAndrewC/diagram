// A red asked again with no kept green answering for it. A kept green is keyed by what the crate or the suite is built from and
// declares it reads, which holds nothing of the host: a test that reads the host's `/proc` may be red now, on this machine, while
// its green stands. So a run that asks whether a red is there without the changes it is charged to stands on none, or the red of the
// host is blamed on a change. Both tiers read their runs here (`lane_tier`'s `snapshot/red.rs` and `red/tip.rs`, `lane_snapshot`'s
// `red/bisect/gate.rs`).

use std::path::Path;

use super::{Red, Rerun};

// The word that has `make`'s Rust runs stand on no kept green.
pub const FRESH: &str = "KARO_RUST_FRESH=1";

// The target that runs the tests of the crate at `dir` afresh.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.asked_afresh
#[must_use]
pub fn probe(dir: &str) -> String {
    format!("rust-test CRATE={dir} {FRESH}")
}

// The target that runs the hook suites of `guards` alone: nothing differs from `HEAD`, so no suite is picked but the named, which
// stand on no stamp.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.asked_afresh
#[must_use]
pub fn suites_alone(guards: &[String]) -> String {
    format!("hooks-test HOOKS_OWN=HEAD HOOKS_NAMED={}", guards.join(","))
}

// The crates and the hook suites a red is asked again over, each once, in the order its units name them.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Afresh {
    pub crates: Vec<String>,
    pub suites: Vec<String>,
    // Whether their runs answer every unit asked about; false where there is none.
    pub whole: bool,
}

impl Afresh {
    // What answers `asked`, a unit's red each or none where the unit was read as no red, asked of the crates `tree` holds.
    #[must_use]
    pub fn of<'a>(asked: impl IntoIterator<Item = Option<&'a Red>>, tree: &Path) -> Self {
        let mut out = Self {
            whole: true,
            ..Self::default()
        };
        for red in asked {
            let (into, more) = match red.and_then(|r| r.rerun(tree)) {
                Some(Rerun::Crates(dirs)) => (&mut out.crates, dirs),
                Some(Rerun::Suite(guard)) => (&mut out.suites, vec![guard]),
                None => {
                    out.whole = false;
                    continue;
                }
            };
            for m in more {
                if !into.contains(&m) {
                    into.push(m);
                }
            }
        }
        out.whole &= !(out.crates.is_empty() && out.suites.is_empty());
        out
    }

    // These runs in `tree`, less the crates it does not hold, whose units they then do not answer.
    #[must_use]
    pub fn held_by(mut self, tree: &Path) -> Self {
        let named = self.crates.len();
        self.crates.retain(|c| tree.join(c).is_dir());
        self.whole &= self.crates.len() == named;
        self
    }

    // The `make` targets that run them.
    #[must_use]
    pub fn targets(&self) -> Vec<String> {
        let mut out: Vec<String> = self.crates.iter().map(|c| probe(c)).collect();
        if !self.suites.is_empty() {
            out.push(suites_alone(&self.suites));
        }
        out
    }
}
