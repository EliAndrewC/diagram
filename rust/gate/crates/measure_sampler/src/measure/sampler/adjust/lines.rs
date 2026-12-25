// The lines and waits of the sampler's rule that are settings: each is a row of `docs/settings/knobs.json`, read from the record at every
// sample, so that a change takes effect at the next one. Each constant is its row's default, kept where the record does not read.
//
// PROCESS: MEASURED_MAX_BUILDERS.stepped_by_sampler

use std::path::Path;

use l7r_lane_facts::knobs;

// Another container's CPU, cores, past which it is busy. GUESS: a build uses many cores, a session at rest a fraction of one.
pub const OTHER_CPU_CORES: f64 = 2.0;
// The host's io full avg300, percent, over which the count steps down once it has stayed so [`HOST_DOWN_S`]. GUESS.
pub const HOST_DOWN_PCT: f64 = 5.0;
// The seconds the host's io must stay over [`HOST_DOWN_PCT`]. GUESS.
pub const HOST_DOWN_S: u64 = 600;
// The host's io full avg300, percent, under which the count may step back up. GUESS.
pub const HOST_UP_PCT: f64 = 3.0;
// The seconds the host's io must stay under [`HOST_UP_PCT`]. The GM's start (2026-12-21), half of the twenty minutes before it.
// PROCESS: MEASURED_MAX_BUILDERS.stepped_by_sampler
pub const HOST_UP_S: u64 = 600;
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
    // [`HOST_DOWN_PCT`]: `host-io-down-pct`.
    pub down_pct: f64,
    // [`HOST_DOWN_S`]: `host-io-down-s`.
    pub down_s: u64,
    // [`HOST_UP_PCT`]: `host-io-up-pct`.
    pub up_pct: f64,
    // [`HOST_UP_S`]: `host-io-up-s`.
    pub up_s: u64,
    // [`QUIET_S`]: `other-quiet-s`.
    pub quiet_s: u64,
    // [`STEP_GAP_S`]: `step-gap-s`.
    pub gap_s: u64,
}

impl Lines {
    // Each at its default.
    pub const UNSET: Self = Self {
        other_cores: OTHER_CPU_CORES,
        down_pct: HOST_DOWN_PCT,
        down_s: HOST_DOWN_S,
        up_pct: HOST_UP_PCT,
        up_s: HOST_UP_S,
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
            down_pct: number("host-io-down-pct", HOST_DOWN_PCT),
            down_s: seconds("host-io-down-s", HOST_DOWN_S),
            up_pct: number("host-io-up-pct", HOST_UP_PCT),
            up_s: seconds("host-io-up-s", HOST_UP_S),
            quiet_s: seconds("other-quiet-s", QUIET_S),
            gap_s: seconds("step-gap-s", STEP_GAP_S),
        }
    }

    // The longest window any reading of the rule is held for, seconds: how far back the history is kept.
    #[must_use]
    pub fn longest(&self) -> u64 {
        use super::{MEM_UP_S, PIDS_UP_S, SLOT_DOWN_S, SLOT_RATE_S, SLOT_UP_S};
        let fixed = [MEM_UP_S, PIDS_UP_S, SLOT_DOWN_S, SLOT_RATE_S, SLOT_UP_S];
        let set = [self.down_s, self.up_s, self.quiet_s];
        fixed.into_iter().chain(set).max().unwrap_or(self.up_s)
    }
}
