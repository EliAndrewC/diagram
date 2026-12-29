// A feature's set-down since its last start, read apart from the active test's other grounds: the policy's unlisted walk asks it,
// to say that a feature not put forward is set down only where `set-downs.jsonl` says so.

use std::path::Path;

use serde_json::Value;

use karo_base::state::field;

// Does a set-down row of `downs` name `feature` at or after `since` (the active test's set-down)?
pub(super) fn down_since(downs: &[Value], feature: &str, since: &str) -> bool {
    downs
        .iter()
        .any(|r| field(r, "feature") == feature && field(r, "utc") >= since)
}

// Whether `feature` is set down since its last task-start (the start of time where it has none), as `set-downs.jsonl` says.
//
// # Errors
// A start or set-down log that cannot be read.
pub fn set_down_since_start(git_dir: &Path, feature: &str) -> Result<bool, String> {
    let downs = super::rows(&git_dir.join("set-downs.jsonl"))?;
    let since = super::started(git_dir)?
        .into_iter()
        .find(|(f, _)| f == feature)
        .map(|(_, u)| u)
        .unwrap_or_default();
    Ok(down_since(&downs, feature, &since))
}
