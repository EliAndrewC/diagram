// The small changes, and those of documents alone, that came to `develop` since the last pass, kept to be judged with the fixes made by hand (`hand.rs`).

use karo_gate_plan::plan::hand_fix::unanswered::small::keep_landed;
use serde_json::json;

use super::super::take::World;
use super::super::words;
use super::kept;

// `develop`'s tip at the last pass, in the lane's directory.
const SEEN: &str = "looks-small.json";

// Keeps them. The first time of all only the tip is noted; it is noted last, so that a pass cut short is done over.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look
pub fn note(w: &World) -> Result<(), String> {
    let seen = kept::read(w.common, SEEN);
    let old = words(&seen, "tip");
    let tip = &*w.git(&["rev-parse", karo_os::work_base::of(w.tree)]);
    if tip.trim() == old {
        return Ok(());
    }
    if !old.is_empty() {
        keep_landed(w.tree, w.common, old, tip.trim())?;
    }
    kept::write(w.common, SEEN, &json!({ "tip": tip.trim() }))
}

#[cfg(test)]
mod tests;
