// The map-work switch: the map code left out of the checks while only the process tooling is worked. The tiers' knob `map-work`
// ([`crate::tiers::MAP_WORK`]), read from the switch record's home as every knob is: `on`, the default, leaves every check whole;
// `off` leaves the map-only crates, which the project's list `held-crates` names (`rust/gate/crates/rustc/src/rustc/held_crates.rs`),
// out of the Rust checks (the crates a run takes, builder-checks' built-on compile, the lane's tiers) and skips the process paths that build or run them (make
// quick's `building-maps building-programs --check`, the landing's and the push's work-budget review, render-sync's maps), each skip
// saying the switch's name. Never `rust/browser`, `rust/embed` or the gate crates `pool`, `registry`, `research` and `core`, which
// `l7r-gate` builds or runs. The map crates' text is still read: a delta of their comments alone still runs house-style and the
// citation checks, which build nothing.
//
// PROCESS: HELD_CODE_LEFT_UNCHECKED.text_still_checked

use std::path::Path;

use crate::tiers;
use l7r_lane_facts::knobs;

// Is the map work switched off for the tree holding `path`: its clone's record reads `map-work` `off`. No git directory, or a
// record that does not read, is `on` - every check whole.
// PROCESS: HELD_CODE_LEFT_UNCHECKED.no_record_is_on
#[must_use]
pub fn off_at(path: &Path) -> bool {
    knobs::common_of(path).is_some_and(|common| {
        knobs::value(&knobs::clone_of(&common), tiers::MAP_WORK).is_ok_and(|v| v == "off")
    })
}

// The line a skip prints: `what` was skipped, the switch named and how to turn it back on.
//
// PROCESS: HELD_CODE_LEFT_UNCHECKED.skip_named
#[must_use]
pub fn skipped(what: &str) -> String {
    format!(
        "map-work off: {what} skipped (477 T697; make tiers SET={}=on REASON=\"<why>\" restores it)",
        tiers::MAP_WORK
    )
}

#[cfg(test)]
mod tests;
