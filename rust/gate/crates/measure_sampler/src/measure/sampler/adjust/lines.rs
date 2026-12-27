// The lines and waits of the sampler's rule that are settings: each is a row of `docs/settings/knobs.json`, read from the record at every
// sample, so that a change takes effect at the next one. Each constant is its row's default, kept where the record does not read.
//
// PROCESS: MEASURED_MAX_BUILDERS.stepped_by_sampler

use std::path::Path;

use l7r_lane_facts::knobs;

// Another container's CPU, cores, past which it is busy. GUESS: a build uses many cores, a session at rest a fraction of one.
pub const OTHER_CPU_CORES: f64 = 2.0;
// The seconds no other container may be busy before a step up. The GM's start (2026-12-21): "five minutes instead of 10".
// PROCESS: MEASURED_MAX_BUILDERS.stepped_by_sampler
pub const QUIET_S: u64 = 300;
// The fewest seconds between two steps. The GM's start, as [`QUIET_S`]: an avg300 needs about five minutes to show a step.
// PROCESS: MEASURED_MAX_BUILDERS.stepped_by_sampler
pub const STEP_GAP_S: u64 = 300;

// The lines and waits as set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lines {
    // [`OTHER_CPU_CORES`]: the knob `other-cpu-cores`.
    pub other_cores: f64,
    // [`QUIET_S`]: `other-quiet-s`.
    pub quiet_s: u64,
    // [`STEP_GAP_S`]: `step-gap-s`.
    pub gap_s: u64,
}

impl Lines {
    // Each at its default.
    pub const UNSET: Self = Self {
        other_cores: OTHER_CPU_CORES,
        quiet_s: QUIET_S,
        gap_s: STEP_GAP_S,
    };

    // The record's in the clone whose git common directory is `common`.
    #[must_use]
    pub fn of(common: &Path) -> Self {
        let number = |name: &str, unset: f64| knobs::number(common, name, unset);
        let seconds =
            |name: &str, unset: u64| l7r_lane::tiers::seconds(common, name).unwrap_or(unset);
        Self {
            other_cores: number("other-cpu-cores", OTHER_CPU_CORES),
            quiet_s: seconds("other-quiet-s", QUIET_S),
            gap_s: seconds("step-gap-s", STEP_GAP_S),
        }
    }

    // The longest window any reading of the rule is held for, seconds: how far back the history is kept.
    #[must_use]
    pub fn longest(&self) -> u64 {
        [super::MEM_UP_S, super::PIDS_UP_S, super::SLOT_RATE_S]
            .into_iter()
            .fold(self.quiet_s, u64::max)
    }
}
