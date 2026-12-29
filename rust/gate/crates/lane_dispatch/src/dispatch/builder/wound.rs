// A fix-up owed under a wind-down, briefed after the release. Under a wind-down (`karo_lane::lane_hold::winding`)
// `super::owe_with` starts no fix-up builder: it writes the `owed` line unmoved, with the brief that would have started one
// ([`WOUND`]) and the line as it stood ([`LINE`]). Once no wind-down stands, the runner's sweep after every step
// (`crate::moves::sweep`) briefs each such fix-up whose batch is still open and whose repair no later `owed` line answers,
// through `super::owe_with` on its line as it stood, so nobody has to resume the batch by hand. It is briefed again only once,
// since the new line answers the marked one and carries no mark itself. Where the knob `lane-dispatch` is `session`, that new
// line is the session's to act on, as any fix-up's is.

use std::path::Path;

use serde_json::{json, Value};

use crate::log::{self, Batch};

// The field of a fix-up's `owed` line written under a wind-down: the brief that would have started its builder.
pub const WOUND: &str = "wound_brief";
// The field holding that line's words as they stood before the wind-down's note.
pub const LINE: &str = "wound_line";

// The brief after the release (see the module's comment): each fix-up of `common`'s open batches held by a wind-down is briefed
// through `super::owe_with`, once no wind-down stands. Returns the `owed` lines written.
#[must_use]
pub fn rewind(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Vec<Value> {
    if karo_lane::lane_hold::winding(common).is_some() {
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
