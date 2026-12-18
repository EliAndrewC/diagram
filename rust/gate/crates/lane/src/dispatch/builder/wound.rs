// A FIX-UP OWED UNDER A WIND-DOWN, BRIEFED AFTER THE RELEASE (feature 477 T751, its plan review): under a wind-down
// (`l7r_shared::lane_hold::winding`) `super::owe_with` starts no fix-up builder - its `owed` line written unmoved, marked [`WOUND`]
// with the brief that would have started it and [`LINE`] the line as it stood. Once no wind-down stands, the runner's sweep after
// every step (`crate::moves::sweep`, the release's runner) briefs each such fix-up whose batch is still open and whose repair no
// later `owed` line answers, through `super::owe_with` on its line as it stood - so a batch parked owing its fix-up reaches its
// builder with no hand brief (the GM 2026-12-16: "why are you having to resume things by hand"). Briefed again once: the new line
// carries no mark. At the knob's default (`lane-dispatch` `session`) that line is the session's, as any fix-up's is.

use std::path::Path;

use serde_json::{json, Value};

use crate::log::{self, Batch};

// The field of a fix-up's `owed` line written under a wind-down: the brief that would have started its builder.
pub const WOUND: &str = "wound_brief";
// The field holding that line's words as they stood before the wind-down's note.
pub const LINE: &str = "wound_line";

// THE BRIEF AFTER THE RELEASE (the module's doc): each wound fix-up of `common`'s open batches briefed through `super::owe_with`
// where no wind-down stands; the `owed` lines written.
#[must_use]
pub fn rewind(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Vec<Value> {
    if l7r_shared::lane_hold::winding(common).is_some() {
        return Vec::new();
    }
    let lines = log::read(common);
    let open: Vec<String> = log::batches(&lines)
        .into_iter()
        .filter(Batch::open)
        .map(|b| b.id)
        .collect();
    let mut made = Vec::new();
    for (i, x) in lines.iter().enumerate() {
        let (Some(brief), Some(batch), Some(repair)) =
            (x[WOUND].as_str(), x["batch"].as_str(), x["repair"].as_str())
        else {
            continue;
        };
        let answered = lines[i + 1..]
            .iter()
            .any(|l| l["event"] == "owed" && l["batch"] == batch && l["repair"] == repair);
        if x["event"] != "owed" || answered || !open.iter().any(|b| b == batch) {
            continue;
        }
        let mut m = x.as_object().cloned().unwrap_or_default();
        for k in ["utc", "event", WOUND, LINE] {
            m.remove(k);
        }
        let said = x[LINE].as_str().unwrap_or_default();
        m.insert(
            "line".to_owned(),
            json!(format!(
                "{said} - briefed after the wind-down's release (477 T751)"
            )),
        );
        if super::owe_with(common, env, (batch, repair), brief, Value::Object(m)).is_ok() {
            made.extend(
                log::read(common)
                    .iter()
                    .rev()
                    .find(|l| l["event"] == "owed" && l["batch"] == batch && l["repair"] == repair)
                    .cloned(),
            );
        }
    }
    made
}
