// A hand-in is refused only on its own tasks' passes. A builder's hand-in (`make builder-done`) asks the landing's first pass over
// its pool tree. The coordinating session's own check passes, tied to no task, are in the same log, and only the session can write
// their rows; a builder refused on them could do nothing but wait. So they are left to the session, and the note line says how
// many.
//
// A run is a hand-in's where it names its landing (`--landing <feature dir> --tasks "<ids>"`) and the ledger's repository is a tree
// that the pool's registry holds for that feature and for every task named. A tree held for a bundle that hands in one of its tasks
// is one too. No variable is read, because an export anyone can set would be an escape that leaves no record; `make builder-tree`
// alone writes the registry.
//
// A hand landing in the session's clone, a tree held for another task or feature, a free tree and the lane's tree are therefore no
// hand-in's, and neither is a push from any tree, since it names no landing.

use std::path::Path;

use karo_check_rounds::checks;
use karo_text::builder_pool;

use super::Landing;

// Is a refusal over the repository `repo`, asked as `landing`, a hand-in's (the module's doc)?
#[must_use]
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only
pub fn held(repo: &Path, landing: &Landing) -> bool {
    let number = landing.feature.split('-').next().unwrap_or_default();
    if number.is_empty() || landing.tasks.is_empty() {
        return false;
    }
    // a registry path that no longer resolves matches nothing, nor does a repository that does not
    let here = std::fs::canonicalize(repo).unwrap_or_default();
    builder_pool::read(&checks::common_dir(repo))
        .iter()
        .any(|t| {
            t.feature == number
                && landing
                    .tasks
                    .iter()
                    .all(|task| t.tasks.iter().any(|held| held == task))
                && std::fs::canonicalize(&t.tree).is_ok_and(|p| p == here)
        })
}

// The note line of a hand-in's refusal: how many passes, tied to none of the tasks handed in, were left to the session's own filing;
// "" where none was.
#[must_use]
pub fn note(landing: &Landing, left: usize) -> String {
    if left == 0 {
        return String::new();
    }
    format!("ledger-owed: the hand-in of {} {}: {left} pass(es) tied to none of its tasks left to the session's own filing (make file-staged), which refuses them once a day old (461 T124)\n", landing.feature, landing.tasks.join(","))
}

#[cfg(test)]
mod tests;
