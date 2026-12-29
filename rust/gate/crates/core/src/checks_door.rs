// The map pop-ups `make record-owed` names together for one check agent, kept so that the dispatch guard can refuse an agent
// sent on one of them alone.

use std::path::Path;

use karo_check_rounds::checks;
use karo_text::pyjson;
use serde_json::{json, Value};

const BATCHES: &str = "modal-batches.json";

// `batches`, each check agent's pop-ups, kept in the common git directory by atomic rename, so a reader never meets half a
// file.
//
// # Errors
//
// The text of the write or the rename that failed.
pub fn keep_batches(root: &Path, batches: &Value) -> Result<(), String> {
    let common = checks::common_dir(root);
    let body = pyjson::dumps(
        &json!({"utc": karo_os::iso::now(), "batches": batches}),
        None,
        true,
    ) + "\n";
    let path = common.join(BATCHES);
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&tmp, body).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests;
