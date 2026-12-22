// THE ONE RULE OF "CARRIED": a commit is held by a history that holds its author's time and subject, which a cherry-pick keeps
// (497 T92: out of `builder_done.rs`, so the lane's base, which asks it of a batch, does not build on the hand-in).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

// Where a done commit is kept: `refs/l7r/done/<feature>-<task>`. The carry deletes the ref at its verified end (the land crate's
// `carry.rs`, `spent`).
pub const REFS: &str = l7r_base::names::DONE_REFS;

// `git -C dir args`: whether it succeeded, what it printed, and what it said on stderr.
#[expect(
    clippy::must_use_candidate,
    reason = "its callers run many a git step for its effect alone"
)]
pub fn git(dir: &Path, args: &[&str]) -> (bool, String, String) {
    // its start retried (462 T640); a start that still failed is no success, its error said where git's stderr would be (462 T647: a
    // commit that did not start was refused with nothing after "git commit failed")
    let done = l7r_gate_core::spawn::output(crate::git_command().arg("-C").arg(dir).args(args));
    answered(done)
}

// [`git`]'s answer read from its run: a start that failed is no success, its error said where git's stderr would be.
#[must_use]
pub fn answered(done: std::io::Result<std::process::Output>) -> (bool, String, String) {
    done.map_or_else(
        |e| (false, String::new(), format!("git did not start: {e}")),
        |o| {
            (
                o.status.success(),
                String::from_utf8_lossy(&o.stdout).into_owned(),
                String::from_utf8_lossy(&o.stderr).into_owned(),
            )
        },
    )
}

// The author's-time-and-subject keys of `rev`'s history since `oldest` (a unix time): what a carry keeps of a commit.
pub fn keys_since(clone: &Path, rev: &str, oldest: u64) -> BTreeSet<String> {
    let since = format!("--since=@{}", oldest.saturating_sub(1));
    let (_, held, _) = git(clone, &["log", "--format=%at%x09%s", &since, rev]);
    held.lines().map(str::to_owned).collect()
}

// THE ONE RULE OF "CARRIED" (the module's doc) asked of any `rev`: of `commits`, those whose author's time and subject `rev`'s
// history holds. The lane asks it of `origin/main` for a hand-in's `landed` (461 T11, plan D8); a commit the object store no
// longer holds is in none.
#[must_use]
pub fn held_by(clone: &Path, rev: &str, commits: &[String]) -> BTreeSet<String> {
    held_and_subjects(clone, rev, commits).0
}

// [`held_by`], and beside it each of `commits`' subject under its full sha (`%H`, as `git log --no-walk` names it), from the same
// two git calls (470 T97: `make lane` asked `held_by` twice and the subjects a third time, three `git log`s and two walks of
// origin/main, about 0.8 s of its 1.4 s in git at load 32, 2026-12-04, `GIT_TRACE2_PERF`). A commit two asked names (a sha and its
// prefix) is held under each.
#[must_use]
pub fn held_and_subjects(
    clone: &Path,
    rev: &str,
    commits: &[String],
) -> (BTreeSet<String>, BTreeMap<String, String>) {
    if commits.is_empty() {
        return (BTreeSet::new(), BTreeMap::new());
    }
    let mut args = vec![
        "log",
        "--no-walk",
        "--ignore-missing",
        "--format=%H%x09%at%x09%s",
    ];
    args.extend(commits.iter().map(String::as_str));
    let (_, out, _) = git(clone, &args);
    let keyed = keyed(&out);
    let Some(oldest) = keyed.iter().map(|k| k.1).min() else {
        return (BTreeSet::new(), BTreeMap::new());
    };
    matched(commits, &keyed, &keys_since(clone, rev, oldest))
}

// Each commit of a `git log --format=%H%x09%at%x09%s`: its sha, its author's time and its subject.
fn keyed(out: &str) -> Vec<(&str, u64, &str)> {
    out.lines()
        .filter_map(|l| {
            let mut parts = l.splitn(3, '\t');
            Some((parts.next()?, parts.next()?.parse().ok()?, parts.next()?))
        })
        .collect()
}

// [`held_and_subjects`]' rule: the `commits` asked, as the object store has them (`keyed`), against the keys a history holds.
fn matched(
    commits: &[String],
    keyed: &[(&str, u64, &str)],
    held: &BTreeSet<String>,
) -> (BTreeSet<String>, BTreeMap<String, String>) {
    let subjects = keyed
        .iter()
        .map(|(sha, _, subject)| ((*sha).to_owned(), (*subject).to_owned()))
        .collect();
    let held = keyed
        .iter()
        .filter(|(_, at, subject)| held.contains(&format!("{at}\t{subject}")))
        .flat_map(|(sha, ..)| {
            commits
                .iter()
                .filter(|c| sha.starts_with(c.as_str()))
                .cloned()
        })
        .collect();
    (held, subjects)
}

// Does `tree`'s HEAD hold `commit` by that rule ([`held_by`])?
#[must_use]
pub fn holds(tree: &Path, commit: &str) -> bool {
    holds_at(tree, "HEAD", commit)
}

// Does `rev` of `tree` hold `commit` by that rule ([`held_by`])?
#[must_use]
pub fn holds_at(tree: &Path, rev: &str, commit: &str) -> bool {
    !held_by(tree, rev, &[commit.to_owned()]).is_empty()
}

#[cfg(test)]
mod tests;
