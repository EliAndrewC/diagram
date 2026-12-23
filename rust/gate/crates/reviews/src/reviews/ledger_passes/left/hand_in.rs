// A HAND-IN IS REFUSED ONLY ON ITS OWN TASKS' PASSES (feature 461 T124). WHY: a builder's hand-in (`make builder-done`, `land`'s
// `hand_in.rs`) asks the landing's first pass over its pool tree, and that pass's `ledger-owed --refuse --landing --tasks`
// (`cheap.rs` `ledger_refusal`) refused the builder on the coordinating session's own check passes that had no row yet - passes tied
// to none of the builder's tasks, which only the session can write: 461 T122's own hand-in was refused on 2026-11-28 (about 15:30Z)
// on one escalation-check (`Judge this draft item for the GM ... the GM asked "Where did we end up on`, 24 s), Unowned, and went
// through only once the session had written that row and the builder had run `make builder-done` again. It is the defect T122
// fixed for a lane batch (`lane.rs`), whose rule read only the lane's tree.
//
// So a `--refuse` that is a HAND-IN'S counts only the passes tied to the tasks handed in (`Side::Own`: a plan review naming one, a
// pass whose words, builder or pool-tree hold - 451 T305 - name one); another open task's are left as before (451 T147, T157), and
// the rest - the session's own - are left to the session's own push, which refuses them as it always did, and the note line says
// how many.
//
// WHAT MAKES A RUN A HAND-IN'S: it names its landing (`--landing <feature dir> --tasks "<ids>"`), and the ledger's repository is a
// builder's tree the pool's registry holds (matched by its canonical path, the lane's tree left out) for that feature's number
// and for every task named - a bundle's tree handing in one of its tasks is one too. NO VARIABLE is read: an export anyone can set
// would make an unrecorded escape of this refusal (T122's D2), and the registry is written by `make builder-tree` alone. So a hand
// landing in the session's clone (no registry tree), a tree held for another task or feature, a free tree and the lane's tree
// without its batch are unchanged, and so is the PUSH from any tree: it names no landing, so a `make land` run by hand in a pool
// tree is still refused on every pass at its push.

use std::path::Path;

use l7r_base::builder_pool;
use l7r_check_rounds::checks;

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

// The note line of a hand-in's refusal: how many passes, tied to none of the tasks handed in, were left to the session's own push;
// "" where none was.
#[must_use]
pub fn note(landing: &Landing, left: usize) -> String {
    if left == 0 {
        return String::new();
    }
    format!("ledger-owed: the hand-in of {} {}: {left} pass(es) tied to none of its tasks left to the session's own push, which refuses them (461 T124)\n", landing.feature, landing.tasks.join(","))
}

#[cfg(test)]
mod tests;
