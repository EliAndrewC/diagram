// A hand-in that owes a claims check says so on the lane's owed line at once. Where the work's commit bears on a claim the claims
// gate would refuse as owed (the project's `claims-owed`, the gate's own reading), the hand-in writes one `owed` line to the
// lane's log, which `make lane-wait` and the prompt hook show the session as soon as it is written, naming the change, its claims
// and the round's commands.
//
// Its builder is told in a notice and never refused: the claims round is the session's to run. The lane's batch holds the change
// out before its gate while the claims stay owed (`rust/gate/crates/lane_snapshot/src/run/snapshot/claims_owed.rs`). Said only in
// the builder's report, an owed claim could be put off until it stopped a whole batch at the claims gate.

use std::path::Path;

use karo_project::listed::LANDING;
use serde_json::{json, Value};

use crate::must;

// The line names this many of the owed claims and counts the rest, so it stays one readable line (GUESS knob, a reading aid).
// PROCESS: GUESS
const NAMED: usize = 3;

// The commands of the claims round the owed line names.
const ROUND: &str =
    "make claims-triage; make claims-bundle OWED=1; make claims-triaged; make claims-checked";

// A claim owed a check: the gate's key, and why.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Owed {
    key: String,
    why: String,
}

// The hand-in's commit: its tree, its base and its sha; its feature and tasks.
pub(super) struct Commit<'a> {
    pub tree: &'a Path,
    pub base: &'a str,
    pub sha: &'a str,
    pub feature: &'a str,
    pub tasks: &'a [String],
}

// The claims the commit owes a check - by a unit file it changed or a question page it edited that a claim's check reads - read in its
// tree before the keep releases it; none where it owes none, or the project lists no claims.
//
// # Errors
// The project's program gave no answer that reads. The hand-in goes on: the gate's own refusal still stands behind it.
pub(super) fn owed(c: &Commit<'_>) -> Result<Vec<Owed>, String> {
    let files = must(c.tree, &["diff", "--name-only", c.base, c.sha]).unwrap_or_default();
    let said = karo_os::listed::told(c.tree, (LANDING, "claims-owed"), &files)?;
    let Some(said) = said else {
        return Ok(Vec::new());
    };
    let rows: Vec<Value> = serde_json::from_str(&said)
        .map_err(|e| format!("the project's `claims-owed` gave no answer that reads: {e}"))?;
    let text = |row: &Value, of: &str| row[of].as_str().unwrap_or_default().to_owned();
    let one = |row: &Value| Owed {
        key: text(row, "key"),
        why: text(row, "why"),
    };
    Ok(rows.iter().map(one).collect())
}

// The NOTICE for the `owed` claims of the commit, kept, its owed line written to the lane's log of `common`; "" where it owes none. A
// claims that could not be read are said, and a line that cannot be written is said in the notice, which then asks the builder to name the claims in its report's FOR THE SESSION.
// PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.staged_hand_in_told
pub(super) fn notice(
    c: &Commit<'_>,
    common: Option<&Path>,
    owed: &Result<Vec<Owed>, String>,
) -> String {
    let owed = match owed {
        Ok(owed) => owed,
        Err(why) => return format!("hand-in: NOTICE (the work is handed in): what it owes a check could not be read, so that is not known before the landing's gate: {why}\n"),
    };
    if owed.is_empty() {
        return String::new();
    }
    let keys: Vec<&String> = owed.iter().map(|o| &o.key).collect();
    let line = owed_line(c, owed);
    let wrote = common
        .ok_or_else(|| format!("{} is in no git repository", c.tree.display()))
        .and_then(|common| {
            karo_lane::lane_log::write::append(
                common,
                &karo_gate_core::record::repo::utc_now(),
                "owed",
                &json!({"handed_in": c.sha, "feature": c.feature, "tasks": c.tasks, "claims": keys, "line": line}),
            )
        });
    let told = match wrote {
        Ok(()) => "the lane's owed line tells the session now".to_owned(),
        Err(why) => format!("the lane's owed line could not be written ({why}) - name them in your report's FOR THE SESSION"),
    };
    format!(
        "hand-in: NOTICE (a flag, not a refusal - the work is handed in): {} claim(s) it changed owe a check ({}); {told}, and the lane's batch holds this change out before its gate until the claims round is recorded (497 T59)\n",
        owed.len(),
        said(owed)
    )
}

// The lane's owed line for the commit's owed claims.
fn owed_line(c: &Commit<'_>, owed: &[Owed]) -> String {
    let short = c.sha.get(..10).unwrap_or(c.sha);
    format!(
        "lane: {} {} handed in ({short}) owing a claims check on {} claim(s): {} - the lane's batch holds it out before its gate until the claims round is recorded: run it now ({ROUND}) (497 T59)",
        c.feature,
        c.tasks.join(" "),
        owed.len(),
        said(owed)
    )
}

// The owed claims as the gate says them, the first [`NAMED`] and the rest counted.
fn said(owed: &[Owed]) -> String {
    let named: Vec<String> = owed
        .iter()
        .take(NAMED)
        .map(|o| format!("owed ({}): {}", o.why, o.key))
        .collect();
    let more = owed.len().saturating_sub(NAMED);
    if more == 0 {
        named.join(" | ")
    } else {
        format!("{} and {more} more", named.join(" | "))
    }
}

#[cfg(test)]
mod tests;
