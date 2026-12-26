// A red already placed: one that an open task or a recorded ruling of the round arbiter names by its snapshot. Someone is dealing
// with it, so the watch says it no more. Both are read from the coordinator's tree, where a task is filed and a ruling recorded
// first.

use std::path::Path;

use l7r_check_rounds::checks::arbiter::rulings_of;
use l7r_records::features::{rulings::homes, task_view};

// Whether `text` names snapshot `id` whole: `check-3479` in `ask:check-3479-frozen` or `(check-3479)`, never in `check-34790`.
#[must_use]
pub fn names(text: &str, id: &str) -> bool {
    let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    text.match_indices(id).any(|(i, _)| {
        !word(text[..i].chars().next_back()) && !word(text[i + id.len()..].chars().next())
    })
}

// The texts that can place a red in tree `tree`: the open boxes of each feature and of the standalone tasks (`- [ ] ` lines of its `tasks.md`, the parts it is
// split into included) and the trigger of each of its rulings. An ask with no ruling yet places nothing.
#[must_use]
pub fn placings(tree: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for d in homes(tree) {
        let tasks = task_view::open_tasks(&d);
        out.extend(
            tasks
                .lines()
                .filter(|l| l.starts_with("- [ ] "))
                .map(str::to_owned),
        );
        let ruled = rulings_of(&d)
            .into_iter()
            .filter(|(_, row)| row["ruling"].as_str().is_some_and(|r| !r.trim().is_empty()))
            .map(|(trigger, _)| trigger);
        out.extend(ruled);
    }
    out
}

// The first of `placings` that names snapshot `id`; none for an id the tier's line did not give (`?`).
// PROCESS: COORDINATOR_KEPT_AWAKE.lane_stall_said
#[must_use]
pub fn by<'a>(placings: &'a [String], id: &str) -> Option<&'a str> {
    if id == "?" {
        return None;
    }
    placings.iter().map(String::as_str).find(|p| names(p, id))
}

#[cfg(test)]
mod tests;
