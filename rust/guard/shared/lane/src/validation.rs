// The validation switch, so that the landing tier can stand still while builders and promotion go on. It is the knob `validation`
// ([`crate::tiers::VALIDATION`]), recorded with its reason as every knob is. At `on`, the default, the landing tier works. At
// `off` it stands still while the rest of the lane goes on:
//
// - the lane's runner forms no batch, runs no gate attempt and dispatches no fix-up, tier review or repair of its own. An open
//   batch is parked as it stands, its lines untouched, and resumed by the first runner to start, or the next step, once the
//   switch is `on` again;
// - the runner still runs, and still briefs and starts the run list's builders where `run-dispatch` is `runner`; and the
//   correctness tier, a runner of its own, still promotes `staging` to `develop`;
// - the readers that wake the session (`make lane`, the heartbeat in `lane_wake::heartbeat`, the Stop rule's `lane_wake::holds`
//   and the watchdog) read a parked batch as no work owed and `origin/main` not moving as no stall, each saying the switch
//   ([`said`]) where it names the lane's state. It is a deliberate stop, said as a recorded hold or pause is: one line with its
//   reason and age, and no Stop held for it.
//
// Its reader lives here because the pool-idle Stop guard and the heartbeat read it too, and the guard reaches no gate crate.

use std::path::Path;

use crate::tiers;
use l7r_lane_facts::knobs;

// Is the landing tier's validation switched off in the clone whose git common directory is `common`: its record reads
// `validation` `off`. A record that does not read is `on`, the default.
//
// PROCESS: VALIDATION_STOPS_APART.landing_tier_stopped
// PROCESS: VALIDATION_STOPS_APART.on_by_default
#[must_use]
pub fn off(common: &Path) -> bool {
    knobs::value(&knobs::clone_of(common), tiers::VALIDATION).is_ok_and(|v| v == "off")
}

// The switch said at `now` (seconds since the epoch) where it is off: its age, who set it and why, as a hold is said
// (`crate::lane_hold::Hold::said`); none where it is on.
//
// PROCESS: VALIDATION_STOPS_APART.switch_said
#[must_use]
pub fn said(common: &Path, now: f64) -> Option<String> {
    if !off(common) {
        return None;
    }
    let e = tiers::entry(&knobs::clone_of(common), tiers::VALIDATION).unwrap_or_default();
    let field = |k: &str, or: &str| e[k].as_str().unwrap_or(or).to_owned();
    let age = l7r_base::iso::parse(&field("utc", "")).map_or_else(
        || "since an unread time".to_owned(),
        |at| format!("{:.0} min", ((now - at).max(0.0) / 60.0).floor()),
    );
    Some(format!(
        "validation is OFF by the switch ({age}, by {}: {})",
        field("who", "an unread setter"),
        field("why", "no reason read")
    ))
}

// How the switch is turned back on, the fix every line of it ends on.
#[must_use]
pub fn restore() -> String {
    format!(
        "make tiers SET={}=on REASON=\"<why>\" resumes it",
        tiers::VALIDATION
    )
}

#[cfg(test)]
mod tests;
