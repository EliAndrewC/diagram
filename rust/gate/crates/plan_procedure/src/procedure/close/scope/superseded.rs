// Work of a task set aside at a ref no branch holds: once a later hand-in of the task has landed it will never land, so the close-out
// judges the hand-in alone. A put-back judged beside it refused 519 T86's close-out over a file that had landed in another task.
// PROCESS: `CLOSE_OUT_RUN_BY_SCRIPT.own_reds_stop`

use std::path::Path;

use super::git;

// The refs that keep a task's work apart from its hand-ins: the work of a tree given up or freed, a hand-in's scratch commit, and the work
// a hand-in started from.
const SET_ASIDE: [&str; 3] = [
    "refs/karo/keep/",
    "refs/karo/hand-in/",
    "refs/karo/hand-in-work/",
];

// Whether `of` holds `commit` under `root`; false where git cannot say.
fn holds(root: &Path, of: &str, commit: &str) -> bool {
    git(root, &["merge-base", "--is-ancestor", commit, of]).is_some()
}

// A commit read by its subject: its sha, when it was committed (seconds), and whether it carries the hand-in's mark.
pub(super) struct Logged {
    pub(super) sha: String,
    pub(super) when: u64,
    pub(super) marked: bool,
}

// The commits of `logged`, one task's, that a later hand-in of the task has superseded: committed before a marked commit that one of
// `tips` (the integration branches) holds, and held by refs of [`SET_ASIDE`] alone, neither another ref nor HEAD. Whatever git cannot
// answer leaves the commit to be judged.
pub(super) fn superseded(root: &Path, logged: &[Logged], tips: &[&str]) -> Vec<String> {
    let landed = |c: &Logged| tips.iter().any(|t| holds(root, t, &c.sha));
    let last = logged.iter().filter(|c| c.marked && landed(c));
    let Some(last) = last.map(|c| c.when).max() else {
        return Vec::new();
    };
    let set_aside = |c: &Logged| {
        let refs = ["for-each-ref", "--contains", &c.sha, "--format=%(refname)"];
        git(root, &refs).is_some_and(|held| {
            let mut held = held.lines().peekable();
            held.peek().is_some()
                && held.all(|r| SET_ASIDE.iter().any(|kept| r.starts_with(kept)))
                && !holds(root, "HEAD", &c.sha)
        })
    };
    let gone = logged
        .iter()
        .filter(|c| c.when < last && !landed(c) && set_aside(c));
    gone.map(|c| c.sha.clone()).collect()
}

#[cfg(test)]
mod tests;
