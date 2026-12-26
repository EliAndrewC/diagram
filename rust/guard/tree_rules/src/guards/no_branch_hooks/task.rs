// A handout's own branch: `task/<feature>-<tasks>` is made and checked out by `make builder-tree` alone, inside `l7r-gate`, whose `git`
// no Bash hook sees - so a hand command that MAKES a `task/` branch, in any form `made` reads, is refused, naming that maker. A hand
// delete or push of a `task/` branch passes, since neither makes one.

// The prefix of a handout's branch.
const PREFIX: &str = "task/";

// The refusal: what was refused, its one maker, the escape. It repeats neither the command nor the branch, which its reader has just
// written.
pub const REFUSAL: &str = "BLOCKED (no-branch): a task/ branch is made by `make builder-tree T=<task>` (when hand-in-ref=branch), not \
by hand; for a tree of your own, ask the session for a handout.
Escape: put NO_BRANCH_OK=\"<why: 2+ words, 8+ characters>\" in the command.";

// Is `branch`, a bare name, a handout's?
#[must_use]
pub fn is_task(branch: &str) -> bool {
    branch.starts_with(PREFIX)
}
