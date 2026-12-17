// THE MAP-WORK SWITCH (477 T697; the GM 2026-12-16, specs/489-lane-builder-followups-2/request.md: "the map code switched off
// while the process work runs"; the split measured by 477 T651, docs/records/measurements/2026-12-16/477-t651-map-split/results.md).
// The tiers' knob `map-work` ([`crate::tiers::MAP_WORK`]), read from the switch record's home as every knob is: `on`, the default,
// leaves every check whole; `off` leaves the map-only crates, `rust/mode_a` and `rust/phases`, out of the Rust checks (the crates a
// run takes, builder-checks' built-on compile, a tree's pre-warm, the lane's tiers) and skips the process paths that build or run
// them (make quick's `mode-a building-programs --check`, the landing's and the push's work-budget review, render-sync's maps), each
// skip saying the switch's name. Never `rust/browser`, `rust/embed` or the gate crates `pool`, `registry`, `research` and `core`,
// which `l7r-gate` builds or runs (T651's table). Their text is still read: a delta of their comments alone still runs house-style
// and the citation checks, which build nothing.
// GUARD_EDIT_OK: feature 477 T697 - adding an operation, the map-work switch's reader

use std::path::Path;

use crate::tiers;

// The crates the switch leaves out, as directories from the repository's top (477 T651: no gate or guard crate builds on either).
pub const MAP_CRATES: [&str; 2] = ["rust/mode_a", "rust/phases"];

// Is the map work switched off for the tree holding `path`: its clone's record reads `map-work` `off`. No git directory, or a record
// that does not read, is `on` - every check whole, the rule before the knob.
#[must_use]
pub fn off_at(path: &Path) -> bool {
    tiers::common_of(path).is_some_and(|common| {
        tiers::value(&tiers::clone_of(&common), tiers::MAP_WORK).is_ok_and(|v| v == "off")
    })
}

// Is `dir`, a crate's directory from the repository's top (a trailing `/` or `/Cargo.toml` allowed), one of [`MAP_CRATES`]?
#[must_use]
pub fn is_map_crate(dir: &str) -> bool {
    let dir = dir.trim_end_matches("Cargo.toml").trim_end_matches('/');
    MAP_CRATES.contains(&dir)
}

// The line a skip prints: `what` was skipped, the switch named and how to turn it back on.
#[must_use]
pub fn skipped(what: &str) -> String {
    format!(
        "map-work off: {what} skipped (477 T697; make tiers SET={}=on REASON=\"<why>\" restores it)",
        tiers::MAP_WORK
    )
}

#[cfg(test)]
mod tests;
