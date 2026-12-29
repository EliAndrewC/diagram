// Which runner a supervisor watches, its lock and the events it writes. They are apart from the supervisor itself
// (`rust/gate/crates/lane_runner/src/runner/supervise.rs`, which holds the rules) so that the wake and the watchdog can read them
// without building on the runner.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::{check_lock, locks, log};

// The event of a supervisor's restart line. The tier's revive writes the same event; a supervisor's line is told by its
// `supervisor`.
pub const RESTART: &str = "restart";

// The event of a supervisor's line once it has restarted its runner as often as it may.
pub const GAVE_UP: &str = "gave-up";

// Which runner a supervisor watches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    // The lane's runner (`lane --work`).
    Lane,
    // The correctness tier's runner (`lane --work --tier check`).
    Check,
}

// The supervisor's own lock under the git common directory `common`.
#[must_use]
pub fn lock_path(common: &Path, which: Which) -> PathBuf {
    // the names are the guard crates', which read these locks too (`karo_lane::lane_wake::runner_restarting`)
    common.join(log::DIR).join(match which {
        Which::Lane => karo_lane::lane_wake::SUPERVISE_LOCK,
        Which::Check => karo_lane::lane_wake::SUPERVISE_CHECK_LOCK,
    })
}

// Whether a supervisor of `which` holds its lock.
#[must_use]
pub fn held(common: &Path, which: Which) -> bool {
    locks::held_at(&lock_path(common, which))
}

impl Which {
    // The word on the command line and in the lock's name: `lane` or `check`.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "lane" => Some(Self::Lane),
            "check" => Some(Self::Check),
            _ => None,
        }
    }

    // The word [`Which::parse`] reads.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Lane => "lane",
            Self::Check => "check",
        }
    }

    // The runner in words.
    #[must_use]
    pub fn said(self) -> &'static str {
        match self {
            Self::Lane => "the lane's runner",
            Self::Check => "the correctness tier's runner",
        }
    }

    // The runner's own lock.
    #[must_use]
    pub fn runner_lock(self, common: &Path) -> PathBuf {
        match self {
            Self::Lane => locks::lock_path(common),
            Self::Check => check_lock::lock_path(common),
        }
    }

    // The runner's command line, `launcher` first.
    #[must_use]
    pub fn words(self, launcher: &Path, common: &Path) -> Vec<String> {
        match self {
            Self::Lane => locks::argv(launcher, common),
            Self::Check => check_lock::argv(launcher, common),
        }
    }

    // This runner's lines of the lane's log `all`: the tier's (`"tier": "check"`) or the lane's (none).
    #[must_use]
    pub fn own(self, all: &[Value]) -> Vec<Value> {
        all.iter()
            .filter(|l| (l["tier"] == crate::tier::TIER) == (self == Self::Check))
            .cloned()
            .collect()
    }

    // A line of this runner's on the lane's log, `tier` set for the correctness tier's.
    //
    // # Errors
    //
    // The log did not take the line.
    pub fn append(self, common: &Path, event: &str, mut fields: Value) -> Result<(), String> {
        if self == Self::Check {
            fields["tier"] = json!(crate::tier::TIER);
        }
        fields["supervisor"] = json!(self.name());
        log::append(
            common,
            &karo_gate_core::record::repo::utc_now(),
            event,
            &fields,
        )
    }
}

#[cfg(test)]
mod tests;
