// A HAND-IN THAT OWES A CLAIMS CHECK SAYS SO ON THE LANE'S OWED LINE AT ONCE (497 T59): where the work's commit bears on a claim the
// claims gate would refuse as owed (`l7r_gate_claims::claims::owed_in`: the gate's own reading, by the claim's unit file or a question
// page its check reads), the hand-in writes one
// `owed` line of the lane's log - not `info`, so `make lane-wait` and the prompt hook show it to the session as soon as it is written,
// as they show a repair's - naming the change, its claims and the round's commands, and tells its builder in a NOTICE, never a
// refusal: the claims round is the session's (a builder's STOP POINT holds it off it). The lane's batch holds the change out before
// its gate while the claims stay owed (`lane_batch`'s `run/snapshot/claims_owed.rs`). WHY: 496 T12 (3663bb8b34) was handed in owing
// impl-drift on 2 claims, said only in its report; the session put the round off to the landing, and lane-621's first attempt ended
// after 14.3 minutes at claims-gate.sh with 11 changes in it (2026-12-20T05:54Z).

use std::path::Path;

use serde_json::json;

use l7r_gate_claims::claims::Owed;

use crate::must;

// The line names this many of the owed claims and counts the rest, so it stays one readable line (GUESS knob, a reading aid).
// PROCESS: GUESS
const NAMED: usize = 3;

// The commands of the claims round the owed line names.
const ROUND: &str =
    "make claims-triage; make claims-bundle OWED=1; make claims-triaged; make claims-checked";

// The hand-in's commit: its tree, its base and its sha; its feature and tasks.
pub(super) struct Commit<'a> {
    pub tree: &'a Path,
    pub base: &'a str,
    pub sha: &'a str,
    pub feature: &'a str,
    pub tasks: &'a [String],
}

// The claims the commit owes a check - by a unit file it changed or a question page it edited that a claim's check reads - read in its
// tree before the keep releases it; none where it owes none or the reading fails (the gate's own refusal still stands behind it).
pub(super) fn owed(c: &Commit<'_>) -> Vec<Owed> {
    let files: Vec<String> = must(c.tree, &["diff", "--name-only", c.base, c.sha])
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect();
    l7r_gate_claims::claims::owed_in(c.tree, &files).unwrap_or_default()
}

// The NOTICE for the `owed` claims of the commit, kept, its owed line written to the lane's log of `common`; "" where it owes none. A
// line that cannot be written is said in the notice, which then asks the builder to name the claims in its report's FOR THE SESSION.
pub(super) fn notice(c: &Commit<'_>, common: Option<&Path>, owed: &[Owed]) -> String {
    if owed.is_empty() {
        return String::new();
    }
    let keys: Vec<&String> = owed.iter().map(|o| &o.key).collect();
    let line = owed_line(c, owed);
    let wrote = common
        .ok_or_else(|| format!("{} is in no git repository", c.tree.display()))
        .and_then(|common| {
            l7r_lane::lane_log::write::append(
                common,
                &l7r_gate_core::record::repo::utc_now(),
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
