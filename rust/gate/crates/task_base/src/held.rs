// When a commit counts as carried: a history holds it where it holds a commit with the same author's time and subject, which a
// cherry-pick keeps.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

// Where a done commit is kept: `refs/karo/done/<feature>-<task>`. The carry deletes the ref at its verified end
// (`rust/gate/crates/land_carry/src/carry/standing.rs`, `spent`).
pub const REFS: &str = karo_text::names::DONE_REFS;

// `git -C dir args`: whether it succeeded, what it printed, and what it said on stderr.
#[expect(
    clippy::must_use_candidate,
    reason = "its callers run many a git step for its effect alone"
)]
pub fn git(dir: &Path, args: &[&str]) -> (bool, String, String) {
    // a start that fails for a passing reason is tried again; one that still fails has its error where git's stderr would be, so that a
    // refusal never ends at "git commit failed" with nothing after it
    let done = karo_gate_core::spawn::output(crate::git_command().arg("-C").arg(dir).args(args));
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

// The author's-time-and-subject keys of `rev`'s history since `oldest` (a unix time): what a carry keeps of a commit. Read from the kept
// history where `rev` has one (`history.rs`).
pub fn keys_since(clone: &Path, rev: &str, oldest: u64) -> BTreeSet<String> {
    if let Some(kept) = crate::history::of(clone, rev) {
        return crate::history::rows(&kept)
            .filter(|r| r.committed >= oldest.saturating_sub(1))
            .map(|r| format!("{}\t{}", r.at, r.subject))
            .collect();
    }
    let since = format!("--since=@{}", oldest.saturating_sub(1));
    let (_, held, _) = git(clone, &["log", "--format=%at%x09%s", &since, rev]);
    held.lines().map(str::to_owned).collect()
}

// Of `commits`, those that `rev`'s history holds by the module's rule. A commit that the object store no longer has is not among them.
#[must_use]
pub fn held_by(clone: &Path, rev: &str, commits: &[String]) -> BTreeSet<String> {
    held_and_subjects(clone, rev, commits).0
}

// [`held_by`], and beside it the subject of each of `commits` under its full sha, read by the same two git calls: `make lane` needs both,
// and each further walk of `origin/main` is time it waits. A commit asked under two names (a sha and its prefix) is held under each.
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
