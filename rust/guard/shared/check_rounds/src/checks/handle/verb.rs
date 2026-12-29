// The freeze asked by `make apply-edits` itself, before it writes a block. The guard reads the text of a command, so a call inside a
// script's file (`bash step2.sh`) reaches the pages with nobody having judged it; the program that writes them sees every call.

use std::path::Path;

use karo_base::escape;
use karo_os::log;
use serde_json::Value;

use super::super::rounds::{applied_refusal, subject_of_path};
use super::super::store::page_lists::take_lists;
use super::super::{load, state_path};

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.page_frozen
// PROCESS: CHECKS_DECIDE_THEN_FREEZE.round_edits_alone
// PROCESS: GUARD_ESCAPE_STATES_REASON.reason_floor
// PROCESS: GUARD_ESCAPE_STATES_REASON.escape_recorded
// PROCESS: GUARD_FIRINGS_LOGGED.act_logged
// Why `blocks`, each `(path, old, new)`, may not be written in the tree `root` at `now`, or "". `reason` is the value of `FREEZE_OK` in
// the program's environment. A refusal, or the reason that passes one, is recorded under `apply-edits`, a name of its own: the guard has
// recorded the escape of a call it could read already, and a second record under its name would count that call twice.
#[must_use]
pub fn write_refusal(
    root: &Path,
    blocks: &[(String, String, String)],
    reason: &str,
    now: f64,
) -> String {
    let Some(path) = state_path(&root.to_string_lossy()) else {
        return String::new();
    };
    let pages: Vec<String> = blocks
        .iter()
        .map(|(file, _, _)| subject_of_path(file))
        .filter(|s| !s.is_empty())
        .collect();
    if pages.is_empty() {
        return String::new();
    }
    // the state first: a return files its edits before the state says it returned
    let mut state = load(&path);
    take_lists(&path, &mut state, &pages);
    let refusal = applied_refusal(&state, blocks, now);
    if refusal.is_empty() {
        return refusal;
    }
    let passed = escape::enough(reason);
    // ESCAPE RECORDED HERE: FREEZE_OK as write
    let (event, said) = if passed {
        ("escaped", reason)
    } else {
        ("blocked", refusal.as_str())
    };
    let _ = log::write(&log::Entry {
        guard: "apply-edits",
        event,
        detail: &said.chars().take(200).collect::<String>(),
        rule: "freeze-ok",
        context: None,
        input: &Value::Null,
        session_name: "",
    });
    if passed {
        String::new()
    } else {
        refusal
    }
}
