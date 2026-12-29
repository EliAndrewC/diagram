// What the runner itself asks of a snapshot (step 3a), before any check: whether it uses a task id twice, whether it reverts a hand-in
// that `develop` holds (`reverts.rs`), whether it closes a feature with work owed (`closes.rs`).
//
// Each is read from git in seconds. Each is asked against `develop`, which so cannot have the fault itself, and each is put right by a
// person or a hand-in, never by an ejection. So one that finds something ends the run: its checks could not get the snapshot to
// `develop`, and what else is wrong with it the next snapshot shows. All three are asked, so that one run names all it is held for.

use std::path::Path;

use karo_gate_land_base::branches::short;
use serde_json::json;

use super::{append_to, closes, reverts, Tier, REVERTS};
use crate::tier::{line, lines, CLOSES, TAKEN};

// What the three questions found.
pub(super) struct Found {
    taken: Vec<String>,
    reverts: reverts::Reading,
    closing: Vec<String>,
}

// The questions asked of the snapshot `s` over `develop` `d`, its chain `changes`, in `tree`; what each found is put in `attempt`.
//
// # Errors
//
// Task lines that could not be read, or an attempt file that could not be written.
// PROCESS: GATE_PREFLIGHT_FIRST.promotion_cheap_first
pub(super) fn ask(
    tree: &Path,
    attempt: &Path,
    (s, d): (&str, &str),
    changes: &[String],
) -> Result<Found, String> {
    // a task id on a second task line that `develop` did not have is placed on no change and ejected by no revert (an ejection
    // keeps `specs/`): the snapshot is held red, with one owed line naming each id
    let taken = karo_gate_land_base::taken_ids::introduced(tree, d, s)?;
    if !taken.is_empty() {
        append_to(attempt, &format!("== {TAKEN} ==\n{}\n", taken.join("\n")))?;
    }
    // a lane eject still reverting a hand-in develop holds is held as a taken id is: one owed line, nothing ejected
    let reverts = reverts::standing(tree, d, s, changes);
    // an eject that a later repair of its task cancels: its net change against develop, as information alone
    if !reverts.repaired.is_empty() {
        let repaired = reverts.repaired.join("\n");
        let text = format!("== {REVERTS}: cancelled by a repair (information) ==\n{repaired}\n");
        append_to(attempt, &text)?;
    }
    if !reverts.held.is_empty() {
        let held = reverts.held.join("\n");
        append_to(attempt, &format!("== {REVERTS} ==\n{held}\n"))?;
    }
    // a feature closed without what closing owes, held the same way
    let closing = closes::owing(tree, d, s, changes);
    if !closing.is_empty() {
        closes::noted(attempt, &closing)?;
    }
    Ok(Found {
        taken,
        reverts,
        closing,
    })
}

impl Found {
    // What the snapshot is red in by them, as its `run` line names it; empty where they found nothing.
    pub(super) fn red(&self) -> Vec<String> {
        [
            (TAKEN, self.taken.is_empty()),
            (REVERTS, self.reverts.held.is_empty()),
            (CLOSES, self.closing.is_empty()),
        ]
        .into_iter()
        .filter(|(_, clear)| !clear)
        .map(|(name, _)| name.to_owned())
        .collect()
    }

    // One `owed` line for each that found something in the snapshot `id` (`s`, over `develop` `d`).
    //
    // # Errors
    //
    // A line that could not be written.
    pub(super) fn owe(&self, t: &Tier, (id, s, d): (&str, &str, &str)) -> Result<(), String> {
        if !self.taken.is_empty() {
            let said = format!(
                "lane: the correctness tier's snapshot {id} ({}) puts a task id on a second task line, which the landing gate refuses (spec-lint's 'task id ... is taken'): {} - develop stays at {}; remove the second line in the coordinator's tree, {}, and make file-staged MSG=\"<subject>\"",
                short(s),
                self.taken.join("; "),
                short(d),
                karo_text::layout::Layout::from_common(t.common)
                    .coordinator()
                    .display()
            );
            line(
                t.common,
                "owed",
                &json!({"id": id, "snapshot": s, "why": TAKEN, "line": said}),
            )?;
        }
        if !self.reverts.held.is_empty() {
            // said once a state, then hourly
            let state = reverts::state(t.common, d, &self.reverts);
            let at = (t.now)();
            if !reverts::quiet(&lines(t.common), REVERTS, &state, at) {
                let said = reverts::said(id, s, d, &self.reverts.held);
                line(
                    t.common,
                    "owed",
                    &json!({"id": id, "snapshot": s, "why": REVERTS, "line": said, "state": state, "said_at": at}),
                )?;
            }
        }
        if !self.closing.is_empty() {
            closes::owe(t, (id, s, d), &self.closing)?;
        }
        Ok(())
    }
}
