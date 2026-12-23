// PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY
//
// The claims round the landing waits for after its gate, and what waiting cannot cure.

use std::path::Path;

use l7r_base::py_text::strip;
use l7r_records::features::splitlines;

use super::{head, Land};

// How `claims_cure` opens each refusal that waiting cannot end - so the stop names it as such, not as the wait run out.
// PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.stop_names_cure
const CURE_OPENINGS: [&str; 3] = [
    "claims-gate.sh refuses on a finding no check in flight can cure",
    "claims-gate.sh: a claim is owed a check and none is in flight",
    "claims-gate.sh refuses on a claim whose unit was deleted unported",
];

// Where a claims refusal met in the first pass goes: `(false, its cure)`, a stop, when no wait can cure it ([`claims_cure`]),
// else `(true, what it said)`, deferred, since the round beside the gate may still answer it.
// PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.stopped_before_gate
// PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.in_flight_waits
pub(super) fn claims_route(out: &str, said: &str, in_flight: &[String]) -> (bool, String) {
    let cure = claims_cure(out, in_flight);
    if cure.is_empty() {
        (true, said.to_owned())
    } else {
        (false, cure)
    }
}

// Why a claims refusal cannot end by waiting, with the cure - or "" when a check in flight may still answer it. An introduced
// finding is never cured by waiting: it needs an edit, or a round arbiter's accept, which the next `make land` reads. An owed
// claim waits only while a claims check is in flight: with none, nothing is coming, and the landing would wait out its whole
// bound for it.
pub(super) fn claims_cure(out: &str, in_flight: &[String]) -> String {
    let lines: Vec<&str> = splitlines(out)
        .into_iter()
        .map(strip)
        .filter(|l| !l.is_empty() && !l.contains("pre-existing"))
        .collect();
    let introduced: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| l.starts_with("introduced:"))
        .collect();
    let owed: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| l.contains("owed ("))
        .collect();
    // a claim on a deleted `.py` unit no port carried: only the port map and a rekey cure it, never a check
    let unported: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| l.starts_with("unported:"))
        .collect();
    // PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.unported_stops
    if !unported.is_empty() {
        return format!(
            "{} - {}. Each line names its fix: map the unit in docs/settings/claims-ports.json, or carry its `Research:` line onto its port, then `make claims-rekey` (ask:449-phase4-slices Q10) - then run make land again",
            CURE_OPENINGS[2],
            head(&unported.join(" | "), 600)
        );
    }
    // PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.introduced_stops
    if !introduced.is_empty() {
        let also = if owed.is_empty() {
            String::new()
        } else {
            format!(" (also owed: {})", head(&owed.join(" | "), 300))
        };
        return format!(
            "claims-gate.sh refuses on a finding no check in flight can cure - {}{also}. Fix the code or the claim and re-check it, or, for a known drift filed on an open task, `make arbiter-ask SUBJECT=<id> WHY=\"<the rounds>\" REVIEW=claims:<key>` - then run make land again",
            head(&introduced.join(" | "), 600)
        );
    }
    // PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.owed_unchecked_stops
    if !owed.is_empty() && in_flight.is_empty() {
        return format!(
            "claims-gate.sh: a claim is owed a check and none is in flight - {}. Run `make claims-triage` / `make claims-bundle OWED=1`, dispatch the agent on its MANIFEST, record its reply (`make claims-triaged` / `make claims-checked`) - then run make land again",
            head(&owed.join(" | "), 600)
        );
    }
    String::new()
}

// The landing's stop on the claims round: that waiting cannot cure it for a refusal no wait can end ([`claims_cure`]), "did not
// finish" only for the wait run out, so an immediate stop does not read as a wait of 20 minutes.
// PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.stop_names_cure
pub(super) fn claims_stop_line(why: &str) -> String {
    if CURE_OPENINGS.iter().any(|o| why.starts_with(o)) {
        return format!(
            "{}refuses and waiting cannot cure it - nothing landed: {why}",
            super::CLAIMS_STOPPED
        );
    }
    format!(
        "{}did not finish in {:.0} min - nothing landed: {why}",
        super::CLAIMS_STOPPED,
        super::CLAIMS_WAIT_S / 60.0
    )
}

impl Land {
    // The claims checks in flight, in process.
    pub fn in_flight(&self) -> Result<Vec<String>, String> {
        self.inproc.in_flight(&self.root)
    }

    // '' once the claims gate passes and the tree is clean - the claims round recorded and committed beside the gate - else the
    // refusal that still stands: at once when no wait could cure it ([`claims_cure`]), otherwise past the wait's bound.
    // PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.in_flight_waits
    // PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.wait_ends_at_once
    pub(super) fn wait_for_claims(
        &self,
        tasks: &[String],
        dirs: &[&Path],
    ) -> Result<String, String> {
        let ticks = tasks.join(" ");
        let gate = self.script("gates/claims-gate.sh");
        let env = [("L7R_LAND_TICKS", ticks.as_str())];
        let deadline = self.clock.now() + self.claims_wait;
        let mut said = String::new();
        loop {
            let (mut rc, mut out) = self.run(&[&gate], &env)?;
            if !dirs.is_empty()
                && rc != 0
                && (out.contains("carry:") || out.contains("known:"))
                && !["owed (", "introduced:"].iter().any(|w| out.contains(w))
            {
                // a carry is filed, not waited on, in each feature landed
                for d in dirs {
                    self.file_carries(d)?;
                }
                self.file_known()?; // ...and a known drift recorded, not ruled on
                (rc, out) = self.run(&[&gate], &env)?;
            }
            // an escape's record is written to the run records' store, outside the tree, so nothing of the landing's own makes it
            // dirty
            let dirty = self.dirty()?;
            if rc == 0 && dirty.is_empty() {
                return Ok(String::new());
            }
            if rc != 0 {
                let cure = claims_cure(&out, &self.in_flight()?);
                if !cure.is_empty() {
                    return Ok(cure);
                }
            }
            let why = if rc == 0 {
                format!("uncommitted changes: {}", splitlines(&dirty)[0])
            } else {
                format!("claims-gate.sh: {}", l7r_gate_cohort::push::heads(&out))
            };
            if self.clock.now() >= deadline {
                return Ok(why);
            }
            if why != said {
                self.say(&format!(
                    "land: waiting for the claims round before the push - {why}"
                ));
                said = why;
            }
            self.clock.sleep(self.claims_poll);
        }
    }
}

#[cfg(test)]
pub mod tests;
