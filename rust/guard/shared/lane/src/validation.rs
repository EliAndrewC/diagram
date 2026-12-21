// THE VALIDATION SWITCH (489 T08; the GM 2026-12-17, specs/489-lane-builder-followups-2/request.md: "builders can be started from
// the run list while promotion is turned on, even if validation is turned off ... turning off validation is something that we will
// want to do in the future at other times as well"). The tiers' knob `validation` ([`crate::tiers::VALIDATION`]), recorded with
// its reason as every knob is: `on`, the default, the landing tier as it was; `off`, the landing tier stands still while the rest
// of the lane goes on:
//
// - the lane's runner forms no batch, runs no gate attempt and dispatches no fix-up, tier review or repair of its own (the lane
//   crate's `lane_snapshot::run::step`, `runner::work`'s resume, `moves::sweep`'s fix-up restart) - an open batch PARKED as it stands, its
//   lines untouched, and resumed by the first runner to start, or the next step, once the switch is `on` again;
// - the runner still runs, and still briefs and starts the run list's builders (`run-dispatch=runner`, its own thread), and the
//   correctness tier, a runner of its own, still promotes `staging` to `develop`;
// - the readers that wake the session - `make lane`, the heartbeat (`lane_wake::heartbeat`), the Stop rule's `lane_wake::holds`
//   and the watchdog - read a parked batch as no work owed and `origin/main` not moving as no stall, each saying the switch
//   ([`said`]) where it names the lane's state. A DELIBERATE STOP, as 477 T750 reads a recorded hold or pause: one line naming it,
//   its reason and age, and no Stop held for it - the two kept in one form.
//
// Its reader lives here because the pool-idle Stop guard and the heartbeat read it too, and the guard reaches no gate crate.
// GUARD_EDIT_OK: feature 489 T08 - adding an operation, the validation switch's reader

use std::path::Path;

use crate::tiers;

// Is the landing tier's validation switched off in the clone whose git common directory is `common`: its record reads
// `validation` `off`. A record that does not read is `on` - the landing tier as it was, the rule before the knob.
#[must_use]
pub fn off(common: &Path) -> bool {
    tiers::value(&tiers::clone_of(common), tiers::VALIDATION).is_ok_and(|v| v == "off")
}

// The switch said at `now` (seconds since the epoch) where it is off: its age, who set it and why, as a hold is said
// (`crate::lane_hold::Hold::said`); none where it is on.
#[must_use]
pub fn said(common: &Path, now: f64) -> Option<String> {
    if !off(common) {
        return None;
    }
    let e = tiers::entry(&tiers::clone_of(common), tiers::VALIDATION).unwrap_or_default();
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
