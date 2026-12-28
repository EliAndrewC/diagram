// WHETHER A STOPPED BUILDER'S REPORT LEAVES ITS TASK TO THE SESSION, because its hand-in was refused: the one reading for the lane's
// runner, which briefs its run-list tasks again (the lane_dispatch crate's `dispatch::run::resume`), and for the sweep of the other held
// trees ([`super::stopped`]). A refusal the builder could not answer, such as an owed claims round, is the session's.
//
// The report's STATE line says so in the outcome field its format gives (`refused: <reason>`,
// `docs/instructions/builder-report-format.md`), or in words that name the hand-in as what was refused. Any other `refused` on the line is
// no hand-in's: an edit refused past the context cap, or a task whose work is itself a refusal.
//
// A builder stopped at its context cap is briefed again whatever was refused before, where its report names a handoff written since its
// dispatch: the work goes on from there, and a fresh builder meets the refusal itself if it still stands.

use std::path::Path;

// What a report calls the hand-in.
const HAND_IN: [&str; 2] = ["hand-in", "builder-done"];

// How the outcome field opens: as the format has it, and as builders have written it (502 T51).
const FIELD: [&str; 2] = ["refused:", "refused by the tick"];

// Whether report `text` of a builder dispatched at `since` (epoch seconds) leaves its task to the session.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
#[must_use]
pub fn left_to_session(common: &Path, text: &str, since: f64) -> bool {
    let state = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("STATE:"))
        .unwrap_or_default()
        .to_ascii_lowercase();
    refused(&state) && !(capped(&state) && handed_off(common, text, since))
}

// Whether the lowercased STATE line `state` says the hand-in was refused.
fn refused(state: &str) -> bool {
    // the outcome field opens a clause of its own
    let mut fields = FIELD.iter().flat_map(|f| state.match_indices(f));
    let field = fields.any(|(at, _)| {
        let before = state[..at].trim_end();
        before.is_empty() || before.ends_with([';', '.', ','])
    });
    // what stands before the stop point tells of the task, whose work may be a refusal
    let told = ["stop point", "not met"]
        .iter()
        .filter_map(|w| state.find(w))
        .min()
        .unwrap_or(0);
    field
        || state[told..]
            .split([';', ','])
            .flat_map(|c| c.split(". "))
            .any(names_hand_in)
}

// Whether the clause `c` says of the hand-in that it was refused.
fn names_hand_in(c: &str) -> bool {
    HAND_IN
        .iter()
        .filter_map(|n| c.split_once(n))
        .any(|(_, after)| after.contains("refused"))
}

// Whether the lowercased STATE line `state` says its builder stopped short at its context cap.
fn capped(state: &str) -> bool {
    state.contains("not met") && state.contains("context cap")
}

// Whether report `text` names a handoff under `common` written since `since`.
fn handed_off(common: &Path, text: &str, since: f64) -> bool {
    let dir = common.join("l7r-handoffs");
    text.split("l7r-handoffs/")
        .skip(1)
        .filter_map(|rest| rest.split_whitespace().next()?.split_once(".md"))
        .filter_map(|(stem, _)| super::hand::moved(&dir.join(format!("{stem}.md"))))
        .any(|at| at >= since)
}

#[cfg(test)]
mod tests;
