//! PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
//! `COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads`, `scratch` (470 T102): THE COORDINATING SESSION READS A SCRATCHPAD FILE THROUGH BASH. A file the Read tool read is re-attached
//! whole after every compaction, however old: on 2026-12-04 four stale scratchpad files, 20,886 bytes - two morning-report drafts, the
//! 12-03 handover, an old brief - came back into the coordinator's context though read a day earlier. A `cat`, `sed -n` or `grep`
//! through Bash is a tool result, not a read file, and is not re-attached. So the main session's Read of a file under a Claude
//! scratchpad (`/tmp/claude-<uid>/<project>/<session>/scratchpad/...`, any session's: a handover is often an earlier session's) is
//! refused, naming that read - `sed -n '<a>,<b>p'` where the Read asked an offset or a limit.
//!
//! WHO: the coordinator as the guard's other rules tell it (no `agent_id`, not the lane's runner, a clone with a builder pool). A
//! SUBAGENT IS NOT HELD, the easier route where the task left it open: a builder reads its brief file with Read by design, the
//! brief's first line tells it to, and a builder ends at its report rather than living through compactions as the session does.
//!
//! THE ESCAPE: `SCRATCH_READ_OK="<reason>" true` in any Bash command opens a permit of the guard's `PERMIT_SECONDS` for the Read tool
//! (an image, which only Read shows), kept apart from `COORDINATOR_EDIT_OK`'s (`l7r-scratch-read-permit.json`); bare it is refused;
//! both are recorded as `coordinator` in the guard log.

use std::path::Path;

use serde_json::{json, Value};

use super::{common_of, PERMIT_SECONDS};
use crate::protocol::Answer;
use crate::shared::escape::{escape_or_refuse, Escape};
use crate::shared::state::field;

pub(super) const TOKEN: &str = "SCRATCH_READ_OK";
pub(super) const PERMIT_FILE: &str = "l7r-scratch-read-permit.json";

/// Whether `path` is a file under a Claude scratchpad: `/tmp/claude-<uid>/<project>/<session>/scratchpad/<file>`, by whole components.
pub(super) fn scratch(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    matches!(parts[..], ["tmp", root, _, _, "scratchpad", _, ..] if root.starts_with("claude-"))
}

/// The Bash read that does what the Read tool's `input` asked of `path`: `cat`, or `sed -n` over its offset and limit.
pub(super) fn compliant(path: &str, input: &Value) -> String {
    let quoted = if path
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "/._-+@:,=".contains(c))
    {
        path.to_owned()
    } else {
        format!("'{}'", path.replace('\'', r"'\''"))
    };
    let offset = input.get("offset").and_then(Value::as_u64);
    let limit = input.get("limit").and_then(Value::as_u64);
    match (offset, limit) {
        (None, None) => format!("cat {quoted}"),
        (o, l) => {
            let from = o.unwrap_or(1).max(1);
            let to = l.map_or_else(|| "$".to_owned(), |n| (from + n.max(1) - 1).to_string());
            format!("sed -n '{from},{to}p' {quoted}")
        }
    }
}

fn permit(clone: &Path, at: f64) -> Option<String> {
    let row: Value =
        serde_json::from_str(&std::fs::read_to_string(common_of(clone).join(PERMIT_FILE)).ok()?)
            .ok()?;
    let age = at - row["at"].as_f64()?;
    (0.0..PERMIT_SECONDS)
        .contains(&age)
        .then(|| field(&row, "reason").to_owned())
}

/// The verdict on the main session's Read of `file` (the caller has found it a scratchpad file and the clone a pool).
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(super) fn read(
    file: &str,
    input: &Value,
    clone: &Path,
    at: f64,
    record: &dyn Fn(&str, &str, &str),
) -> Vec<Answer> {
    if let Some(why) = permit(clone, at) {
        record("escaped", &format!("{file}: {why}"), "scratch-permit");
        return Vec::new();
    }
    record("blocked", file, "scratch");
    vec![Answer::Refuse(format!(
        "BLOCKED: a Read of {file} - a scratchpad file the Read tool read comes back whole after every compaction.\n\
         Read it through Bash, which is not re-attached:  {}   (a search: grep -n <pattern> <file>)\n\
         Only where the Read tool is needed (an image):  {TOKEN}=\"<why, two words or more>\" true  then read within {} minutes\n",
        compliant(file, input),
        PERMIT_SECONDS / 60.0
    ))]
}

/// The escape in a main-session Bash command: Some(answers) where it decides the call - refused bare; a reason opens the permit and
/// the command goes on to the other rules (None).
/// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads` - The coordinating session talks to the GM and orchestrates; agents and builders do the work
pub(super) fn escape(
    cmd: &str,
    clone: &Path,
    at: f64,
    record: &dyn Fn(&str, &str, &str),
) -> Option<Vec<Answer>> {
    match escape_or_refuse(cmd, TOKEN) {
        Escape::Escaped(why) => {
            let store = common_of(clone).join(PERMIT_FILE);
            let _ = std::fs::write(store, format!("{}\n", json!({"at": at, "reason": why})));
            record("escaped", &why, "scratch-read-ok");
            None
        }
        Escape::Refused(text) => {
            record("blocked", cmd, "SCRATCH_READ_OK-no-reason");
            Some(vec![Answer::Refuse(text)])
        }
        Escape::None => None,
    }
}

#[cfg(test)]
mod tests;
