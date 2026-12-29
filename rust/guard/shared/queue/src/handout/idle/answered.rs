// GUARD_EDIT_OK: S1930 - adding a reading, whether the session answered what a stopped builder left to it; it refuses nothing
// THE SESSION'S ANSWER TO A STOPPED BUILDER: a builder that ended with a question, or its hand-in refused, leaves its tree to the session,
// and the session (or the desk helper that stands in for it) answers in a handoff file of the task, `karo-handoffs/<feature>-<task>...md`.
// One written after the builder's recorded end is no work of that builder's, so it is the answer. The status line then says no more that
// an answer is owed (the lane crate's `segment::active`), and the task is briefed again in its tree ([`super::stopped`]).
//
// A conversion's source notes (`-sources.md`) answer nothing, and a builder with no recorded end is not read as answered: its own last
// handoff could not be told from the session's.
// PROCESS: `POOL_TREES_KEPT_BUSY.answered_taken_up`

use std::path::Path;

use karo_text::builder_pool::Tree;

// How far past the recorded end a file must be written, in seconds: the end is cut to a whole second, and the builder's own last write may
// stand in that second.
// PROCESS: GUESS
const PAST_S: f64 = 1.0;

// When the session last wrote to a handoff of one of the tasks `t` is held for, under `common`, in seconds since the epoch; none where it
// wrote none since its builder ended at `ended` (seconds too).
#[must_use]
pub fn answered(common: &Path, t: &Tree, ended: f64) -> Option<f64> {
    let key = t.feature.split('-').next().unwrap_or_default();
    let ours = |name: &str| {
        name.ends_with(".md")
            && !name.ends_with("-sources.md")
            && t.tasks.iter().any(|x| {
                name.strip_prefix(&format!("{key}-{x}"))
                    .is_some_and(|rest| rest.starts_with(['-', '.']))
            })
    };
    std::fs::read_dir(common.join("karo-handoffs"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| ours(&e.file_name().to_string_lossy()))
        .filter_map(|e| super::hand::moved(&e.path()))
        .filter(|at| *at > ended + PAST_S)
        .max_by(f64::total_cmp)
}

#[cfg(test)]
mod tests;
